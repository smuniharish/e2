//! Export selected skills (and optional instruction entry points) into a target project.
use crate::util::{KEBAB, canon, expand_home, fence_chunks, resolve_lenient};
use clap::ValueEnum;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Directory, beside the exported skills, that holds shared E2 files the skills link to.
const BUNDLE: &str = "_e2";
const CANONICAL: &str = "https://github.com/smuniharish/e2/blob/main/";
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\(([^)\s]+)\)").unwrap());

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
    /// Add the skills each selected skill depends on (see [`with_dependencies`]).
    pub dependencies: bool,
}

/// Adds the routing dependencies of `names`: every foundation-layer skill (the routing contract
/// loads them before any domain or specialist skill) and, transitively, each skill's routing
/// parents (a specialist is loaded alongside its parent domain skill). Returns the full sorted
/// selection and the skills that were added.
pub fn with_dependencies(
    routing: &serde_json::Value,
    names: &[String],
) -> (Vec<String>, Vec<String>) {
    let skills = &routing["skills"];
    let mut selected: BTreeSet<String> = names.iter().cloned().collect();
    if let Some(all) = skills.as_object() {
        selected.extend(
            all.iter()
                .filter(|(_, v)| v["layer"] == "foundation")
                .map(|(k, _)| k.clone()),
        );
    }
    let mut pending: Vec<String> = selected.iter().cloned().collect();
    while let Some(name) = pending.pop() {
        for parent in skills[name.as_str()]["parents"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| p.as_str())
        {
            if selected.insert(parent.to_string()) {
                pending.push(parent.to_string());
            }
        }
    }
    let requested: BTreeSet<&String> = names.iter().collect();
    let added = selected
        .iter()
        .filter(|n| !requested.contains(n))
        .cloned()
        .collect();
    (selected.into_iter().collect(), added)
}

/// Copies a directory into a path that must not exist yet. Directories are created with
/// `create_dir` and files with `create_new`, so a pre-existing path or planted symlink fails the
/// copy instead of being followed.
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        // Never follow links inside a source skill: they could pull files from outside the library.
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(std::io::Error::other(format!(
                "refusing to copy symlink {}",
                entry.path().display()
            )));
        }
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            write_new(&target, &fs::read(entry.path())?)?;
        }
    }
    Ok(())
}

/// Writes a file that must not already exist (an existing file or symlink is an error).
fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(bytes)
}

/// Creates the missing directories of `path` below `base`, refusing if any existing component
/// between them is a symlink (or Windows junction), so nothing is created through a redirect.
fn create_dirs_within(base: &Path, path: &Path) -> Result<(), String> {
    let rel = path
        .strip_prefix(base)
        .map_err(|_| format!("{} is outside {}", path.display(), base.display()))?;
    let mut current = base.to_path_buf();
    for part in rel.components() {
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(m) if m.file_type().is_symlink() => {
                return Err(format!(
                    "refusing to write through symlinked path: {}",
                    current.display()
                ));
            }
            Ok(m) if !m.is_dir() => {
                return Err(format!("not a directory: {}", current.display()));
            }
            Ok(_) => {}
            Err(_) => fs::create_dir(&current)
                .map_err(|e| format!("cannot create {}: {e}", current.display()))?,
        }
    }
    Ok(())
}

/// Every file below `dir` (relative path, bytes); any symlink inside is an error.
fn read_tree(dir: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let mut files = Vec::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(rel) = pending.pop() {
        let entries = fs::read_dir(dir.join(&rel)).map_err(|e| e.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            let child = rel.join(entry.file_name());
            if kind.is_symlink() {
                return Err(format!(
                    "refusing to merge into a bundle containing a symlink: {}",
                    entry.path().display()
                ));
            }
            if kind.is_dir() {
                pending.push(child);
            } else {
                files.push((child, fs::read(entry.path()).map_err(|e| e.to_string())?));
            }
        }
    }
    Ok(files)
}

/// Removes a file, directory tree or link (without following the link).
fn remove_path(path: &Path) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        // Directory links on Windows are removed with remove_dir.
        fs::remove_file(path).or_else(|_| fs::remove_dir(path))
    } else if meta.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Moves staged paths into place. Existing targets are first renamed to a backup beside them; any
/// failure restores every target already swapped, so a failed export leaves the destination as it
/// was. Backups are deleted only after every swap succeeded.
fn commit(swaps: &[(PathBuf, PathBuf)], tag: &str) -> Result<(), String> {
    let mut done: Vec<(&Path, Option<PathBuf>)> = Vec::new();
    let mut failure = None;
    for (staged, target) in swaps {
        if is_symlink(target) {
            failure = Some(format!(
                "refusing to replace symlink target: {}",
                target.display()
            ));
            break;
        }
        let backup = fs::symlink_metadata(target).is_ok().then(|| {
            let name = target.file_name().unwrap_or_default().to_string_lossy();
            target.with_file_name(format!(".e2-backup-{tag}-{name}"))
        });
        if let Some(b) = &backup
            && let Err(e) = fs::rename(target, b)
        {
            failure = Some(format!("cannot replace {}: {e}", target.display()));
            break;
        }
        if let Err(e) = fs::rename(staged, target) {
            if let Some(b) = &backup {
                let _ = fs::rename(b, target);
            }
            failure = Some(format!("cannot install {}: {e}", target.display()));
            break;
        }
        done.push((target, backup));
    }
    if let Some(error) = failure {
        for (target, backup) in done.into_iter().rev() {
            let _ = remove_path(target);
            if let Some(b) = backup {
                let _ = fs::rename(b, target);
            }
        }
        return Err(error);
    }
    for backup in done.into_iter().filter_map(|(_, b)| b) {
        let _ = remove_path(&backup);
    }
    Ok(())
}

/// Confirms a staged tree before it is swapped in: no links except the exported skill links in
/// symlink mode, every path stays inside the staging directory and copied skills have a SKILL.md.
fn verify_stage(stage: &Path, links: &HashSet<&str>, copied: &[String]) -> Result<(), String> {
    let base = canon(stage).map_err(|e| e.to_string())?;
    let mut pending = vec![stage.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            let top = dir == stage;
            if kind.is_symlink() {
                if top && links.contains(entry.file_name().to_string_lossy().as_ref()) {
                    continue;
                }
                return Err(format!(
                    "staged export contains a symlink: {}",
                    path.display()
                ));
            }
            if !canon(&path).is_ok_and(|p| p.starts_with(&base)) {
                return Err(format!("staged path escapes staging: {}", path.display()));
            }
            if kind.is_dir() {
                pending.push(path);
            }
        }
    }
    for name in copied {
        if !stage.join(name).join("SKILL.md").is_file() {
            return Err(format!("staged skill {name} has no SKILL.md"));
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

/// Lexically normalises a `/`-separated, root-relative path; `None` if it escapes the root.
fn norm(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// Relative `/`-path from directory `from` to file `to` (both root-relative).
fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    let to: Vec<&str> = to.split('/').collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out = vec![".."; from.len() - common];
    out.extend(&to[common..]);
    out.join("/")
}

/// Root-relative target and fragment of a local Markdown link in a file at `origin`.
fn resolve(link: &str, origin: &str) -> Option<(String, String)> {
    if link.contains("://") || link.starts_with(['#', '/']) || link.starts_with("mailto:") {
        return None;
    }
    let (path, fragment) = link
        .split_once('#')
        .map_or((link, String::new()), |(p, f)| (p, format!("#{f}")));
    Some((norm(&format!("{}/{path}", parent(origin)))?, fragment))
}

/// Guidance directories followed transitively from bundled Markdown. Evidence, evaluation records
/// and registries stay linked to the canonical repository.
const TRANSITIVE: &[&str] = &[
    "playbooks/",
    "workflows/",
    "principles/",
    "sectors/",
    "jurisdiction/",
    "schemas/",
];

const PROTOCOL_ENTRY_POINTS: &[&str] = &[
    "playbooks/SELECTION.md",
    "playbooks/README.md",
    "workflows/README.md",
    "workflows/process-interfaces.json",
    "sectors/README.md",
    "jurisdiction/README.md",
];

/// Files outside `skills/` that the exported skills (and, with `catalogue`, the skill catalogue)
/// link to, followed transitively through bundled Markdown in guidance directories so a bundled
/// playbook's workflow definitions resolve offline. Links to anything not bundled are rewritten to
/// the canonical repository.
fn shared_files(root: &Path, names: &[String], catalogue: bool) -> BTreeSet<String> {
    let mut seeds: Vec<PathBuf> = names
        .iter()
        .flat_map(|name| walk(&root.join("skills").join(name)))
        .collect();
    if catalogue {
        seeds.extend(["SELECTION.md", "README.md"].map(|f| root.join("skills").join(f)));
    }
    let mut found = BTreeSet::new();
    let mut queue: Vec<(PathBuf, bool)> = seeds.into_iter().map(|p| (p, true)).collect();
    if catalogue {
        // Entry points AGENT_OPERATING_PROTOCOL.md names by path; the protocol is installed with
        // the catalogue, so they must resolve offline too.
        for entry in PROTOCOL_ENTRY_POINTS {
            let path = root.join(entry);
            if path.is_file() && !is_symlink(&path) && found.insert(entry.to_string()) {
                queue.push((path, false));
            }
        }
    }
    while let Some((file, seed)) = queue.pop() {
        if file.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let rel = file.strip_prefix(root).unwrap_or(&file);
        let origin = rel.to_string_lossy().replace('\\', "/");
        let text = fs::read_to_string(&file).unwrap_or_default();
        for link in fence_chunks(&text)
            .into_iter()
            .filter(|(code, _)| !code)
            .flat_map(|(_, chunk)| LINK.captures_iter(chunk))
        {
            let Some((target, _)) = resolve(&link[1], &origin) else {
                continue;
            };
            let path = root.join(&target);
            if !target.starts_with("skills/")
                && (seed || TRANSITIVE.iter().any(|d| target.starts_with(d)))
                && path.is_file()
                && !is_symlink(&path)
                && found.insert(target)
            {
                queue.push((path, false));
            }
        }
    }
    found
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// Where a root-relative E2 file lives in the export, relative to the skills directory.
struct Layout<'a> {
    skills: &'a HashSet<&'a str>,
    shared: &'a BTreeSet<String>,
    catalogue: bool,
}

impl Layout<'_> {
    fn place(&self, target: &str) -> Option<String> {
        if let Some(rest) = target.strip_prefix("skills/") {
            let (skill, _) = rest.split_once('/').unwrap_or((rest, ""));
            let catalogue = matches!(rest, "SELECTION.md" | "README.md");
            return (self.skills.contains(skill) || (catalogue && self.catalogue))
                .then(|| rest.to_string());
        }
        self.shared
            .contains(target)
            .then(|| format!("{BUNDLE}/{target}"))
    }

    /// Rewrites links that leave the file's own skill so they resolve inside the export.
    /// Fenced code is left untouched.
    fn rewrite(&self, text: &str, origin: &str, placed: &str) -> String {
        fence_chunks(text)
            .into_iter()
            .map(|(code, chunk)| {
                if code {
                    chunk.to_string()
                } else {
                    self.rewrite_prose(chunk, origin, placed)
                }
            })
            .collect()
    }

    fn rewrite_prose(&self, text: &str, origin: &str, placed: &str) -> String {
        let own = origin
            .strip_prefix("skills/")
            .and_then(|r| r.split_once('/'))
            .map(|(skill, _)| format!("skills/{skill}/"));
        LINK.replace_all(text, |c: &regex::Captures| {
            let Some((target, fragment)) = resolve(&c[1], origin) else {
                return c[0].to_string();
            };
            if own.as_deref().is_some_and(|own| target.starts_with(own)) {
                return c[0].to_string();
            }
            let new = match self.place(&target) {
                Some(place) => format!("{}{fragment}", relative(parent(placed), &place)),
                None => format!("{CANONICAL}{target}{fragment}"),
            };
            format!("]({new})")
        })
        .into_owned()
    }

    fn rewrite_file(&self, file: &Path, origin: &str, placed: &str) -> std::io::Result<()> {
        let text = fs::read_to_string(file)?;
        let new = self.rewrite(&text, origin, placed);
        if new != text {
            fs::write(file, new)?;
        }
        Ok(())
    }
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
    let names = if opts.all {
        names
    } else if opts.dependencies {
        let routing = crate::util::read_json(&root.join("skills/routing.json"))?;
        let (selection, added) = with_dependencies(&routing, &names);
        if !added.is_empty() {
            println!("DEPENDENCIES added: {}", added.join(", "));
        }
        selection
    } else {
        println!(
            "WARNING: --no-dependencies: foundation and parent domain skills are not exported; links to them point to the canonical repository and need network access"
        );
        names
    };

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
    match &repo {
        Some(repo) => create_dirs_within(repo, &dest)?,
        None => fs::create_dir_all(&dest)
            .map_err(|e| format!("cannot create {}: {e}", dest.display()))?,
    }
    let dest = canon(&dest).map_err(|e| e.to_string())?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tag = format!("{}-{nanos}", std::process::id());
    let stage = dest.join(format!(".e2-staging-{tag}"));
    fs::create_dir(&stage).map_err(|e| format!("cannot create {}: {e}", stage.display()))?;
    let mut temps = Vec::new();
    let ctx = Staging {
        root,
        opts: &opts,
        dest: &dest,
        repo: repo.as_deref(),
        stage: &stage,
        tag: &tag,
    };
    let result = stage_and_commit(&ctx, &names, &mut temps);
    let _ = remove_path(&stage);
    for temp in temps {
        let _ = remove_path(&temp);
    }
    result?;

    println!(
        "\nExport copies skill content plus the shared E2 files the skills link to (under {BUNDLE}/; links are rewritten to resolve locally, or to the canonical E2 repository when the target is not exported). Optional guidance installs a concise entry point; it does not install tools, grant permissions, configure hooks or guarantee skill activation. Review the result and verify discovery in the target agent/version."
    );
    Ok(())
}

/// Where an export is staged and where it is committed.
struct Staging<'a> {
    root: &'a Path,
    opts: &'a Options,
    dest: &'a Path,
    repo: Option<&'a Path>,
    stage: &'a Path,
    tag: &'a str,
}

/// Builds the complete export in the staging directory (and guidance in temporary files beside
/// their targets), verifies it, then swaps everything into place with rollback on failure.
/// `temps` collects temporary paths for the caller to clean up whatever the outcome.
fn stage_and_commit(
    ctx: &Staging,
    names: &[String],
    temps: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let (root, opts, dest, stage) = (ctx.root, ctx.opts, ctx.dest, ctx.stage);
    let skills_root = root.join("skills");
    let mut swaps: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut exported = Vec::new();
    let mut messages = Vec::new();
    for name in names {
        let target = dest.join(name);
        if is_symlink(&target) {
            return Err(format!(
                "refusing to replace symlink target: {}",
                target.display()
            ));
        }
        if fs::symlink_metadata(&target).is_ok() {
            if !canon(&target).is_ok_and(|p| p.starts_with(dest)) {
                return Err(format!(
                    "target resolves outside destination: {}",
                    target.display()
                ));
            }
            if !opts.overwrite {
                println!("SKIP existing: {}", target.display());
                continue;
            }
        }
        let staged = stage.join(name);
        let source = skills_root.join(name);
        let result = match opts.mode {
            Mode::Symlink => link_dir(&canon(&source).map_err(|e| e.to_string())?, &staged),
            Mode::Copy => copy_dir(&source, &staged),
        };
        result.map_err(|e| format!("cannot export {name}: {e}"))?;
        swaps.push((staged, target.clone()));
        exported.push(name.clone());
        messages.push(format!("EXPORTED {name} -> {}", target.display()));
    }

    let all: HashSet<&str> = names.iter().map(String::as_str).collect();
    let shared = if opts.mode == Mode::Copy {
        shared_files(root, names, opts.install_guidance)
    } else {
        BTreeSet::new()
    };
    let layout = Layout {
        skills: &all,
        shared: &shared,
        catalogue: opts.install_guidance,
    };
    if opts.mode == Mode::Copy {
        for name in &exported {
            for file in walk(&stage.join(name)) {
                if file.extension().is_some_and(|e| e == "md") {
                    let rel = file.strip_prefix(stage).unwrap_or(&file);
                    let placed = rel.to_string_lossy().replace('\\', "/");
                    layout
                        .rewrite_file(&file, &format!("skills/{placed}"), &placed)
                        .map_err(|e| e.to_string())?;
                }
            }
        }
    }
    if !shared.is_empty() {
        let bundle = dest.join(BUNDLE);
        if is_symlink(&bundle) {
            return Err(format!(
                "refusing to replace symlink target: {}",
                bundle.display()
            ));
        }
        // The bundle is shared by earlier exports, so the staged bundle keeps its current files
        // (which must not contain links) and overlays the files this export needs.
        let mut files: BTreeMap<PathBuf, Vec<u8>> = BTreeMap::new();
        if bundle.is_dir() {
            files.extend(read_tree(&bundle)?);
        }
        for file in &shared {
            let placed = format!("{BUNDLE}/{file}");
            let bytes =
                fs::read(root.join(file)).map_err(|e| format!("cannot bundle {file}: {e}"))?;
            let bytes = if file.ends_with(".md") {
                let text = String::from_utf8_lossy(&bytes);
                layout.rewrite(&text, file, &placed).into_bytes()
            } else {
                bytes
            };
            files.insert(PathBuf::from(file), bytes);
        }
        let staged = stage.join(BUNDLE);
        fs::create_dir(&staged).map_err(|e| e.to_string())?;
        for (rel, bytes) in &files {
            let out = staged.join(rel);
            if let Some(dir) = out.parent() {
                create_dirs_within(&staged, dir)?;
            }
            write_new(&out, bytes).map_err(|e| format!("cannot bundle {}: {e}", rel.display()))?;
        }
        swaps.push((staged, bundle.clone()));
        messages.push(format!(
            "BUNDLED {} shared E2 file(s) -> {}",
            shared.len(),
            bundle.display()
        ));
    }

    if let (true, Some(target), Some(repo)) = (opts.install_guidance, opts.target, ctx.repo) {
        for (relative, source) in target.guidance() {
            let guidance = repo.join(relative);
            if let Some(parent) = guidance.parent() {
                create_dirs_within(repo, parent)?;
            }
            if is_symlink(&guidance) || !resolve_lenient(&guidance).starts_with(repo) {
                return Err(format!(
                    "refusing unsafe guidance target path: {}",
                    guidance.display()
                ));
            }
            if guidance.exists() && !opts.overwrite_guidance {
                println!("SKIP existing guidance (preserved): {}", guidance.display());
                continue;
            }
            let name = guidance.file_name().unwrap_or_default().to_string_lossy();
            let temp = guidance.with_file_name(format!(".e2-staging-{}-{name}", ctx.tag));
            let bytes = fs::read(root.join(source))
                .map_err(|e| format!("cannot install {relative}: {e}"))?;
            temps.push(temp.clone());
            write_new(&temp, &bytes).map_err(|e| format!("cannot install {relative}: {e}"))?;
            swaps.push((temp, guidance.clone()));
            messages.push(format!("INSTALLED guidance -> {}", guidance.display()));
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
                continue;
            }
            let text = fs::read_to_string(skills_root.join(file))
                .map_err(|e| format!("cannot install skills/{file}: {e}"))?;
            let text = if opts.mode == Mode::Copy {
                layout.rewrite(&text, &format!("skills/{file}"), file)
            } else {
                text
            };
            let staged = stage.join(file);
            write_new(&staged, text.as_bytes())
                .map_err(|e| format!("cannot install skills/{file}: {e}"))?;
            swaps.push((staged, catalogue.clone()));
            messages.push(format!("INSTALLED catalogue -> {}", catalogue.display()));
        }
    }

    let links: HashSet<&str> = if opts.mode == Mode::Symlink {
        exported.iter().map(String::as_str).collect()
    } else {
        HashSet::new()
    };
    let copied: &[String] = if opts.mode == Mode::Copy {
        &exported
    } else {
        &[]
    };
    verify_stage(stage, &links, copied)?;
    commit(&swaps, ctx.tag)?;
    for message in messages {
        println!("{message}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn selective_export_adds_foundations_and_parent_chain() {
        let routing = json!({"skills": {
            "professional-foundations": {"layer": "foundation"},
            "engineering-foundations": {"layer": "foundation"},
            "backend-engineering": {"layer": "domain"},
            "embedded-systems": {"layer": "domain"},
            "c-cpp-engineering": {"layer": "specialist", "parents": ["backend-engineering", "embedded-systems"]},
            "finance-accounting": {"layer": "domain"}
        }});
        let (all, added) = with_dependencies(&routing, &["c-cpp-engineering".to_string()]);
        assert_eq!(
            all,
            [
                "backend-engineering",
                "c-cpp-engineering",
                "embedded-systems",
                "engineering-foundations",
                "professional-foundations"
            ]
        );
        assert!(!added.contains(&"c-cpp-engineering".to_string()));
        assert!(!all.contains(&"finance-accounting".to_string()));
    }
}
