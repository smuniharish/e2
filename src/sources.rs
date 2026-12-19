//! Source registry metadata checks with optional remote reachability checks.
use crate::util::{blocks_after, read};
use regex::Regex;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

const USER_AGENT: &str = "E2SourceChecker/1.0";

fn read_sources(root: &Path) -> Vec<(String, Option<String>)> {
    let text = read(&root.join("evidence/source-registry.yaml")).unwrap_or_default();
    let url = Regex::new(r"(?m)^    url: (https?://\S+)$").unwrap();
    blocks_after(&text, "  - id: ")
        .into_iter()
        .map(|block| {
            let id = block.lines().next().unwrap_or("").trim().to_string();
            (id, url.captures(block).map(|c| c[1].to_string()))
        })
        .collect()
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

/// Validates registry metadata; with `network`, also checks reachability using `workers` threads.
pub fn run(root: &Path, network: bool, timeout: f64, workers: usize) -> bool {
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
