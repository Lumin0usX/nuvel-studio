// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{bail, ensure, Context, Result};
use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

const LIMIT: u64 = 32 * 1024 * 1024;
static RULES: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    [
    ("github_token", r"\b(?:gh[pousr]_[A-Za-z0-9]{30,255}|github_pat_[A-Za-z0-9_]{50,255})\b"),
    ("aws_access_key_id", r"\b(?:AKIA|ASIA)[A-Z0-9]{16}\b"),
    ("google_api_key", r"\bAIza[A-Za-z0-9_-]{35}\b"),
    ("slack_token", r"\bxox[baprs]-[A-Za-z0-9-]{20,255}\b"),
    ("private_key", r"-----BEGIN (?:RSA |EC |DSA |OPENSSH |ENCRYPTED )?PRIVATE KEY-----"),
    ("jwt", r"\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b"),
    ("credential_url", r#"https?://[^\s/<>"':]{1,128}:[^\s/<>"'@]{4,255}@"#),
    ("service_secret", r"\b(?:sk-(?:proj-|ant-)?[A-Za-z0-9_-]{28,255}|SG\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,})\b"),
    ("cookie_record", r"(?m)^(?:#HttpOnly_)?\.?[A-Za-z0-9.-]+\t(?:TRUE|FALSE)\t[^\t\n]+\t(?:TRUE|FALSE)\t\d+\t[^\t\n]+\t[^\n]+$"),
    ("authorization_value", r#"(?i)authorization["']?\s*[:=]\s*["']?(?:Basic|Bearer)\s+[A-Za-z0-9+/=_-]{16,512}"#),
    ("email_identifier", r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b"),
    ("local_home_path", r#"(?:/Users/|C:\\Users\\)[^/\\\s"'<>]+"#),
].into_iter().map(|(name, rule)| (name, Regex::new(rule).unwrap())).collect()
});
static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r#"(?im)^.{0,80}?(?:api[_-]?key|client[_-]?secret|password|access[_-]?token|refresh[_-]?token|secret[_-]?key)["']?\s*[=:]\s*["']([^"'\r\n]{12,512})["']"#
).unwrap()
});
static ENV_ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r#"(?im)^\s*(?:export\s+)?[A-Z0-9_]*(?:API_KEY|SECRET|PASSWORD|ACCESS_TOKEN|REFRESH_TOKEN|SECRET_KEY)\s*=\s*([^\s"'#]{12,512})"#
).unwrap()
});

fn fingerprint(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))[..16].to_owned()
}

fn entropy(value: &str) -> f64 {
    let mut counts = HashMap::new();
    for byte in value.bytes() {
        *counts.entry(byte).or_insert(0) += 1;
    }
    -counts
        .values()
        .map(|count| {
            let fraction = *count as f64 / value.len() as f64;
            fraction * fraction.log2()
        })
        .sum::<f64>()
}

fn scan(findings: &mut Vec<Value>, data: &[u8], location: &str, object: &str) {
    let text = String::from_utf8_lossy(data);
    let binary = data.contains(&0);
    let mut report = |kind: &str, position: usize, value: &str| {
        let line = text.as_bytes()[..position]
            .iter()
            .filter(|byte| **byte == b'\n')
            .count()
            + 1;
        findings.push(json!({"kind":kind,"location":location,"object":object,"line":line,"fingerprint":fingerprint(value)}));
    };
    for (kind, regex) in RULES.iter() {
        if binary && matches!(*kind, "email_identifier" | "local_home_path") {
            continue;
        }
        for found in regex.find_iter(&text) {
            report(kind, found.start(), found.as_str());
        }
    }
    if !binary {
        for capture in ASSIGNMENT
            .captures_iter(&text)
            .chain(ENV_ASSIGNMENT.captures_iter(&text))
        {
            let value = capture.get(1).unwrap();
            let lower = value.as_str().to_ascii_lowercase();
            if entropy(value.as_str()) >= 3.5
                && !["example", "placeholder", "${", "{{"]
                    .iter()
                    .any(|placeholder| lower.contains(placeholder))
            {
                report("possible_secret_assignment", value.start(), value.as_str());
            }
        }
    }
}

fn git(project: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(project)
        .args(args)
        .output()?;
    ensure!(
        output.status.success(),
        "A local Git inspection command failed."
    );
    Ok(output.stdout)
}

pub fn run(project: &Path, destination: Option<&Path>, strict: bool) -> Result<()> {
    let project = project.canonicalize()?;
    let names = git(&project, &["rev-list", "--objects", "--all", "--reflog"])?;
    let names: HashMap<_, _> = std::str::from_utf8(&names)?
        .lines()
        .filter_map(|line| line.split_once(' '))
        .collect();
    let objects = git(
        &project,
        &[
            "cat-file",
            "--batch-all-objects",
            "--batch-check=%(objectname) %(objecttype) %(objectsize)",
        ],
    )?;
    let mut findings = Vec::new();
    let mut skipped = Vec::new();
    let mut counts = BTreeMap::new();
    for line in std::str::from_utf8(&objects)?.lines() {
        let items: Vec<_> = line.split_whitespace().collect();
        ensure!(items.len() == 3, "Invalid Git object listing.");
        let (id, kind, size) = (items[0], items[1], items[2].parse::<u64>()?);
        if !matches!(kind, "blob" | "commit" | "tag") {
            continue;
        }
        if size > LIMIT {
            skipped.push(json!({"object":id,"size":size}));
            continue;
        }
        *counts.entry(kind).or_insert(0u64) += 1;
        let fallback = format!("<{kind} object>");
        scan(
            &mut findings,
            &git(&project, &["cat-file", kind, id])?,
            names.get(id).copied().unwrap_or(&fallback),
            id,
        );
    }
    let mut working_files = 0;
    let entries = walkdir::WalkDir::new(&project)
        .follow_links(false)
        .min_depth(1)
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            !entry.file_type().is_dir()
                || (!matches!(
                    name.as_ref(),
                    ".git"
                        | "dist"
                        | "build"
                        | "target"
                        | "node_modules"
                        | "__pycache__"
                        | ".pytest_cache"
                        | ".preview-profile"
                        | "nuvel-windows"
                        | "app-windows"
                ) && !name.starts_with(".venv")
                    && !name.ends_with(".app"))
        });
    for entry in entries {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let location = entry.path().strip_prefix(&project)?.to_string_lossy();
        if entry.metadata()?.len() > LIMIT {
            skipped.push(json!({"location":location,"reason":"size_limit"}));
            continue;
        }
        working_files += 1;
        scan(&mut findings, &fs::read(entry.path())?, &location, "");
    }
    let config = git(&project, &["rev-parse", "--git-path", "config"])?;
    let config = project.join(std::str::from_utf8(&config)?.trim());
    if config.is_file() {
        scan(&mut findings, &fs::read(config)?, ".git/config", "");
    }
    let shallow = git(&project, &["rev-parse", "--is-shallow-repository"])? == b"true\n";
    let head = git(&project, &["rev-parse", "HEAD"])?;
    let refs = git(&project, &["for-each-ref", "--format=%(refname)"])?;
    let identities = git(&project, &["log", "--all", "--format=%ae%n%ce"])?;
    let identities = std::str::from_utf8(&identities)?
        .lines()
        .filter(|value| !value.is_empty())
        .map(|value| fingerprint(&value.to_ascii_lowercase()))
        .collect::<std::collections::BTreeSet<_>>();
    let sensitive = findings
        .iter()
        .filter(|entry| entry["kind"] != "email_identifier" && entry["kind"] != "local_home_path")
        .count();
    let report = json!({"schema":1,"head":std::str::from_utf8(&head)?.trim(),"shallow":shallow,
        "local_objects":counts,"working_files":working_files,"findings":findings,"skipped":skipped,
        "local_refs":std::str::from_utf8(&refs)?.lines().collect::<Vec<_>>(),"author_email_fingerprints":identities,
        "limits":["Heuristic local inspection; remote objects and release artifacts are outside its scope."]});
    if let Some(output) = destination {
        if let Some(dir) = output.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            fs::create_dir_all(dir)?;
        }
        fs::write(output, serde_json::to_vec_pretty(&report)?)
            .context("Could not write the redacted audit report.")?;
        println!("Redacted repository audit saved. Candidate secrets: {sensitive}.");
    } else {
        println!("{}", serde_json::to_string_pretty(&report)?);
    }
    if strict && (shallow || !skipped.is_empty() || sensitive > 0) {
        bail!("Repository inspection requires review.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redacts_synthetic_credentials() {
        let credential = format!("{}{}", "ghp_", "Z2".repeat(20));
        let mut found = Vec::new();
        scan(&mut found, credential.as_bytes(), "fixture", "");
        assert!(found.iter().any(|entry| entry["kind"] == "github_token"));
        assert!(!serde_json::to_string(&found).unwrap().contains(&credential));
    }
}
