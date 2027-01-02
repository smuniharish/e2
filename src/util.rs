//! Shared helpers: repository discovery, path handling, text and JSON utilities.
use regex::Regex;
use serde_json::Value;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

pub static KEBAB: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap());

/// Reads UTF-8 text with Windows line endings normalised to `\n`.
pub fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path)
        .map(|t| t.replace("\r\n", "\n"))
        .map_err(|e| format!("cannot read {}: {e}", path.display()))
}

pub fn read_json(path: &Path) -> Result<Value, String> {
    serde_json::from_str(&read(path)?)
        .map_err(|e| format!("invalid JSON in {}: {e}", path.display()))
}

/// Splits Markdown into `(is_code, chunk)` runs of whole lines; fenced code blocks
/// (```` ``` ```` or `~~~`) are code, because Markdown renders no links inside them.
pub fn fence_chunks(text: &str) -> Vec<(bool, &str)> {
    let mut chunks = Vec::new();
    let (mut start, mut pos, mut fence): (usize, usize, Option<(char, usize)>) = (0, 0, None);
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().filter(|c| *c == '`' || *c == '~');
        let run = marker.map_or(0, |m| trimmed.chars().take_while(|c| *c == m).count());
        match (fence, marker) {
            (None, Some(m)) if run >= 3 => {
                chunks.push((false, &text[start..pos]));
                start = pos;
                fence = Some((m, run));
            }
            (Some((f, n)), Some(m)) if m == f && run >= n && trimmed[run..].trim().is_empty() => {
                chunks.push((true, &text[start..pos + line.len()]));
                start = pos + line.len();
                fence = None;
            }
            _ => {}
        }
        pos += line.len();
    }
    chunks.push((fence.is_some(), &text[start..]));
    chunks.retain(|(_, c)| !c.is_empty());
    chunks
}

fn is_root(dir: &Path) -> bool {
    dir.join("skills/SELECTION.md").is_file() && dir.join("evidence/source-registry.yaml").is_file()
}

/// Finds the E2 checkout: `--root`, then the current directory or a parent, then the build checkout.
pub fn find_root(explicit: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(dir) = explicit {
        let dir = canon(dir).map_err(|e| format!("cannot open --root {}: {e}", dir.display()))?;
        return if is_root(&dir) {
            Ok(dir)
        } else {
            Err(format!("not an E2 repository: {}", dir.display()))
        };
    }
    if let Ok(cwd) = std::env::current_dir()
        && let Some(dir) = cwd.ancestors().find(|d| is_root(d))
    {
        return canon(dir).map_err(|e| e.to_string());
    }
    let built = Path::new(env!("CARGO_MANIFEST_DIR"));
    if is_root(built) {
        return canon(built).map_err(|e| e.to_string());
    }
    Err("cannot find the E2 repository; run inside a clone or pass --root".into())
}

/// Canonicalises a path, dropping the Windows verbatim prefix so paths print and compare cleanly.
pub fn canon(path: &Path) -> std::io::Result<PathBuf> {
    let resolved = fs::canonicalize(path)?;
    #[cfg(windows)]
    {
        let text = resolved.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\")
            && !rest.starts_with("UNC\\")
        {
            return Ok(PathBuf::from(rest.to_string()));
        }
    }
    Ok(resolved)
}

/// Removes `.` and `..` components without touching the file system.
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Resolves symlinks in the longest existing prefix of `path`; missing trailing parts are kept as-is.
pub fn resolve_lenient(path: &Path) -> PathBuf {
    let absolute = normalize(&std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()));
    let mut existing = absolute.clone();
    let mut missing = Vec::new();
    loop {
        if let Ok(resolved) = canon(&existing) {
            return missing
                .iter()
                .rev()
                .fold(resolved, |acc, part| acc.join(part));
        }
        match (
            existing.file_name().map(|n| n.to_os_string()),
            existing.parent(),
        ) {
            (Some(name), Some(parent)) => {
                missing.push(name);
                existing = parent.to_path_buf();
            }
            _ => return absolute,
        }
    }
}

pub fn expand_home(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if (text == "~" || text.starts_with("~/") || text.starts_with("~\\"))
        && let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
    {
        return PathBuf::from(home).join(text[1..].trim_start_matches(['/', '\\']));
    }
    path.to_path_buf()
}

pub fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Sorted `skills/*/SKILL.md` paths.
pub fn skill_files(root: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(root.join("skills"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("SKILL.md"))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    files
}

pub fn skill_names(root: &Path) -> std::collections::BTreeSet<String> {
    skill_files(root)
        .iter()
        .filter_map(|p| p.parent()?.file_name()?.to_str().map(String::from))
        .collect()
}

/// Sorted files in `dir` with the given extension.
pub fn files_with_ext(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == ext))
        .collect();
    files.sort();
    files
}

/// Text after a line that equals `heading`, up to the next `## ` line.
/// With `to_end`, a missing next heading means "to the end of the text"; otherwise there is no match.
pub fn section<'a>(text: &'a str, heading: &str, to_end: bool) -> Option<&'a str> {
    let needle = format!("{heading}\n");
    let start = text
        .match_indices(&needle)
        .find(|(i, _)| *i == 0 || text.as_bytes()[i - 1] == b'\n')
        .map(|(i, _)| i + needle.len())?;
    let rest = &text[start..];
    if rest.starts_with("## ") {
        return Some("");
    }
    match rest.find("\n## ") {
        Some(end) => Some(&rest[..=end]),
        None if to_end => Some(rest),
        None => None,
    }
}

/// Blocks that follow each line starting with `prefix` (the YAML list-item splitter used for the registry).
pub fn blocks_after<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    let mut starts: Vec<usize> = text
        .match_indices(prefix)
        .filter(|(i, _)| *i == 0 || text.as_bytes()[i - 1] == b'\n')
        .map(|(i, _)| i)
        .collect();
    starts.push(text.len());
    starts
        .windows(2)
        .map(|w| &text[w[0] + prefix.len()..w[1]])
        .collect()
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

pub fn len_of(value: Option<&Value>) -> usize {
    match value {
        Some(Value::Array(a)) => a.len(),
        Some(Value::String(s)) => s.chars().count(),
        Some(Value::Object(o)) => o.len(),
        _ => 0,
    }
}

/// Human-readable value: strings unquoted, missing values as `None`.
pub fn disp(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "None".into(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// Formats names as a list, e.g. `['a', 'b']`.
pub fn list<I, S>(items: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let quoted: Vec<String> = items
        .into_iter()
        .map(|s| format!("'{}'", s.as_ref()))
        .collect();
    format!("[{}]", quoted.join(", "))
}

pub fn str_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|v| disp(Some(v))).collect())
        .unwrap_or_default()
}

/// Prints errors and returns whether the check passed.
pub fn report(errors: &[String], fail_label: &str) -> bool {
    for e in errors {
        println!("ERROR: {e}");
    }
    if !errors.is_empty() && !fail_label.is_empty() {
        println!("{fail_label}: {} error(s)", errors.len());
    }
    errors.is_empty()
}

#[cfg(test)]
mod tests {
    use super::fence_chunks;

    #[test]
    fn fence_chunks_separates_code_from_prose() {
        let text = "a [x](y.md)\n````md\ndef f[A](a: A)\n```\n````\nb\n~~~\nopen";
        let chunks = fence_chunks(text);
        assert_eq!(
            chunks,
            vec![
                (false, "a [x](y.md)\n"),
                (true, "````md\ndef f[A](a: A)\n```\n````\n"),
                (false, "b\n"),
                (true, "~~~\nopen"),
            ]
        );
        assert_eq!(chunks.iter().map(|(_, c)| *c).collect::<String>(), text);
    }
}
