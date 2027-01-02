//! Ambiguity-aware source language detection against `languages/registry.json`.
//!
//! Evidence is applied in order of strength: exact filename, shebang interpreter, extension
//! candidates, then small content markers that separate languages sharing an extension. When
//! the evidence does not single out one language, the result is `ambiguous` with every
//! remaining candidate; the detector never picks one by registry order.
use crate::knowledge::LANGUAGES;
use crate::util::{read_json, str_list};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

/// Bytes of content inspected for a shebang and content markers.
const SAMPLE: u64 = 64 * 1024;

/// (extension, language, marker). A marker is positive evidence for its language among the
/// extension's candidates; languages without a marker can only win by elimination through
/// `DIALECTS`, never by default.
static MARKERS: LazyLock<Vec<(&str, &str, Regex)>> = LazyLock::new(|| {
    [
        (
            ".h",
            "objective-c",
            r"(?m)^\s*(@interface|@implementation|@protocol|#import)\b",
        ),
        (
            ".h",
            "cpp",
            r"(?m)^\s*(class\s+\w+|namespace\b|template\s*<)|\bstd::",
        ),
        (
            ".m",
            "objective-c",
            r"(?m)^\s*(@interface|@implementation|@protocol|#import)\b",
        ),
        (
            ".m",
            "matlab",
            r"(?m)^\s*(function\b.*=|%\{|end(function)?\s*$)",
        ),
        (
            ".m",
            "octave",
            r"(?m)^\s*(function\b.*=|%\{|end(function)?\s*$)",
        ),
        (".m", "wolfram", r"(?m)^\s*\(\*|\w+\[[^\]]*_\]\s*:="),
        (
            ".mm",
            "objcpp",
            r"(?m)^\s*(@interface|@implementation|#import)\b",
        ),
        (".mm", "metamath", r"\$[cvfeap]\s"),
        (".pl", "prolog", r"(?m)^\s*:-|^[a-z]\w*(\([^)]*\))?\s*:-"),
        (
            ".pl",
            "perl",
            r"(?m)^\s*(use\s+(strict|warnings)\b|my\s+[$@%]|sub\s+\w+\s*\{)",
        ),
        (
            ".v",
            "verilog",
            r"(?m)^\s*(module\s+\w+\s*[(#;]|endmodule\b)|\balways\s*@",
        ),
        (
            ".v",
            "coq",
            r"(?m)^\s*(Theorem|Lemma|Proof|Qed|Inductive|Require\s+Import)\b",
        ),
        (".v", "v", r"(?m)^\s*(fn\s+\w+\s*\(|module\s+\w+\s*$)"),
        (
            ".sql",
            "tsql",
            r"(?mi)^\s*GO\s*$|@@\w+|\bBEGIN\s+TRAN|\bNVARCHAR\b",
        ),
        (
            ".sql",
            "plsql",
            r"(?i)\bCREATE\s+(OR\s+REPLACE\s+)?PACKAGE\b|\bDBMS_\w+",
        ),
        (".s", "asm", r"(?m)^\s*\.(text|globl|global|section|data)\b"),
        (".s", "m68k", r"(?i)\bmove\.[bwl]\s"),
        (
            ".asm",
            "nasm",
            r"(?mi)^\s*(section|global|extern|bits)\s|\bres[bwdq]\b",
        ),
        (".asm", "m68k", r"(?i)\bmove\.[bwl]\s"),
        (".inc", "php-only", r"<\?php"),
        (".inc", "sourcepawn", r"#include\s*<sourcemod>"),
        (".cl", "opencl", r"__kernel\b|\bget_global_id\s*\("),
        (
            ".cl",
            "commonlisp",
            r"(?m)^\s*\((defun|defpackage|in-package|defmacro)\b",
        ),
        (
            ".mo",
            "modelica",
            r"(?m)^\s*(model|package|within|connector)\s",
        ),
        (".mo", "motoko", r#"(?m)^\s*(actor\b|import\s+\w+\s+"mo:)"#),
        (
            ".sv",
            "systemverilog",
            r"\b(logic|always_ff|always_comb|interface|class)\b",
        ),
        (
            ".svh",
            "systemverilog",
            r"\b(logic|always_ff|always_comb|interface|class)\b",
        ),
        (".ftl", "freemarker", r"<#|\$\{"),
        (".ftl", "fluent", r"(?m)^[a-z][\w-]*\s*=\s*\S"),
        (".cql", "cypher", r"(?i)\b(MATCH|MERGE)\s*\("),
        (".cql", "cql", r"(?i)\bCREATE\s+KEYSPACE\b"),
        (
            ".json",
            "json-schema",
            r#""\$schema"\s*:\s*"[^"]*json-schema"#,
        ),
        (".scala", "chisel", r"import\s+chisel3"),
        (".tla", "pluscal", r"--(fair\s+)?algorithm\b"),
    ]
    .into_iter()
    .map(|(ext, lang, re)| (ext, lang, Regex::new(re).unwrap()))
    .collect()
});

/// (dialect, general language): a dialect is kept only with positive marker evidence, so a
/// plain `.sql` file is SQL and a plain `.json` file is JSON.
const DIALECTS: &[(&str, &str)] = &[
    ("json-schema", "json"),
    ("php-only", "php"),
    ("chisel", "scala"),
    ("tsql", "sql"),
    ("plsql", "sql"),
    ("pluscal", "tlaplus"),
];

#[derive(Debug, PartialEq)]
pub struct Detection {
    pub status: &'static str,
    pub candidates: Vec<String>,
    pub evidence: Vec<String>,
}

struct Index {
    names: BTreeMap<String, String>,
    by_filename: BTreeMap<String, BTreeSet<String>>,
    by_extension: BTreeMap<String, BTreeSet<String>>,
    by_alias: BTreeMap<String, String>,
}

impl Index {
    fn new(registry: &Value) -> Self {
        let mut index = Index {
            names: BTreeMap::new(),
            by_filename: BTreeMap::new(),
            by_extension: BTreeMap::new(),
            by_alias: BTreeMap::new(),
        };
        for l in registry["languages"].as_array().into_iter().flatten() {
            let id = l["id"].as_str().unwrap_or_default().to_string();
            index
                .names
                .insert(id.clone(), l["name"].as_str().unwrap_or_default().into());
            for f in str_list(l.get("filenames")) {
                index.by_filename.entry(f).or_default().insert(id.clone());
            }
            for e in str_list(l.get("extensions")) {
                index
                    .by_extension
                    .entry(e.to_lowercase())
                    .or_default()
                    .insert(id.clone());
            }
            index.by_alias.entry(id.clone()).or_insert(id.clone());
            for a in str_list(l.get("aliases")) {
                index.by_alias.entry(a.to_lowercase()).or_insert(id.clone());
            }
        }
        // An id always wins over another language's alias of the same name.
        for id in index.names.keys() {
            index.by_alias.insert(id.clone(), id.clone());
        }
        index
    }

    /// Candidates for the longest registered extension suffix (`.schema.json` before `.json`).
    fn extension(&self, file_name: &str) -> Option<(String, BTreeSet<String>)> {
        let lower = file_name.to_lowercase();
        let mut best: Option<(&String, &BTreeSet<String>)> = None;
        for (i, _) in lower.match_indices('.') {
            if let Some((ext, langs)) = self.by_extension.get_key_value(&lower[i..]) {
                best = Some((ext, langs));
                break;
            }
        }
        best.map(|(e, l)| (e.clone(), l.clone()))
    }

    fn interpreter(&self, first_line: &str) -> Option<(String, String)> {
        let line = first_line.strip_prefix("#!")?;
        let mut words = line.split_whitespace();
        let mut program = words.next()?.rsplit('/').next()?.to_string();
        if program == "env" {
            program = words
                .find(|w| !w.starts_with('-') && !w.contains('='))?
                .into();
        }
        let base = program.to_lowercase();
        let trimmed = base.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        [base.as_str(), trimmed]
            .iter()
            .find_map(|name| self.by_alias.get(*name))
            .map(|id| (program.clone(), id.clone()))
    }
}

fn detect_with(index: &Index, file_name: &str, content: Option<&str>) -> Detection {
    let mut evidence = Vec::new();
    if let Some(langs) = index.by_filename.get(file_name) {
        evidence.push(format!("filename '{file_name}' is registered"));
        return finish(langs.iter().cloned().collect(), evidence);
    }
    if let Some((program, id)) = content
        .and_then(|c| c.lines().next())
        .and_then(|l| index.interpreter(l))
    {
        evidence.push(format!("shebang interpreter '{program}'"));
        return finish(vec![id], evidence);
    }
    let Some((ext, langs)) = index.extension(file_name) else {
        evidence.push("no registered filename, shebang or extension".into());
        return finish(Vec::new(), evidence);
    };
    let mut candidates: Vec<String> = langs.into_iter().collect();
    evidence.push(format!(
        "extension '{ext}' is registered for {}",
        candidates.join(", ")
    ));
    if candidates.len() > 1 {
        match content {
            Some(text) => {
                let marked: Vec<String> = candidates
                    .iter()
                    .filter(|c| {
                        MARKERS
                            .iter()
                            .any(|(e, lang, re)| *e == ext && lang == c && re.is_match(text))
                    })
                    .cloned()
                    .collect();
                if !marked.is_empty() {
                    evidence.push(format!("content markers for {}", marked.join(", ")));
                    candidates = marked;
                } else {
                    let before = candidates.clone();
                    candidates.retain(|c| {
                        !DIALECTS
                            .iter()
                            .any(|(d, general)| d == c && before.iter().any(|b| b == general))
                    });
                    if candidates.len() < before.len() {
                        evidence.push(
                            "no dialect markers; dialect candidates dropped in favour of the general language".into(),
                        );
                    }
                }
            }
            None => evidence.push("content not available; markers not checked".into()),
        }
    }
    finish(candidates, evidence)
}

fn finish(candidates: Vec<String>, evidence: Vec<String>) -> Detection {
    let status = match candidates.len() {
        0 => "unknown",
        1 => "detected",
        _ => "ambiguous",
    };
    Detection {
        status,
        candidates,
        evidence,
    }
}

fn sample(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(SAMPLE)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Prints one result per path; returns false only when the registry cannot be read.
pub fn run(root: &Path, paths: &[std::path::PathBuf], as_json: bool) -> bool {
    let registry = match read_json(&root.join(LANGUAGES)) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("ERROR: {e}");
            return false;
        }
    };
    let index = Index::new(&registry);
    let mut results = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let content = path.is_file().then(|| sample(path)).flatten();
        let d = detect_with(&index, &name, content.as_deref());
        if as_json {
            results.push(json!({
                "path": path.display().to_string(),
                "status": d.status,
                "candidates": d.candidates,
                "evidence": d.evidence,
            }));
        } else {
            let names: Vec<String> = d
                .candidates
                .iter()
                .map(|c| format!("{c} ({})", index.names[c]))
                .collect();
            println!(
                "{}: {} {}\n  evidence: {}",
                path.display(),
                d.status.to_uppercase(),
                names.join(", "),
                d.evidence.join("; ")
            );
        }
    }
    if as_json {
        println!("{}", serde_json::to_string_pretty(&results).unwrap());
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Index {
        Index::new(&json!({"languages": [
            {"id": "c", "name": "C", "extensions": [".c", ".h"], "aliases": []},
            {"id": "cpp", "name": "C++", "extensions": [".cpp", ".h"], "aliases": ["c++"]},
            {"id": "objective-c", "name": "Objective-C", "extensions": [".m", ".h"], "aliases": []},
            {"id": "perl", "name": "Perl", "extensions": [".pl"], "filenames": ["Makefile.PL"], "aliases": []},
            {"id": "prolog", "name": "Prolog", "extensions": [".pl"], "aliases": []},
            {"id": "python", "name": "Python", "extensions": [".py"], "aliases": ["python3"]},
            {"id": "sql", "name": "SQL", "extensions": [".sql"], "aliases": []},
            {"id": "tsql", "name": "T-SQL", "extensions": [".sql"], "aliases": []},
            {"id": "json", "name": "JSON", "extensions": [".json"], "aliases": []},
            {"id": "json-schema", "name": "JSON Schema", "extensions": [".schema.json", ".json"], "aliases": []}
        ]}))
    }

    fn detect(name: &str, content: Option<&str>) -> (String, Vec<String>) {
        let d = detect_with(&index(), name, content);
        (d.status.to_string(), d.candidates)
    }

    #[test]
    fn shared_extension_without_markers_stays_ambiguous() {
        let (status, candidates) = detect("util.h", Some("int add(int a, int b);\n"));
        assert_eq!(status, "ambiguous");
        assert_eq!(candidates, ["c", "cpp", "objective-c"]);
        assert_eq!(detect("util.h", None).0, "ambiguous");
    }

    #[test]
    fn content_markers_resolve_shared_extensions() {
        assert_eq!(
            detect("v.h", Some("namespace app {\nclass V;\n}\n")).1,
            ["cpp"]
        );
        assert_eq!(
            detect("a.pl", Some("parent(a, b).\nanc(X, Y) :- parent(X, Y).\n")).1,
            ["prolog"]
        );
        assert_eq!(
            detect("a.pl", Some("use strict;\nmy $x = 1;\n")).1,
            ["perl"]
        );
        assert_eq!(detect("q.sql", Some("SELECT 1\nGO\n")).1, ["tsql"]);
    }

    #[test]
    fn dialects_need_positive_evidence() {
        assert_eq!(detect("q.sql", Some("SELECT * FROM t;\n")).1, ["sql"]);
        assert_eq!(detect("data.json", Some("{\"a\": 1}")).1, ["json"]);
        assert_eq!(detect("x.schema.json", Some("{}")).1, ["json-schema"]);
    }

    #[test]
    fn filename_and_shebang_take_precedence() {
        assert_eq!(detect("Makefile.PL", Some("use strict;")).1, ["perl"]);
        assert_eq!(
            detect("tool", Some("#!/usr/bin/env python3\nprint(1)\n")).1,
            ["python"]
        );
        assert_eq!(detect("tool", Some("echo hi\n")).0, "unknown");
        assert_eq!(detect("notes.xyz", None).0, "unknown");
    }
}
