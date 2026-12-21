// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::process::{engine_process, run_engine, run_engine_with_timeout, stop_process};
use anyhow::{anyhow, bail, ensure, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

#[derive(Debug)]
struct MediaProbe {
    h264: bool,
    aac: bool,
    size: Option<(u32, u32)>,
}

fn parse_probe(text: &str) -> MediaProbe {
    let video = text
        .lines()
        .find_map(|line| line.split_once("Video:").map(|(_, video)| video));
    let audio = text
        .lines()
        .find_map(|line| line.split_once("Audio:").map(|(_, audio)| audio));
    let dimensions = regex::Regex::new(r"\b(\d{1,6})x(\d{1,6})(?:\s|,|\[|$)").unwrap();
    let size = video
        .and_then(|video| dimensions.captures(video))
        .and_then(|parts| Some((parts[1].parse().ok()?, parts[2].parse().ok()?)));
    let h264 = video.is_some_and(|video| {
        video.trim_start().starts_with("h264 ") || video.trim_start().starts_with("h264,")
    }) && video.is_some_and(|video| {
        regex::Regex::new(r"\byuv420p(?:\(|,|\s|$)")
            .unwrap()
            .is_match(video)
    });
    let aac = audio.is_none_or(|audio| audio.trim_start().starts_with("aac (LC)"));
    MediaProbe { h264, aac, size }
}

async fn probe_media(path: &Path, cancel: &CancellationToken, image: bool) -> Result<MediaProbe> {
    let mut command = engine_process("ffmpeg");
    command.args(["-nostdin", "-hide_banner"]);
    if image {
        command.args(["-max_pixels", "64000000"]);
    }
    command
        .arg("-i")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command
        .spawn()
        .context("Could not inspect the downloaded media. Check FFmpeg.")?;
    let stderr = child
        .stderr
        .take()
        .context("The media inspection pipe is unavailable.")?;
    let operation = async {
        let mut bytes = Vec::new();
        stderr.take(65_536).read_to_end(&mut bytes).await?;
        if bytes.len() >= 65_536 {
            bail!("Media inspection exceeded the output limit.");
        }
        child.wait().await?;
        let text = String::from_utf8_lossy(&bytes);
        if !text.contains("Video:") {
            bail!("The downloaded file has no readable video or image stream.");
        }
        Ok(parse_probe(&text))
    };
    let result = tokio::select! {
        biased;
        _ = cancel.cancelled() => Err(anyhow!("Download cancelled")),
        result = tokio::time::timeout(Duration::from_secs(15), operation) => result.unwrap_or_else(|_| Err(anyhow!("Media inspection timed out."))),
    };
    if result.is_err() {
        stop_process(&mut child).await;
    }
    result
}

fn conversion_output(stage: &Path, filename: &str) -> Result<PathBuf> {
    // Give every conversion a distinct directory, even if its source was named
    // converted.mp4 or resized-0.png. The outer staging owner cleans it up.
    Ok(tempfile::Builder::new()
        .prefix("converted-")
        .tempdir_in(stage)?
        .keep()
        .join(filename))
}

pub(super) async fn normalize_video(
    path: PathBuf,
    stage: &Path,
    quality: &str,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let probe = probe_media(&path, cancel, false).await?;
    let height = quality.parse::<u32>().ok();
    let downscale = height.is_some_and(|cap| probe.size.is_none_or(|(_, height)| height > cap));
    let copy_video = probe.h264 && !downscale;
    let output = conversion_output(stage, "video.mp4")?;
    let mut command = engine_process("ffmpeg");
    command
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-map", "0:v:0", "-map", "0:a:0?", "-sn", "-dn"]);
    if copy_video {
        command.args(["-c:v", "copy"]);
    } else {
        if cfg!(target_os = "macos") {
            command.args(["-c:v", "h264_videotoolbox", "-allow_sw", "1", "-q:v", "75"]);
        } else if cfg!(windows) {
            command.args([
                "-c:v",
                "h264_mf",
                "-rate_control",
                "quality",
                "-quality",
                "90",
            ]);
        } else {
            command.args(["-c:v", "libx264", "-preset", "medium", "-crf", "18"]);
        }
        let filter = if let Some(height) = height.filter(|_| downscale) {
            format!("scale=-2:trunc(min(ih\\,{height})/2)*2")
        } else {
            "pad=ceil(iw/2)*2:ceil(ih/2)*2".into()
        };
        command.args(["-pix_fmt", "yuv420p", "-vf", &filter]);
    }
    if probe.aac {
        command.args(["-c:a", "copy"]);
    } else {
        command.args(["-c:a", "aac", "-b:a", "192k"]);
    }
    command
        .args(["-tag:v", "avc1", "-movflags", "+faststart", "-f", "mp4"])
        .arg(&output);
    run_engine(command, cancel, |_| {})
        .await
        .context("Could not prepare the compatible MP4. The completed original was kept.")?;
    Ok(output)
}

pub(super) async fn resize_image(
    path: PathBuf,
    stage: &Path,
    _index: usize,
    quality: &str,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let animation = crate::animation::read(&path)?;
    let probe = probe_media(&path, cancel, true).await?;
    let cap = quality.parse::<u32>()?;
    if probe
        .size
        .is_some_and(|(width, height)| width.max(height) <= cap)
    {
        return Ok(path);
    }
    let frame_limit = if let Some((width, height)) = probe.size {
        crate::animation::frame_limit(width, height, cap)?
    } else {
        crate::animation::MAX_FRAMES
    };
    if let Some(info) = &animation {
        if info.format == crate::animation::Format::Tiff && info.frames > 1 {
            bail!("Multi-page images require original quality. The original was kept.");
        }
        if info.frames > frame_limit {
            bail!("The animation is too large to resize. Choose original quality; the original was kept.");
        }
    }
    let output = conversion_output(stage, &format!("image.{extension}"))?;
    let mut command = engine_process("ffmpeg");
    let filter = format!(
        "scale=w=min(iw\\,{quality}):h=min(ih\\,{quality}):force_original_aspect_ratio=decrease"
    );
    command.args([
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "error",
        "-max_pixels",
        "64000000",
    ]);
    if animation.as_ref().is_some_and(|info| {
        matches!(
            info.format,
            crate::animation::Format::Png | crate::animation::Format::Gif
        )
    }) {
        command.args(["-ignore_loop", "1"]);
    }
    command
        .arg("-i")
        .arg(path)
        .args(["-vf", &filter, "-threads", "1"]);
    if let Some(info) = &animation {
        match info.format {
            crate::animation::Format::Png => {
                command.args(["-f", "apng", "-plays", &info.plays.unwrap_or(0).to_string()]);
            }
            crate::animation::Format::Gif => {
                command.args([
                    "-loop",
                    &info
                        .plays
                        .map_or_else(|| "-1".into(), |count| count.to_string()),
                ]);
            }
            crate::animation::Format::Webp => {
                command.args(["-loop", &info.plays.unwrap_or(0).to_string()]);
            }
            crate::animation::Format::Tiff => {}
        }
        command.args(["-frames:v", &(frame_limit + 1).to_string()]);
    } else if !matches!(extension.as_str(), "gif" | "webp") {
        command.args(["-frames:v", "1"]);
    }
    if matches!(extension.as_str(), "jpg" | "jpeg") {
        command.args(["-q:v", "2"]);
    }
    command.args(["-progress", "pipe:1"]).arg(&output);
    let operation = cancel.child_token();
    let mut exceeded = false;
    let result = run_engine_with_timeout(command, &operation, Duration::from_secs(180), |line| {
        if line
            .strip_prefix("frame=")
            .and_then(|value| value.trim().parse::<u32>().ok())
            .is_some_and(|frames| frames > frame_limit)
        {
            exceeded = true;
            operation.cancel();
        }
    })
    .await;
    if exceeded {
        bail!("The animation exceeds the output frame/pixel limit. The original was kept.");
    }
    result.context("Could not resize the image.")?;
    if let Some(original) = animation.filter(|info| info.frames > 1) {
        let converted = crate::animation::read(&output)?
            .context("The image engine did not preserve the animation. The original was kept.")?;
        ensure!(
            converted.format == original.format
                && converted.frames == original.frames
                && converted.plays == original.plays,
            "The image engine changed animation frames or loops. The original was kept."
        );
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quicktime_copy_requires_h264_eight_bit_and_aac_lc() {
        let compatible = parse_probe("Stream #0:0: Video: h264 (High), yuv420p(tv), 1920x1080 [SAR 1:1]\nStream #0:1: Audio: aac (LC), 48000 Hz");
        assert!(compatible.h264 && compatible.aac);
        assert_eq!(compatible.size, Some((1920, 1080)));
        assert!(
            !parse_probe("Video: h264 (High 10), yuv420p10le, 1920x1080\nAudio: aac (HE-AAC)").h264
        );
        let unsupported = parse_probe("Video: av1, yuv420p, 1280x720\nAudio: opus, 48000 Hz");
        assert!(!unsupported.h264 && !unsupported.aac);
    }
}
