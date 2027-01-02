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
        (".inc", "php", r"<\?php"),
        (".inc", "sourcepawn", r"#include\s*<sourcemod>"),
        (".inc", "pawn", r"#include\s*<a_samp>|(?m)^\s*native\s+\w+\s*\("),
        (
            ".inc",
            "pascal",
            r"(?mi)^\s*(procedure|function)\s+\w+[^;]*;|^\s*(unit|uses|interface|implementation)\b",
        ),
        (
            ".inc",
            "sql",
            r"(?i)\b(SELECT\s+.+\s+FROM|INSERT\s+INTO|CREATE\s+TABLE)\b",
        ),
        (
            ".inc",
            "html",
            r"(?i)<(html|head|body|div|table|span|p|ul|a)[\s>]",
        ),
        (
            ".inc",
            "bitbake",
            r#"(?m)^\s*(inherit|require)\s+\S|^[A-Z][A-Z0-9_]*(:\w+)?\s*[?:+.]?=\s*""#,
        ),
        (".hh", "hack", r"<\?hh"),
        (
            ".hh",
            "cpp",
            r"(?m)^\s*(#include|class\s+\w+|namespace\b|template\s*<)|\bstd::",
        ),
        (".php", "hack", r"<\?hh"),
        (".php", "php", r"<\?php|<\?="),
        (
            ".cls",
            "apex",
            r"\b(public|private|global)\s+((virtual|abstract|with\s+sharing|without\s+sharing|inherited\s+sharing)\s+)*class\b",
        ),
        (
            ".cls",
            "latex",
            r"\\(ProvidesClass|NeedsTeXFormat|LoadClass|DeclareOption)\b",
        ),
        (".cls", "vba", r"(?m)^VERSION\s+1\.0\s+CLASS|^Attribute\s+VB_"),
        (".cls", "vb6", r"(?m)^VERSION\s+1\.0\s+CLASS|^Attribute\s+VB_"),
        (
            ".cls",
            "abl",
            r"(?mi)^\s*(class\s+[\w.]+[^:]*:\s*$|using\s+[\w.*]+\s*\.)",
        ),
        (".bas", "vba", r"(?m)^Attribute\s+VB_"),
        (".bas", "vb6", r"(?m)^Attribute\s+VB_"),
        (
            ".bas",
            "freebasic",
            r"(?mi)^\s*#(include|define|lang)\b|\bDim\s+\w+\s+As\b",
        ),
        (
            ".bas",
            "basic",
            r"(?m)^\d+\s+(REM|PRINT|GOTO|LET|IF|FOR|INPUT|DIM|GOSUB|END)\b",
        ),
        (".j", "jasmin", r"(?m)^\s*\.(class|method|super|limit)\b"),
        (
            ".j",
            "jass",
            r"(?m)^\s*(function\s+\w+\s+takes|globals\b|endfunction\b)",
        ),
        (".re", "re2c", r"/\*!(re2c|max:re2c|rules:re2c|types:re2c)"),
        (".re", "reason", r"(?m)^\s*(let|type|module|open)\s+\w+"),
        (".d", "d", r"(?m)^\s*(module\s+[\w.]+;|import\s+(std|core)\.)"),
        (".d", "make", r"(?m)^[\w./-]+\.o\s*:"),
        (
            ".fs",
            "fsharp",
            r"(?m)^\s*(let|open|module|namespace|type)\s+[\w.]+",
        ),
        (
            ".fs",
            "glsl",
            r"(?m)^\s*(#version\s+\d+|uniform\s|varying\s|precision\s+\w+p\s)|gl_Frag",
        ),
        (".fs", "forth", r"(?m)^\s*:\s+\S+\s|^\\\s"),
        (".ml", "ocaml", r"(?m)^\s*(let|open|module)\s|;;"),
        (
            ".ml",
            "sml",
            r"(?m)^\s*(fun|val|structure|signature|datatype|functor)\s",
        ),
        (
            ".pp",
            "puppet",
            r"(?m)^\s*(class|define|node)\s+[\w:']+.*\{|=>",
        ),
        (
            ".pp",
            "pascal",
            r"(?mi)^\s*(program|unit|uses|procedure|function)\s+\w+",
        ),
        (
            ".cs",
            "csharp",
            r"(?m)^\s*(using\s+[\w.]+\s*;|namespace\s+[\w.]+)",
        ),
        (".cs", "smalltalk", r"(?m)subclass:\s*#\w+|!\s*$"),
        (".ts", "xml", r"<\?xml|<TS\s|<!DOCTYPE\s+TS>"),
        (
            ".ts",
            "typescript",
            r"(?m)^\s*(import|export|const|let|function|interface|class|type|declare)\b",
        ),
        (".tsx", "xml", r"<\?xml|<TS\s|<!DOCTYPE\s+TS>"),
        (
            ".tsx",
            "tsx",
            r"(?m)^\s*(import|export|const|let|function|interface|class|type)\b",
        ),
        (
            ".al",
            "al",
            r"(?mi)^\s*(codeunit|table|page|report|tableextension|pageextension|enum|query|xmlport)\s+\d+",
        ),
        (
            ".al",
            "perl",
            r"(?m)^\s*(use\s+(strict|warnings)\b|package\s+[\w:]+;|my\s+[$@%]|sub\s+\w+)",
        ),
        (
            ".gd",
            "gdscript",
            r"(?m)^\s*(extends|func|signal|onready|@export|class_name)\b",
        ),
        (
            ".gd",
            "gap",
            r"(?m)^\s*(DeclareOperation|DeclareAttribute|InstallMethod|BindGlobal|DeclareGlobalFunction)\b",
        ),
        (".pro", "prolog", r"(?m)^\s*:-|^[a-z]\w*(\([^)]*\))?\s*:-"),
        (".pro", "idl", r"(?mi)^\s*(pro|function)\s+\w+\s*(,|$)"),
        (".pro", "ini", r"(?m)^\s*[A-Z_]+\s*[+\-*]?=\s"),
        (
            ".as",
            "actionscript",
            r"(?m)^\s*package\b|\bimport\s+flash\.",
        ),
        (
            ".f",
            "fortran",
            r"(?mi)^\s*(program|subroutine|module|implicit\s+none)\b|^[c*]\s",
        ),
        (".f", "forth", r"(?m)^\s*:\s+\S+\s|^\\\s"),
        (".es", "erlang", r"(?m)^-(module|export)\("),
        (
            ".es",
            "javascript",
            r"(?m)^\s*(import|export|const|let|var|function)\b",
        ),
        (
            ".frag",
            "glsl",
            r"(?m)^\s*(#version\s+\d+|uniform\s|varying\s|precision\s+\w+p\s)|gl_Frag",
        ),
        (
            ".frag",
            "javascript",
            r"(?m)^\s*(import|export|const|let|var|function)\b",
        ),
        (
            ".t",
            "perl",
            r"(?m)^\s*(use\s+(strict|warnings|Test)\b|my\s+[$@%])",
        ),
        (".t", "terra", r"(?m)^\s*terra\s+\w+|\bterralib\b"),
        (".ncl", "xml", r"(?m)^\s*<[?!\w]"),
        (".ncl", "nickel", r"(?m)^\s*let\s+\w+"),
        (".sw", "xml", r"(?m)^\s*<[?!\w]"),
        (
            ".sw",
            "sway",
            r"(?m)^\s*(contract|script|predicate|library);|\bfn\s+\w+",
        ),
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

fn files_under(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files_under(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// Outcome of one labelled sample, from best to worst.
const OUTCOMES: [&str; 5] = [
    "correct",
    "ambiguous_with_label",
    "ambiguous_without_label",
    "wrong",
    "unknown",
];

fn outcome(label: &str, d: &Detection) -> &'static str {
    let has = d.candidates.iter().any(|c| c == label);
    match (d.status, has) {
        ("detected", true) => "correct",
        ("detected", false) => "wrong",
        ("ambiguous", true) => "ambiguous_with_label",
        ("ambiguous", false) => "ambiguous_without_label",
        _ => "unknown",
    }
}

/// Runs the detector over a labelled corpus laid out as `<corpus>/<Language name>/**/<file>`
/// (the layout of GitHub Linguist's `samples/`). Directory names are matched to registry ids by
/// name, id or alias; unmatched directories are counted and skipped. Informational: returns
/// false only when the registry or corpus cannot be read.
pub fn evaluate(root: &Path, corpus: &Path, report: Option<&Path>, source: Option<&str>) -> bool {
    let registry = match read_json(&root.join(LANGUAGES)) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("ERROR: {e}");
            return false;
        }
    };
    let index = Index::new(&registry);
    // A name shared with a sub-grammar (PHP / php-only) labels the base language.
    let mut by_name: BTreeMap<String, String> = BTreeMap::new();
    for l in registry["languages"].as_array().into_iter().flatten() {
        let name = l["name"].as_str().unwrap_or_default().to_lowercase();
        let id = l["id"].as_str().unwrap_or_default().to_string();
        if l["subgrammar_of"].is_null() || !by_name.contains_key(&name) {
            by_name.insert(name, id);
        }
    }
    let Ok(dirs) = std::fs::read_dir(corpus) else {
        eprintln!("ERROR: cannot read corpus {}", corpus.display());
        return false;
    };
    let mut dirs: Vec<_> = dirs
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    let mut totals: BTreeMap<&str, usize> = OUTCOMES.iter().map(|o| (*o, 0)).collect();
    let mut per_language = Vec::new();
    let mut errors = Vec::new();
    let mut unmapped = Vec::new();
    for dir in &dirs {
        let label_name = dir.file_name().unwrap().to_string_lossy().to_string();
        let key = label_name.to_lowercase();
        let Some(label) = by_name
            .get(&key)
            .or_else(|| index.by_alias.get(&key))
            .cloned()
        else {
            unmapped.push(label_name);
            continue;
        };
        let mut files = Vec::new();
        files_under(dir, &mut files);
        let mut counts: BTreeMap<&str, usize> = OUTCOMES.iter().map(|o| (*o, 0)).collect();
        for file in &files {
            let name = file.file_name().unwrap().to_string_lossy().to_string();
            let d = detect_with(&index, &name, sample(file).as_deref());
            let o = outcome(&label, &d);
            *counts.get_mut(o).unwrap() += 1;
            *totals.get_mut(o).unwrap() += 1;
            if o == "wrong" || o == "ambiguous_without_label" {
                errors.push(json!({
                    "file": file.strip_prefix(corpus).unwrap_or(file).to_string_lossy().replace('\\', "/"),
                    "label": label,
                    "outcome": o,
                    "candidates": d.candidates,
                }));
            }
        }
        per_language.push(
            json!({"label": label_name, "id": label, "files": files.len(), "outcomes": counts}),
        );
    }
    let n: usize = totals.values().sum();
    let decided = totals["correct"] + totals["wrong"];
    let pct = |x: usize, of: usize| {
        if of == 0 {
            0.0
        } else {
            (x as f64 * 1000.0 / of as f64).round() / 10.0
        }
    };
    let summary = json!({
        "samples": n,
        "languages": per_language.len(),
        "unmapped_corpus_languages": unmapped.len(),
        "outcomes": totals,
        "precision_when_detected_pct": pct(totals["correct"], decided),
        "detected_correct_pct": pct(totals["correct"], n),
        "label_among_candidates_pct": pct(totals["correct"] + totals["ambiguous_with_label"], n),
        "wrong_pct": pct(totals["wrong"] + totals["ambiguous_without_label"], n),
    });
    println!(
        "Labelled samples: {n} across {} registry languages ({} corpus languages not in the registry)",
        per_language.len(),
        unmapped.len()
    );
    for o in OUTCOMES {
        println!("  {o}: {}", totals[o]);
    }
    println!(
        "Precision when a single language is reported: {}%; label among candidates: {}%",
        summary["precision_when_detected_pct"], summary["label_among_candidates_pct"]
    );
    if let Some(path) = report {
        let doc = json!({
            "corpus": source.unwrap_or_default(),
            "summary": summary,
            "per_language": per_language,
            "errors": errors,
            "unmapped_corpus_languages": unmapped,
        });
        if let Err(e) = std::fs::write(path, serde_json::to_string_pretty(&doc).unwrap() + "\n") {
            eprintln!("ERROR: cannot write {}: {e}", path.display());
            return false;
        }
        println!("Wrote {}", path.display());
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
