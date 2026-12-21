// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use crate::install::{self, Installed};
use anyhow::{anyhow, bail, ensure, Context, Result};
use reqwest::{Client, Response, StatusCode, Url};
use semver::Version;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

const API: &str = "https://api.github.com/repos/Lumin0usX/nuvel-studio/releases";
const MAX_PACKAGE: u64 = 1024 * 1024 * 1024;
const MANIFEST: &str = "studio-rust-update.json";

#[derive(Clone)]
pub struct Updates {
    state: Arc<Mutex<State>>,
    installed: Option<Installed>,
    stop: CancellationToken,
}

struct State {
    status: &'static str,
    error: &'static str,
    percent: u64,
    token: Option<String>,
    authenticated: bool,
    session_only: bool,
    candidate: Option<Candidate>,
    prepared: Option<Prepared>,
    cancel: CancellationToken,
}

#[derive(Clone)]
struct Candidate {
    version: Version,
    notes: String,
    asset: Asset,
    digest: String,
}

struct Prepared {
    root: PathBuf,
    staging: tempfile::TempDir,
}

#[derive(Clone, Deserialize)]
struct Asset {
    id: u64,
    name: String,
    size: u64,
    state: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    body: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Manifest {
    schema: u8,
    version: Version,
    platforms: HashMap<String, Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    size: u64,
    sha256: String,
}

impl Updates {
    pub fn new(installed: Option<Installed>, stop: CancellationToken) -> Self {
        Self {
            installed,
            stop,
            state: Arc::new(Mutex::new(State {
                status: "idle",
                error: "",
                percent: 0,
                token: None,
                authenticated: false,
                session_only: false,
                candidate: None,
                prepared: None,
                cancel: CancellationToken::new(),
            })),
        }
    }

    pub async fn snapshot(&self) -> Value {
        let state = self.state.lock().await;
        json!({
            "phase":state.status,"error":state.error,"current":env!("CARGO_PKG_VERSION"),
            "latest":state.candidate.as_ref().map(|item| item.version.to_string()),
            "notes":state.candidate.as_ref().map(|item| &item.notes),
            "percent":state.percent,"packaged":self.installed.is_some(),"update_supported":true,
            "authenticated":state.authenticated,"session_only":state.session_only
        })
    }

    pub async fn busy(&self) -> bool {
        working(self.state.lock().await.status)
    }

    pub async fn connect(&self, token: &str, forget: bool) -> Value {
        let mut state = self.state.lock().await;
        if working(state.status) {
            return json!({"error":"update_busy"});
        }
        let token = token.trim();
        if !forget
            && (token.is_empty()
                || token.len() > 4096
                || !token
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'))
        {
            return json!({"error":"credential_error"});
        }
        if forget {
            if !matches!(
                tokio::task::spawn_blocking(crate::credentials::forget).await,
                Ok(Ok(()))
            ) {
                return json!({"error":"credential_error"});
            }
            state.token = None;
            state.session_only = false;
        } else {
            let for_store = token.to_owned();
            let saved = matches!(
                tokio::task::spawn_blocking(move || crate::credentials::store(&for_store)).await,
                Ok(Ok(true))
            );
            state.token = Some(token.to_owned());
            state.session_only = !saved;
        }
        state.candidate = None;
        state.authenticated = false;
        state.status = "idle";
        state.error = "";
        json!({"ok":true,"session_only":state.session_only})
    }

    pub async fn check(&self) -> Value {
        let mut state = self.state.lock().await;
        if working(state.status) {
            return json!({"error":"update_busy"});
        }
        state.status = "checking";
        state.error = "";
        state.candidate = None;
        state.authenticated = false;
        let mut token = state.token.clone();
        let updates = self.clone();
        let cancel = self.stop.child_token();
        state.cancel = cancel.clone();
        tokio::spawn(async move {
            let mut authenticated = false;
            let operation = async {
                let mut result = latest(None).await;
                if result
                    .as_ref()
                    .err()
                    .is_some_and(|error| error.to_string() == "access_required")
                {
                    if token.is_none() {
                        token = tokio::task::spawn_blocking(crate::credentials::load)
                            .await
                            .map_err(|_| anyhow!("credential_error"))?
                            .map_err(|_| anyhow!("credential_error"))?;
                    }
                    if let Some(token) = &token {
                        result = latest(Some(token)).await;
                        authenticated = result.is_ok();
                    }
                }
                result
            };
            let result = tokio::select! { _ = cancel.cancelled() => Err(anyhow!("cancelled")), result = operation => result };
            let mut state = updates.state.lock().await;
            state.authenticated = authenticated;
            if authenticated {
                state.token = token;
            }
            match result {
                Ok(Some(candidate)) => {
                    state.candidate = Some(candidate);
                    state.status = "available";
                }
                Ok(None) => state.status = "up_to_date",
                Err(error) => {
                    state.status = "error";
                    state.error = code(&error);
                }
            }
        });
        json!({"ok":true})
    }

    pub async fn download(&self) -> Value {
        let mut state = self.state.lock().await;
        if working(state.status) {
            return json!({"error":"update_busy"});
        }
        let Some(installed) = self.installed.clone() else {
            return json!({"error":"source_build"});
        };
        let Some(candidate) = state.candidate.clone() else {
            return json!({"error":"check_first"});
        };
        let token = if state.authenticated {
            state.token.clone()
        } else {
            None
        };
        state.status = "downloading";
        state.error = "";
        state.percent = 0;
        let cancel = self.stop.child_token();
        state.cancel = cancel.clone();
        let updates = self.clone();
        tokio::spawn(async move {
            let result = updates
                .prepare(installed, candidate, token.as_deref(), cancel.clone())
                .await;
            let mut state = updates.state.lock().await;
            if cancel.is_cancelled() {
                state.status = "available";
                state.error = "";
                return;
            }
            match result {
                Ok(prepared) => {
                    state.prepared = Some(prepared);
                    state.percent = 100;
                    state.status = "ready";
                }
                Err(error) if code(&error) == "cancelled" => {
                    state.status = "available";
                    state.error = "";
                }
                Err(error) => {
                    state.status = "error";
                    state.error = code(&error);
                }
            }
        });
        json!({"ok":true})
    }

    async fn prepare(
        &self,
        installed: Installed,
        candidate: Candidate,
        token: Option<&str>,
        cancel: CancellationToken,
    ) -> Result<Prepared> {
        let parent = installed.root.parent().context("install_readonly")?;
        let staging = tempfile::Builder::new()
            .prefix(".nuvel-update-")
            .tempdir_in(parent)
            .map_err(|_| anyhow!("install_readonly"))?;
        let file = staging.path().join("package.zip");
        let transfer = async {
            let client = client()?;
            let mut response = get(
                &client,
                &format!("{API}/assets/{}", candidate.asset.id),
                token,
                true,
            )
            .await?;
            let mut output = tokio::fs::File::create_new(&file).await?;
            let mut digest = Sha256::new();
            let mut received = 0u64;
            while let Some(chunk) = response
                .chunk()
                .await
                .map_err(|_| anyhow!("network_error"))?
            {
                received += chunk.len() as u64;
                ensure!(received <= candidate.asset.size, "invalid_package");
                output.write_all(&chunk).await?;
                digest.update(&chunk);
                self.state.lock().await.percent =
                    received.saturating_mul(100) / candidate.asset.size;
            }
            output.flush().await?;
            ensure!(
                received == candidate.asset.size
                    && format!("{:x}", digest.finalize()) == candidate.digest,
                "invalid_package"
            );
            Ok(())
        };
        tokio::select! { biased; _ = cancel.cancelled() => bail!("cancelled"), result = transfer => result? }
        self.state.lock().await.status = "verifying";
        let stage = staging.path().to_owned();
        let version = candidate.version.to_string();
        let root = tokio::task::spawn_blocking(move || {
            let root = install::extract(&file, &stage, &cancel)?;
            install::validate_candidate(&root, &version).map_err(|_| anyhow!("invalid_package"))?;
            ensure!(!cancel.is_cancelled(), "cancelled");
            std::fs::remove_file(file)?;
            Ok::<_, anyhow::Error>(root)
        })
        .await??;
        Ok(Prepared { root, staging })
    }

    pub async fn cancel(&self) -> Value {
        let state = self.state.lock().await;
        if matches!(state.status, "downloading" | "verifying") {
            state.cancel.cancel();
        }
        json!({"ok":true})
    }

    pub async fn install(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        ensure!(state.status == "ready", "check_first");
        let installed = self.installed.as_ref().context("source_build")?;
        let version = state
            .candidate
            .as_ref()
            .context("check_first")?
            .version
            .to_string();
        let prepared = state.prepared.take().context("check_first")?;
        if let Err(error) = installed.start_update(prepared.root, version, prepared.staging) {
            state.status = "error";
            state.error = "install_locked";
            return Err(error);
        }
        state.status = "installing";
        Ok(())
    }
}

fn working(status: &str) -> bool {
    matches!(
        status,
        "checking" | "downloading" | "verifying" | "installing" | "ready"
    )
}

fn code(error: &anyhow::Error) -> &'static str {
    match error.to_string().as_str() {
        "no_release" => "no_release",
        "access_required" => "access_required",
        "credential_error" => "credential_error",
        "network_error" => "network_error",
        "invalid_release" => "invalid_release",
        "invalid_package" => "invalid_package",
        "install_readonly" => "install_readonly",
        "cancelled" => "cancelled",
        _ => "update_failed",
    }
}

fn client() -> Result<Client> {
    Ok(Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .user_agent(format!("NUVEL-Studio/{}", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}

fn trusted_redirect(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some_and(|host| {
            host == "github.com"
                || host == "api.github.com"
                || host.ends_with(".githubusercontent.com")
        })
}

async fn get(client: &Client, url: &str, token: Option<&str>, binary: bool) -> Result<Response> {
    ensure!(url.starts_with(API), "invalid_release");
    let mut url = Url::parse(url)?;
    for _ in 0..=4 {
        let mut request = client
            .get(url.clone())
            .header(
                reqwest::header::ACCEPT,
                if binary {
                    "application/octet-stream"
                } else {
                    "application/vnd.github+json"
                },
            )
            .header("X-GitHub-Api-Version", "2022-11-28");
        // Explicit hops keep credentials off redirected content hosts.
        if url.host_str() == Some("api.github.com") && url.as_str().starts_with(API) {
            if let Some(token) = token {
                request = request.bearer_auth(token);
            }
        }
        let response = request.send().await.map_err(|_| anyhow!("network_error"))?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        if status.is_redirection() {
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .context("invalid_release")?;
            url = url.join(location).map_err(|_| anyhow!("invalid_release"))?;
            ensure!(trusted_redirect(&url), "invalid_release");
            continue;
        }
        if matches!(
            status,
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND
        ) {
            bail!("access_required");
        }
        bail!("network_error");
    }
    bail!("invalid_release")
}

async fn parse<T: serde::de::DeserializeOwned>(mut response: Response) -> Result<T> {
    let mut data = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| anyhow!("network_error"))?
    {
        ensure!(data.len() + chunk.len() <= 1024 * 1024, "invalid_release");
        data.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&data).map_err(|_| anyhow!("invalid_release"))
}

async fn latest(token: Option<&str>) -> Result<Option<Candidate>> {
    let client = client()?;
    let response = get(&client, &format!("{API}?per_page=20"), token, false).await?;
    let releases: Vec<Release> = parse(response).await?;
    let platform = install::platform();
    let name = format!("NUVEL-Studio-Rust-{platform}.zip");
    let (version, release, asset) = select(releases, &name).context("no_release")?;
    if version <= Version::parse(env!("CARGO_PKG_VERSION"))? {
        return Ok(None);
    }
    let manifest = release
        .assets
        .iter()
        .find(|asset| asset.name == MANIFEST && asset.state == "uploaded")
        .filter(|asset| asset.id > 0)
        .context("invalid_release")?;
    let response = get(
        &client,
        &format!("{API}/assets/{}", manifest.id),
        token,
        true,
    )
    .await?;
    let manifest: Manifest = parse(response).await?;
    validate(&manifest, &version, &asset, &platform)?;
    let digest = manifest.platforms[&platform].sha256.clone();
    Ok(Some(Candidate {
        version,
        notes: release
            .body
            .unwrap_or_default()
            .chars()
            .take(16_000)
            .collect(),
        asset,
        digest,
    }))
}

fn select(releases: Vec<Release>, package: &str) -> Option<(Version, Release, Asset)> {
    releases
        .into_iter()
        .filter_map(|release| {
            if release.draft || release.prerelease {
                return None;
            }
            let tag = release.tag_name.trim_start_matches('v');
            let version = Version::parse(tag)
                .ok()
                .filter(|version| version.pre.is_empty())?;
            let asset = release
                .assets
                .iter()
                .find(|asset| asset.name == package && asset.state == "uploaded")?
                .clone();
            Some((version, release, asset))
        })
        .max_by(|left, right| left.0.cmp(&right.0))
}

fn validate(manifest: &Manifest, version: &Version, asset: &Asset, platform: &str) -> Result<()> {
    let package = manifest
        .platforms
        .get(platform)
        .context("invalid_release")?;
    ensure!(
        manifest.schema == 1
            && &manifest.version == version
            && asset.id > 0
            && asset.size > 0
            && asset.size <= MAX_PACKAGE
            && package.name == asset.name
            && package.size == asset.size
            && package.sha256.len() == 64
            && package
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()),
        "invalid_release"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_channel_ignores_legacy_and_unpublished_assets() {
        let releases = serde_json::from_value(json!([
            {"tag_name":"v7.0.0","draft":false,"prerelease":false,"assets":[{"id":10,"name":"NUVEL-Studio-Windows-x64.zip","size":200,"state":"uploaded"}]},
            {"tag_name":"v5.0.0","draft":true,"prerelease":false,"assets":[{"id":11,"name":"NUVEL-Studio-Rust-windows-x64.zip","size":200,"state":"uploaded"}]},
            {"tag_name":"v3.0.0","draft":false,"prerelease":false,"assets":[{"id":12,"name":"NUVEL-Studio-Rust-windows-x64.zip","size":200,"state":"uploaded"}]}
        ])).unwrap();
        let (version, _, asset) = select(releases, "NUVEL-Studio-Rust-windows-x64.zip").unwrap();
        assert_eq!(version.to_string(), "3.0.0");
        let mut manifest: Manifest =
            serde_json::from_value(json!({"schema":1,"version":"3.0.0","platforms":{
            "windows-x64":{"name":asset.name,"size":asset.size,"sha256":"a".repeat(64)}}}))
            .unwrap();
        assert!(validate(&manifest, &version, &asset, "windows-x64").is_ok());
        manifest.platforms.get_mut("windows-x64").unwrap().size += 1;
        assert!(validate(&manifest, &version, &asset, "windows-x64").is_err());
        assert!(!trusted_redirect(
            &Url::parse("https://github.com.attacker.invalid").unwrap()
        ));
    }
}
