//! Source registry metadata checks with optional remote reachability checks.
use crate::util::{blocks_after, disp, read, read_json};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

const USER_AGENT: &str = "E2SourceChecker/1.0";

/// One registry record; only the fields validators need.
pub struct Source {
    pub id: String,
    pub url: Option<String>,
    pub kind: Option<String>,
    pub evidence: Option<String>,
}

fn field(block: &str, name: &str) -> Option<String> {
    let prefix = format!("    {name}: ");
    block
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .map(|v| v.trim().to_string())
}

/// Parses `evidence/source-registry.yaml` (the repository's fixed, flat record layout).
pub fn registry(root: &Path) -> Vec<Source> {
    let text = read(&root.join("evidence/source-registry.yaml")).unwrap_or_default();
    blocks_after(&text, "  - id: ")
        .into_iter()
        .map(|block| Source {
            id: block.lines().next().unwrap_or("").trim().to_string(),
            url: field(block, "url").filter(|u| u.starts_with("http")),
            kind: field(block, "type"),
            evidence: field(block, "evidence"),
        })
        .collect()
}

pub fn registry_ids(root: &Path) -> BTreeSet<String> {
    registry(root).into_iter().map(|s| s.id).collect()
}

fn read_sources(root: &Path) -> Vec<(String, Option<String>)> {
    registry(root).into_iter().map(|s| (s.id, s.url)).collect()
}

/// Evidence class for every registry ID, from `evidence/source-types.json` (overrides win).
pub fn evidence_classes(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let map = read_json(&root.join("evidence/source-types.json"))?;
    let mut out = BTreeMap::new();
    for s in registry(root) {
        let class = map["overrides"]
            .get(&s.id)
            .or_else(|| s.kind.as_ref().and_then(|k| map["types"].get(k)))
            .and_then(Value::as_str);
        if let Some(class) = class {
            out.insert(s.id, class.to_string());
        }
    }
    Ok(out)
}

/// Every record needs an E1-E5 label and a type that maps to a declared evidence class.
fn classification_errors(root: &Path) -> Vec<String> {
    let map = match read_json(&root.join("evidence/source-types.json")) {
        Ok(m) => m,
        Err(e) => return vec![e],
    };
    let classes: BTreeSet<&String> = map["classes"]
        .as_object()
        .map(|o| o.keys().collect())
        .unwrap_or_default();
    let mut errors = Vec::new();
    for (key, value) in map["types"]
        .as_object()
        .into_iter()
        .flatten()
        .chain(map["overrides"].as_object().into_iter().flatten())
    {
        if !value
            .as_str()
            .is_some_and(|c| classes.contains(&c.to_string()))
        {
            errors.push(format!(
                "source-types.json: {key} maps to undeclared class {}",
                disp(Some(value))
            ));
        }
    }
    let ids = registry_ids(root);
    for id in map["overrides"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|o| o.0)
    {
        if !ids.contains(id) {
            errors.push(format!(
                "source-types.json: override for unknown source {id}"
            ));
        }
    }
    for s in registry(root) {
        if !matches!(
            s.evidence.as_deref(),
            Some("E1" | "E2" | "E3" | "E4" | "E5")
        ) {
            errors.push(format!("{}: evidence label must be E1-E5", s.id));
        }
        match &s.kind {
            None => errors.push(format!("{}: missing type", s.id)),
            Some(k) if map["types"].get(k).is_none() => errors.push(format!(
                "{}: type '{k}' has no evidence class in source-types.json",
                s.id
            )),
            _ => {}
        }
    }
    errors
}

fn check_url(agent: &ureq::Agent, url: &str) -> (&'static str, String) {
    match agent.head(url).header("User-Agent", USER_AGENT).call() {
        Ok(response) => return ("OK", format!("HTTP {}", response.status().as_u16())),
        Err(ureq::Error::StatusCode(code)) if ![403, 405, 501].contains(&code) => {
            return ("HTTP_ERROR", format!("HTTP {code}"));
        }
        Err(ureq::Error::StatusCode(_)) => {}
        Err(e) => return ("UNREACHABLE", e.to_string()),
    }
    // Some documentation hosts do not implement HEAD. Retry with a one-byte GET.
    match agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header("Range", "bytes=0-0")
        .call()
    {
        Ok(response) => ("OK", format!("GET HTTP {}", response.status().as_u16())),
        Err(e) => ("UNVERIFIED", e.to_string()),
    }
}

/// Longest accepted per-request network timeout, in seconds.
pub const MAX_TIMEOUT_SECS: f64 = 120.0;
/// Accepted range of concurrent network checks.
pub const WORKERS: std::ops::RangeInclusive<usize> = 1..=8;

fn valid_timeout(secs: f64) -> bool {
    secs.is_finite() && secs > 0.0 && secs <= MAX_TIMEOUT_SECS
}

/// Command-line parser for a per-request timeout: a finite number of seconds in (0, 120].
/// NaN and infinity are rejected before they can reach `Duration::from_secs_f64`, which panics.
pub fn parse_timeout(text: &str) -> Result<f64, String> {
    let secs: f64 = text
        .trim()
        .parse()
        .map_err(|_| format!("{text:?} is not a number of seconds"))?;
    if valid_timeout(secs) {
        Ok(secs)
    } else {
        Err(format!(
            "timeout must be a finite number of seconds greater than 0 and at most {MAX_TIMEOUT_SECS}"
        ))
    }
}

/// Command-line parser for the number of concurrent checks (1-8).
pub fn parse_workers(text: &str) -> Result<usize, String> {
    text.trim()
        .parse::<usize>()
        .ok()
        .filter(|w| WORKERS.contains(w))
        .ok_or_else(|| {
            format!(
                "workers must be a whole number from {} to {}",
                WORKERS.start(),
                WORKERS.end()
            )
        })
}

/// Rejects network settings that did not come through the parsers above (library callers).
pub fn network_settings_error(timeout: f64, workers: usize) -> Option<String> {
    if !valid_timeout(timeout) {
        Some(format!(
            "timeout must be finite, greater than 0 and at most {MAX_TIMEOUT_SECS} seconds"
        ))
    } else if !WORKERS.contains(&workers) {
        Some(format!(
            "workers must be from {} to {}",
            WORKERS.start(),
            WORKERS.end()
        ))
    } else {
        None
    }
}

/// Validates registry metadata; with `network`, also checks reachability using `workers` threads.
pub fn run(root: &Path, network: bool, timeout: f64, workers: usize) -> bool {
    if network && let Some(error) = network_settings_error(timeout, workers) {
        println!("ERROR: {error}");
        return false;
    }
    let sources = read_sources(root);
    let mut errors = Vec::new();
    if sources
        .iter()
        .map(|(id, _)| id)
        .collect::<HashSet<_>>()
        .len()
        != sources.len()
    {
        errors.push("duplicate source IDs".to_string());
    }
    for (id, url) in &sources {
        if !url.as_deref().is_some_and(|u| u.starts_with("https://")) {
            errors.push(format!(
                "{id}: missing or non-HTTPS URL ({})",
                url.as_deref().unwrap_or("None")
            ));
        }
    }
    errors.extend(classification_errors(root));
    println!("Source records: {}", sources.len());
    println!(
        "Metadata: {}",
        if errors.is_empty() { "PASS" } else { "FAIL" }
    );
    for e in &errors {
        println!("ERROR: {e}");
    }
    if !network {
        println!("Network checks skipped. Use --network for optional reachability checks.");
        return errors.is_empty();
    }
    // Trust the operating system's certificate store, as browsers and the previous tooling did.
    let tls = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs_f64(timeout)))
        .tls_config(tls)
        .build()
        .into();
    let next = AtomicUsize::new(0);
    let (sender, receiver) = mpsc::channel();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let (sender, agent, next, sources) = (sender.clone(), &agent, &next, &sources);
            scope.spawn(move || {
                while let Some((id, url)) = sources.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let result = match url {
                        Some(url) => check_url(agent, url),
                        None => ("INVALID", "missing URL".to_string()),
                    };
                    let _ = sender.send((id.clone(), result));
                }
            });
        }
        drop(sender);
        for (id, (status, detail)) in receiver {
            *counts.entry(status).or_default() += 1;
            println!("{status:<12} {id}: {detail}");
        }
    });
    let summary: Vec<String> = counts.iter().map(|(k, v)| format!("{k}={v}")).collect();
    println!("Network summary: {}", summary.join(", "));
    if counts.contains_key("HTTP_ERROR") || counts.contains_key("UNREACHABLE") {
        println!(
            "NOTE: network failures can be caused by rate limits, access controls or transient errors; triage manually."
        );
    }
    errors.is_empty()
}
