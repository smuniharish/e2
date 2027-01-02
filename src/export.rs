//! Export selected skills (and optional instruction entry points) into a target project.
use crate::util::{KEBAB, canon, expand_home, resolve_lenient};
use clap::ValueEnum;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, ValueEnum)]
pub enum Target {
    Copilot,
    ClaudeCode,
    Codex,
    Generic,
}

#[derive(Clone, Copy, ValueEnum, PartialEq)]
pub enum Mode {
    Copy,
    Symlink,
}

impl Target {
    fn skills_dir(self) -> &'static str {
        match self {
            Target::Copilot => ".github/skills",
            Target::ClaudeCode => ".claude/skills",
            Target::Codex => ".agents/skills",
            Target::Generic => "skills",
        }
    }

    /// (path in the target repository, path in E2) for each instruction entry point.
    fn guidance(self) -> Vec<(&'static str, &'static str)> {
        let mut files = vec![
            ("AGENTS.md", "adapters/instructions/AGENTS.md"),
            ("AGENT_OPERATING_PROTOCOL.md", "AGENT_OPERATING_PROTOCOL.md"),
        ];
        match self {
            Target::Copilot => files.push((
                ".github/copilot-instructions.md",
                "adapters/instructions/copilot-instructions.md",
            )),
            Target::ClaudeCode => files.push(("CLAUDE.md", "adapters/instructions/CLAUDE.md")),
            Target::Codex | Target::Generic => {}
        }
        files
    }
}

pub struct Options {
    pub destination: Option<PathBuf>,
    pub target: Option<Target>,
    pub repository: PathBuf,
    pub skills: Vec<String>,
    pub all: bool,
    pub mode: Mode,
    pub overwrite: bool,
    pub install_guidance: bool,
    pub overwrite_guidance: bool,
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        // Never follow links inside a source skill: they could pull files from outside the library.
        if entry.file_type()?.is_symlink() {
            return Err(std::io::Error::other(format!(
                "refusing to copy symlink {}",
                entry.path().display()
            )));
        }
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn link_dir(source: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(source, target);
    #[cfg(windows)]
    return std::os::windows::fs::symlink_dir(source, target);
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
}

/// Returns an error message for usage problems; I/O failures are reported the same way.
pub fn run(root: &Path, opts: Options) -> Result<(), String> {
    let skills_root = root.join("skills");
    let names: Vec<String> = if opts.all {
        let mut names: Vec<String> = fs::read_dir(&skills_root)
            .map_err(|e| e.to_string())?
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter_map(|e| e.file_name().to_str().map(String::from))
            .collect();
        names.sort();
        names
    } else {
        opts.skills.clone()
    };
    let mut unique = names.clone();
    unique.sort();
    unique.dedup();
    if unique.len() != names.len() {
        return Err("duplicate skill names supplied".into());
    }
    let unsafe_names: Vec<&str> = names
        .iter()
        .filter(|n| !KEBAB.is_match(n))
        .map(String::as_str)
        .collect();
    if !unsafe_names.is_empty() {
        return Err(format!(
            "invalid skill name(s): {}",
            unsafe_names.join(", ")
        ));
    }
    let unknown: Vec<&str> = names
        .iter()
        .filter(|n| {
            let dir = skills_root.join(n);
            !dir.join("SKILL.md").is_file()
                || is_symlink(&dir)
                || canon(&dir)
                    .ok()
                    .and_then(|p| p.parent().map(Path::to_path_buf))
                    != canon(&skills_root).ok()
        })
        .map(String::as_str)
        .collect();
    if !unknown.is_empty() {
        return Err(format!("unknown skill(s): {}", unknown.join(", ")));
    }
    if opts.install_guidance && opts.target.is_none() {
        return Err("--install-guidance requires a named --target".into());
    }

    let mut repo = None;
    let dest = match opts.target {
        Some(target) => {
            let repository = expand_home(&opts.repository);
            let resolved = canon(&repository)
                .ok()
                .filter(|p| p.is_dir())
                .ok_or_else(|| {
                    format!(
                        "target repository does not exist or is not a directory: {}",
                        repository.display()
                    )
                })?;
            let dest = resolved.join(target.skills_dir());
            if !resolve_lenient(&dest).starts_with(&resolved) {
                return Err(format!(
                    "target skill directory resolves outside repository: {}",
                    dest.display()
                ));
            }
            repo = Some(resolved);
            dest
        }
        None => resolve_lenient(&expand_home(
            opts.destination.as_deref().unwrap_or(Path::new(".")),
        )),
    };
    fs::create_dir_all(&dest).map_err(|e| format!("cannot create {}: {e}", dest.display()))?;
    let dest = canon(&dest).map_err(|e| e.to_string())?;

    for name in &names {
        let target = dest.join(name);
        let source = skills_root.join(name);
        if is_symlink(&target) {
            return Err(format!(
                "refusing to replace symlink target: {}",
                target.display()
            ));
        }
        if target.exists() {
            if !canon(&target).is_ok_and(|p| p.starts_with(&dest)) {
                return Err(format!(
                    "target resolves outside destination: {}",
                    target.display()
                ));
            }
            if !opts.overwrite {
                println!("SKIP existing: {}", target.display());
                continue;
            }
            let removed = if target.is_dir() {
                fs::remove_dir_all(&target)
            } else {
                fs::remove_file(&target)
            };
            removed.map_err(|e| format!("cannot replace {}: {e}", target.display()))?;
        }
        let result = match opts.mode {
            Mode::Symlink => link_dir(&canon(&source).map_err(|e| e.to_string())?, &target),
            Mode::Copy => copy_dir(&source, &target),
        };
        result.map_err(|e| format!("cannot export {name}: {e}"))?;
        println!("EXPORTED {name} -> {}", target.display());
    }

    if let (true, Some(target), Some(repo)) = (opts.install_guidance, opts.target, repo.as_ref()) {
        for (relative, source) in target.guidance() {
            let guidance = repo.join(relative);
            if let Some(parent) = guidance.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            if is_symlink(&guidance) || !resolve_lenient(&guidance).starts_with(repo) {
                return Err(format!(
                    "refusing unsafe guidance target path: {}",
                    guidance.display()
                ));
            }
            if guidance.exists() && !opts.overwrite_guidance {
                println!("SKIP existing guidance (preserved): {}", guidance.display());
            } else {
                fs::copy(root.join(source), &guidance)
                    .map_err(|e| format!("cannot install {relative}: {e}"))?;
                println!("INSTALLED guidance -> {}", guidance.display());
            }
        }
        // The entry points route through SELECTION.md, so ship the catalogue beside the skills.
        for file in ["SELECTION.md", "README.md"] {
            let catalogue = dest.join(file);
            if is_symlink(&catalogue) {
                return Err(format!(
                    "refusing to replace symlink target: {}",
                    catalogue.display()
                ));
            }
            if catalogue.exists() && !opts.overwrite_guidance {
                println!(
                    "SKIP existing catalogue (preserved): {}",
                    catalogue.display()
                );
            } else {
                fs::copy(skills_root.join(file), &catalogue)
                    .map_err(|e| format!("cannot install skills/{file}: {e}"))?;
                println!("INSTALLED catalogue -> {}", catalogue.display());
            }
        }
    }

    println!(
        "\nExport copies skill content only. Optional guidance installs a concise entry point; it does not install tools, grant permissions, configure hooks or guarantee skill activation. Review the result and verify discovery in the target agent/version."
    );
    Ok(())
}
