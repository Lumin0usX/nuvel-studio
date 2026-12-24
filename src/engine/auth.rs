// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::process::{engine_process, run_engine};
use super::JobRequest;
use anyhow::{bail, Context, Result};
use reqwest::Url;
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

pub(super) fn apply_cookies(
    command: &mut Command,
    cookies: &str,
    path: &Path,
) -> Result<Option<tempfile::TempDir>> {
    match cookies {
        "none" => {}
        "file" => {
            // Engines can rewrite their jar. Its private copy must never enter
            // the media destination, including synced/shared download folders.
            let private = tempfile::Builder::new()
                .prefix("nuvel-cookies-")
                .tempdir()?;
            let copy = private.path().join("cookies.txt");
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut output = options.open(&copy)?;
            crate::io_limits::copy_bounded(
                &mut std::fs::File::open(path)?,
                &mut output,
                crate::cookies::MAX_COOKIE_BYTES,
                || false,
            )
            .context("Could not read cookies.txt within the 4 MB limit.")?;
            drop(output);
            command.arg("--cookies").arg(copy);
            return Ok(Some(private));
        }
        browser => {
            command.args(["--cookies-from-browser", browser]);
        }
    }
    Ok(None)
}
/// The engine matches one host exactly, or a domain and everything below it
/// when it starts with a dot. Sign-in cookies usually belong to the parent
/// domain; `ScopedCookies` then keeps only those valid for the source host.
pub(super) fn browser_cookie_domain(host: &str) -> String {
    let labels: Vec<_> = host.split('.').collect();
    let address = host.starts_with('[') || host.parse::<std::net::Ipv4Addr>().is_ok();
    if address || labels.len() < 2 {
        return host.into();
    }
    // Country registries such as co.uk or or.th are not sites themselves.
    let registry = labels.len() > 2
        && labels[labels.len() - 1].len() == 2
        && labels[labels.len() - 2].len() < 4;
    format!(
        ".{}",
        labels[labels.len() - if registry { 3 } else { 2 }..].join(".")
    )
}
pub(super) async fn direct_cookies(
    request: &JobRequest,
    url: &Url,
    cancel: &CancellationToken,
) -> Result<Option<crate::cookies::ScopedCookies>> {
    let host = url.host_str().unwrap_or_default();
    match request.cookies.as_str() {
        "none" => Ok(None),
        "file" => Ok(Some(crate::cookies::ScopedCookies::load(
            &request.cookie_path,
            host,
        )?)),
        browser => {
            // Browser-specific decryption stays with the existing engine. Its
            // noop extractor performs no media/site requests. Export only this
            // domain into OS-private staging, load in memory, then delete it.
            let private = tempfile::Builder::new()
                .prefix("nuvel-browser-cookies-")
                .tempdir()?;
            let path = private.path().join("cookies.txt");
            let mut command = engine_process("gallery-dl");
            command
                .args([
                    "--config-ignore",
                    "--no-input",
                    "--quiet",
                    "-o",
                    "cache.file=:memory:",
                    "-o",
                    "extractor.netrc=false",
                    "--cookies-from-browser",
                ])
                .arg(format!("{browser}/{}", browser_cookie_domain(host)))
                .arg("--cookies-export")
                .arg(&path)
                .args(["--", "noop"]);
            let timed_cancel = cancel.child_token();
            let alarm = timed_cancel.clone();
            let timer = tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(20)).await;
                alarm.cancel();
            });
            let result = run_engine(command, &timed_cancel, |_| {}).await;
            timer.abort();
            if timed_cancel.is_cancelled() && !cancel.is_cancelled() {
                bail!("Reading browser cookies timed out.");
            }
            result?;
            if !path.exists() {
                bail!("Could not read cookies from the selected browser. Make sure it is installed and signed in (Safari needs Full Disk Access for this app in System Settings)");
            }
            Ok(Some(crate::cookies::ScopedCookies::load(&path, host)?))
        }
    }
}
