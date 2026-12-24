// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::auth::apply_cookies;
use super::completion::completed_media;
use super::process::{engine_process, run_engine};
use super::progress::transfer;
use super::{tool, JobRequest, Mode, Progress, IMAGE_EXTENSIONS};
use anyhow::Result;
use reqwest::Url;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

/// Returns the completed files with the engine outcome, because an engine may
/// fail or stop after finishing some of them.
pub(super) async fn external_media(
    request: &JobRequest,
    url: &Url,
    stage: &Path,
    cookies: &str,
    recovered: bool,
    cancel: &CancellationToken,
    progress: Progress<'_>,
) -> Result<(Vec<PathBuf>, Result<()>)> {
    let work = stage.join("media");
    tokio::fs::create_dir(&work).await?;
    let mut command = if request.mode == Mode::Image {
        let mut command = engine_process("gallery-dl");
        command
            .args([
                "--config-ignore",
                "-o",
                r#"output.stdout={"encoding":"utf-8","errors":"replace","line_buffering":true}"#,
                "-o",
                "extractor.netrc=false",
                "-o",
                "cache.file=:memory:",
                "--no-input",
                "--no-colors",
                "--quiet",
                "--http-timeout",
                "20",
                "--retries",
                "2",
                "--filesize-max",
                "268435456",
                "--windows-filenames",
                "-D",
            ])
            .arg(&work)
            .arg("--filter")
            .arg(format!("extension.lower() in {IMAGE_EXTENSIONS:?}"))
            .args(["--Print", "after:nuvel-image:{_path}"]);
        command
    } else {
        media_command(request, &work, recovered)
    };
    let _cookie_guard = apply_cookies(&mut command, cookies, &request.cookie_path)?;
    command.arg("--").arg(url.as_str());
    let mut started = Instant::now();
    let mut previous = 0;
    let mut last_progress = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .unwrap_or(started);
    let mut count = 0;
    let mut completed = Vec::new();
    let result = run_engine(command, cancel, |line| {
        if let Some(value) = line
            .strip_prefix("nuvel:")
            .and_then(|line| serde_json::from_str::<Value>(line).ok())
        {
            let received = value["downloaded_bytes"].as_u64().unwrap_or_default();
            if received < previous {
                // Separate video and audio streams each count from zero.
                started = Instant::now();
            }
            previous = received;
            if last_progress.elapsed() >= Duration::from_millis(250) {
                let total = value["total_bytes"]
                    .as_u64()
                    .or_else(|| value["total_bytes_estimate"].as_u64())
                    .unwrap_or_default();
                progress(transfer(received, total, started));
                last_progress = Instant::now();
            }
        } else if request.mode == Mode::Image && line.starts_with("nuvel-image:") {
            completed.push(PathBuf::from(line.trim_start_matches("nuvel-image:")));
            count += 1;
            progress(json!({"phase":"downloading","progress_known":false,"image_count":count}));
        } else if let Some(title) = line
            .strip_prefix("nuvel-title:")
            .and_then(|title| serde_json::from_str::<String>(title).ok())
        {
            progress(json!({"title":title}));
        } else if matches!(
            line.strip_prefix("nuvel-post:started:"),
            Some("Merger" | "VideoConvertor" | "ExtractAudio")
        ) {
            progress(
                json!({"phase":"processing","detail":"กำลังรวมภาพและเสียง หรือแปลงไฟล์",
                "progress_known":false,"speed":"","eta":""}),
            );
        } else if let Some(path) = line.strip_prefix("nuvel-file:") {
            completed.push(PathBuf::from(path));
        }
    })
    .await;
    completed.retain(|path| matches_mode(path, request.mode));
    Ok((completed_media(&completed, &work), result))
}
fn matches_mode(path: &Path, mode: Mode) -> bool {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match mode {
        Mode::Video => {
            extension == "mp4"
                || (cfg!(target_os = "macos")
                    && matches!(extension.as_str(), "mkv" | "webm" | "mov"))
        }
        Mode::Image => IMAGE_EXTENSIONS.contains(&extension.as_str()),
        Mode::Audio => [
            "mp3", "aac", "m4a", "opus", "ogg", "vorbis", "wav", "flac", "aiff", "webm", "mp4",
        ]
        .contains(&extension.as_str()),
    }
}
fn media_command(request: &JobRequest, work: &Path, recovered: bool) -> Command {
    let mut command = engine_process("yt-dlp");
    command.args([
        "--ignore-config",
        "--encoding",
        "utf-8",
        "--no-cache-dir",
        "--no-playlist",
        "--socket-timeout",
        "20",
        "--newline",
        "--progress",
        "--print",
        "before_dl:nuvel-title:%(title)j",
        "--print",
        "after_move:nuvel-file:%(filepath)s",
        "--progress-template",
        "download:nuvel:%(progress)j",
        "--progress-template",
        "postprocess:nuvel-post:%(progress.status)s:%(progress.postprocessor)s",
        "--windows-filenames",
    ]);
    let ffmpeg = tool("ffmpeg");
    if Path::new(&ffmpeg).is_absolute() {
        command.arg("--ffmpeg-location").arg(ffmpeg);
    }
    match request.mode {
        Mode::Video => {
            let limit = if request.quality == "best" {
                String::new()
            } else {
                format!("[height<={}]", request.quality)
            };
            let format = format!("bestvideo*{limit}+bestaudio/best{limit}");
            command.args(["-f", &format]);
            if cfg!(target_os = "macos") {
                command.args(["--merge-output-format", "mkv"]);
            } else {
                command.args(["--merge-output-format", "mp4", "--recode-video", "mp4"]);
            }
        }
        Mode::Audio => {
            command.args(["-f", "bestaudio/best", "-x"]);
            if request.quality != "best" {
                command.args([
                    "--audio-format",
                    "mp3",
                    "--audio-quality",
                    &format!("{}K", request.quality),
                ]);
            }
        }
        Mode::Image => unreachable!(),
    }
    let filename = if recovered {
        "%(autonumber)06d/X-%(id)s [recovered].%(ext)s"
    } else {
        "%(autonumber)06d/%(title).150B [%(extractor_key)s-%(id)s].%(ext)s"
    };
    command.arg("-o").arg(work.join(filename));
    command
}
