// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::progress::transfer;
use super::{parse_url, Mode, Progress, IMAGE_EXTENSIONS, MAX_IMAGE_BYTES};
use crate::files;
use anyhow::{anyhow, bail, Context, Result};
use percent_encoding::percent_decode_str;
use reqwest::Url;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

pub fn media_client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("Mozilla/5.0 NUVEL-Studio")
        .build()?)
}
pub(super) fn direct_filename(mode: Mode, cookies: &str, url: &Url) -> Option<String> {
    if cookies != "none" && mode != Mode::Image {
        return None;
    }
    let name = percent_decode_str(url.path_segments()?.next_back()?).decode_utf8_lossy();
    let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
    let direct = match mode {
        Mode::Video => extension == "mp4",
        Mode::Image => IMAGE_EXTENSIONS.contains(&extension.as_str()),
        Mode::Audio => false,
    };
    direct.then(|| {
        let mut name = PathBuf::from(files::sanitized(&name));
        if name.extension().is_none() {
            name.set_extension(extension);
        }
        name.to_string_lossy().into_owned()
    })
}
fn platform(url: &Url) -> Option<&'static Value> {
    static PLATFORMS: std::sync::LazyLock<Vec<Value>> = std::sync::LazyLock::new(|| {
        let html = include_str!("../../ui/index.html");
        let seed = html
            .split_once("<script id=\"platform-seed\" type=\"application/json\">")
            .and_then(|(_, seed)| seed.split_once("</script>"))
            .map(|(seed, _)| seed)
            .unwrap_or("[]");
        serde_json::from_str(seed).unwrap_or_default()
    });
    let host = url.host_str().unwrap_or_default().trim_end_matches('.');
    PLATFORMS.iter().find(|platform| {
        platform["domains"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|domain| {
                host.strip_suffix(domain)
                    .is_some_and(|prefix| prefix.is_empty() || prefix.ends_with('.'))
            })
    })
}
pub(super) fn image_post_host(url: &Url) -> bool {
    platform(url).is_some_and(|platform| platform["image_status"] != "unsupported")
}
/// The source name used in generated file names.
pub(super) fn platform_label(url: &Url) -> &str {
    match platform(url).and_then(|platform| platform["name"].as_str()) {
        // "X / Twitter" must not become a path separator in a file name.
        Some(name) => name.split(" / ").next().unwrap_or(name),
        None => {
            let host = url.host_str().unwrap_or("media");
            host.strip_prefix("www.").unwrap_or(host)
        }
    }
}
pub(super) struct DirectSource<'a> {
    pub(super) url: &'a Url,
    pub(super) mode: Mode,
    pub(super) cookies: Option<&'a crate::cookies::ScopedCookies>,
}

/// The link answered, but not with the selected kind of file.
#[derive(Debug)]
pub(super) struct NotMedia(&'static str);
impl std::fmt::Display for NotMedia {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}
impl std::error::Error for NotMedia {}

async fn direct_response(
    client: &reqwest::Client,
    source: &DirectSource<'_>,
) -> Result<reqwest::Response> {
    let mut url = source.url.clone();
    for _ in 0..=10 {
        let mut request = client.get(url.clone());
        if source.mode == Mode::Image {
            request = request.header(reqwest::header::ACCEPT, "image/*,*/*;q=0.5");
        }
        if let Some(value) = source.cookies.and_then(|cookies| {
            cookies.header(
                url.host_str().unwrap_or_default(),
                url.path(),
                url.scheme() == "https",
            )
        }) {
            request = request.header(reqwest::header::COOKIE, value);
        }
        let response = request
            .send()
            .await
            .map_err(|_| anyhow!("Could not connect to the media source."))?;
        if !response.status().is_redirection() {
            return Ok(response);
        }
        let location = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .context("The media source returned an invalid redirect.")?;
        let next = url
            .join(location)
            .map_err(|_| anyhow!("The media source returned an invalid redirect."))?;
        parse_url(next.as_str())?;
        if url.scheme() == "https" && next.scheme() != "https" {
            bail!("The media source redirected to an insecure connection.");
        }
        url = next;
    }
    bail!("The media source returned an invalid redirect.")
}

pub(super) async fn download_direct(
    client: &reqwest::Client,
    source: DirectSource<'_>,
    stage: &Path,
    name: &str,
    cancel: &CancellationToken,
    progress: Progress<'_>,
) -> Result<PathBuf> {
    let mode = source.mode;
    let operation = async {
        let mut response = direct_response(client, &source).await?;
        if response.status() != reqwest::StatusCode::OK {
            return Err(NotMedia("The media source did not return a complete file.").into());
        }
        let total = response.content_length().unwrap_or_default();
        check_image_size(mode, total)?;
        let mut prefix = Vec::new();
        while prefix.len() < if mode == Mode::Image { 40 } else { 8 } {
            let Some(chunk) = response
                .chunk()
                .await
                .map_err(|_| anyhow!("The connection stopped before the file finished."))?
            else {
                break;
            };
            prefix.extend_from_slice(&chunk);
            check_image_size(mode, prefix.len() as u64)?;
        }
        let valid = match mode {
            Mode::Video => prefix.get(4..8) == Some(b"ftyp"),
            Mode::Image => image_extension(&prefix).is_some(),
            Mode::Audio => false,
        };
        if !valid {
            return Err(NotMedia(if mode == Mode::Image {
                "This URL did not return a supported image. It may be a sign-in page or another file type."
            } else {
                "The link did not return the selected file type."
            })
            .into());
        }
        let name = if mode == Mode::Image {
            let stem = Path::new(name)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();
            format!(
                "{}.{}",
                files::sanitized(&stem),
                image_extension(&prefix).unwrap()
            )
        } else if Path::new(name).extension().is_none() {
            format!("{name}.mp4")
        } else {
            name.to_owned()
        };
        let output = stage.join(name);
        let mut file = tokio::fs::File::create_new(&output).await?;
        let started = Instant::now();
        let mut last = started;
        let mut received = prefix.len() as u64;
        file.write_all(&prefix).await?;
        progress(transfer(received, total, started));
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| anyhow!("The connection stopped before the file finished."))?
        {
            check_image_size(mode, received.saturating_add(chunk.len() as u64))?;
            file.write_all(&chunk).await?;
            received += chunk.len() as u64;
            if last.elapsed() >= Duration::from_millis(250) {
                progress(transfer(received, total, started));
                last = Instant::now();
            }
        }
        if total != 0 && received != total {
            bail!("The connection stopped before the file finished.");
        }
        file.flush().await?;
        progress(transfer(received, total, started));
        Ok(output)
    };
    tokio::select! { biased; _ = cancel.cancelled() => bail!("Download cancelled"), result = operation => result }
}

pub(super) fn check_image_size(mode: Mode, bytes: u64) -> Result<()> {
    if mode == Mode::Image && bytes > MAX_IMAGE_BYTES {
        bail!("Image exceeds 256 MB");
    }
    Ok(())
}

pub(super) fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("webp")
    } else if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        Some("tiff")
    } else if bytes.starts_with(b"BM") {
        Some("bmp")
    } else if bytes.starts_with(b"\0\0\x01\0") {
        Some("ico")
    } else if bytes.starts_with(b"\xff\x0a") || bytes.starts_with(b"\0\0\0\x0cJXL \r\n\x87\n") {
        Some("jxl")
    } else if bytes.get(4..8) == Some(b"ftyp") {
        let brands = &bytes[8..bytes.len().min(40)];
        if brands
            .windows(4)
            .any(|brand| brand == b"avif" || brand == b"avis")
        {
            Some("avif")
        } else if brands
            .windows(4)
            .any(|brand| matches!(brand, b"heic" | b"heix" | b"mif1" | b"hevc"))
        {
            Some("heic")
        } else {
            None
        }
    } else {
        None
    }
}
