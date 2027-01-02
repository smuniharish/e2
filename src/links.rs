//! Offline check of relative Markdown links, image references and heading anchors.
use crate::util::{fence_chunks, normalize, read, rel};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const SKIP_DIRS: [&str; 4] = [".git", ".venv", "__pycache__", "target"];

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if !SKIP_DIRS.iter().any(|s| entry.file_name() == *s) {
                markdown_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

fn slug(text: &str) -> String {
    let tags = Regex::new(r"<[^>]+>").unwrap();
    let lowered = tags.replace_all(text, "").trim().to_lowercase();
    let kept = Regex::new(r"[^\w\- ]")
        .unwrap()
        .replace_all(&lowered, "")
        .into_owned();
    Regex::new(r"\s+")
        .unwrap()
        .replace_all(&kept, "-")
        .into_owned()
}

fn anchors(path: &Path) -> HashSet<String> {
    let heading = Regex::new(r"^#{1,6}\s+(.+?)\s*#*\s*$").unwrap();
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut result = HashSet::new();
    for line in read(path).unwrap_or_default().lines() {
        let Some(c) = heading.captures(line) else {
            continue;
        };
        let base = slug(&c[1]);
        let count = counts.entry(base.clone()).or_insert(0);
        result.insert(if *count == 0 {
            base.clone()
        } else {
            format!("{base}-{count}")
        });
        *count += 1;
    }
    result
}

pub fn run(root: &Path) -> bool {
    // Matches both links and images: `[text](target)` and `![alt](target)`.
    let link = Regex::new(r"!?\[[^\]]*\]\(([^)]+)\)").unwrap();
    let mut files = Vec::new();
    markdown_files(root, &mut files);
    files.sort();
    let mut errors = Vec::new();
    let mut checked = 0;
    let mut anchor_cache: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    for source in &files {
        let content: String = fence_chunks(&read(source).unwrap_or_default())
            .into_iter()
            .filter(|(code, _)| !code)
            .map(|(_, chunk)| chunk)
            .collect();
        let from = rel(root, source);
        for c in link.captures_iter(&content) {
            let target = c[1].trim().trim_matches(['<', '>']);
            if target.is_empty()
                || ["http://", "https://", "mailto:", "tel:", "data:"]
                    .iter()
                    .any(|p| target.starts_with(p))
            {
                continue;
            }
            let (destination, fragment) = match target.strip_prefix('#') {
                Some(fragment) => (source.clone(), fragment),
                None => {
                    let (path_part, fragment) = target.split_once('#').unwrap_or((target, ""));
                    let path_part = path_part.split('?').next().unwrap_or("");
                    (
                        normalize(&source.parent().unwrap_or(root).join(path_part)),
                        fragment,
                    )
                }
            };
            checked += 1;
            if !destination.starts_with(root) {
                errors.push(format!("{from}: target escapes repository root: {target}"));
            } else if !destination.exists() {
                errors.push(format!("{from}: missing target {target}"));
            } else if !fragment.is_empty()
                && destination.is_file()
                && destination
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            {
                let known = anchor_cache
                    .entry(destination.clone())
                    .or_insert_with(|| anchors(&destination));
                if !known.contains(&slug(fragment)) {
                    errors.push(format!("{from}: missing anchor {target}"));
                }
            }
        }
    }
    println!("Local Markdown links checked: {checked}");
    if !errors.is_empty() {
        for e in &errors {
            println!("ERROR: {e}");
        }
        println!("FAIL: {} broken local link(s)", errors.len());
        return false;
    }
    println!("PASS: all checked local Markdown links resolve");
    true
}
