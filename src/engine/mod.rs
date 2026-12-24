// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

//! Download orchestration; transport, subprocesses and conversion live in dedicated modules.
mod auth;
mod completion;
mod conversion;
mod direct;
mod external;
mod metadata;
mod process;
mod progress;
mod request;
#[cfg(test)]
mod tests;

pub use direct::media_client;
pub use metadata::metadata;
pub use process::{engine_output, tool};
pub use request::{parse_url, JobRequest, MetadataRequest, Mode};

use crate::files;
use anyhow::{anyhow, bail, Result};
use auth::direct_cookies;
use conversion::{normalize_video, resize_image};
use direct::{
    direct_filename, download_direct, image_post_host, platform_label, DirectSource, NotMedia,
};
use external::external_media;
use reqwest::Url;
use serde_json::{json, Value};
use std::path::PathBuf;
use tokio_util::sync::CancellationToken;

const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "avif", "bmp", "tif", "tiff", "ico", "heic", "heif", "jxl",
];
const MAX_IMAGE_BYTES: u64 = 256 * 1024 * 1024;

pub type Progress<'a> = &'a (dyn Fn(Value) + Send + Sync);

#[derive(Debug)]
pub struct SavedFiles(pub Vec<PathBuf>);

impl std::fmt::Display for SavedFiles {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{} completed files were saved in the destination folder.",
            self.0.len()
        )
    }
}

impl std::error::Error for SavedFiles {}

pub async fn download(
    request: &JobRequest,
    url: &Url,
    client: &reqwest::Client,
    cancel: &CancellationToken,
    progress: Progress<'_>,
) -> Result<Vec<PathBuf>> {
    let staging = tempfile::Builder::new()
        .prefix(".studio-download-")
        .tempdir_in(&request.folder)?;
    files::hide(staging.path());
    let mut failure = None;
    let mut recovered_title = None;
    let filename = direct_filename(request.mode, &request.cookies, url);
    let probe_image = request.mode == Mode::Image && !image_post_host(url);
    let direct = if filename.is_some() || probe_image {
        let cookies = direct_cookies(request, url, cancel).await?;
        let source = DirectSource {
            url,
            mode: request.mode,
            cookies: cookies.as_ref(),
        };
        match download_direct(
            client,
            source,
            staging.path(),
            filename.as_deref().unwrap_or("image"),
            cancel,
            progress,
        )
        .await
        {
            Ok(file) => Some(file),
            // The media engines also understand pages whose address only looks
            // like a file, so the selected file type is not final here.
            Err(error)
                if error.is::<NotMedia>()
                    && (request.mode == Mode::Video
                        || filename.is_none()
                        || image_post_host(url)) =>
            {
                None
            }
            Err(error) => return Err(error),
        }
    } else {
        None
    };
    let mut media = if let Some(file) = direct {
        vec![file]
    } else {
        let (completed, outcome) = external_media(
            request,
            url,
            staging.path(),
            &request.cookies,
            false,
            cancel,
            progress,
        )
        .await?;
        match outcome {
            Ok(()) => completed,
            Err(error)
                if cancel.is_cancelled()
                    || request.mode == Mode::Image
                    || !completed.is_empty()
                    || crate::archive::status_link(url).is_none() =>
            {
                // The engine may fail after completing earlier album entries.
                // Completion markers exclude intermediate streams and unfinished
                // FFmpeg outputs even when those have a supported extension.
                failure = Some(error);
                completed
            }
            Err(original) => {
                progress(
                    json!({"phase":"connecting","detail":"โพสต์บน X ใช้ไม่ได้ · กำลังค้นหาสำเนาจาก Web Archive","progress_known":false,"percent":0}),
                );
                // An audio bitrate must not select a video height.
                let height = match request.mode {
                    Mode::Video => request.quality.as_str(),
                    _ => "best",
                };
                let recovered = match crate::archive::recover(url, height, cancel).await {
                    Ok(Some(recovered)) => recovered,
                    Ok(None) => {
                        return Err(original.context(
                            "โพสต์นี้อาจถูกลบไปแล้ว และยังไม่มีสำเนาวิดีโอใน Web Archive จึงกู้คืนไม่ได้",
                        ))
                    }
                    Err(error) if cancel.is_cancelled() => return Err(error),
                    Err(error) => return Err(original.context(error.to_string())),
                };
                progress(json!({"source":"X · Web Archive","title":recovered.title,
                    "detail":"พบสำเนาที่เก็บไว้ · กำลังดาวน์โหลด"}));
                recovered_title = Some(recovered.title);
                if request.mode == Mode::Video {
                    vec![
                        download_direct(
                            client,
                            DirectSource {
                                url: &recovered.url,
                                mode: request.mode,
                                cookies: None,
                            },
                            staging.path(),
                            &format!("{}.mp4", recovered.stem),
                            cancel,
                            progress,
                        )
                        .await?,
                    ]
                } else {
                    let retry = staging.path().join("archive");
                    tokio::fs::create_dir(&retry).await?;
                    let (completed, outcome) = external_media(
                        request,
                        &recovered.url,
                        &retry,
                        "none",
                        true,
                        cancel,
                        progress,
                    )
                    .await?;
                    failure = outcome.err();
                    completed
                }
            }
        }
    };
    if media.is_empty() {
        if let Some(error) = failure {
            return Err(error);
        }
        bail!(if request.mode == Mode::Image {
            "No images found. Use a direct image-post or album URL, or an account with access."
        } else {
            "The media engine returned no supported files."
        });
    }
    progress(json!({"phase":"processing","detail":"กำลังเตรียมไฟล์ให้พร้อม","speed":"","eta":""}));

    let mut saved = Vec::new();
    let multiple = media.len() > 1;
    for (index, file) in media.drain(..).enumerate() {
        if cancel.is_cancelled() && failure.is_none() {
            failure = Some(anyhow!("Download cancelled"));
        }
        let source = file.file_stem().unwrap_or_default().to_string_lossy();
        let title = recovered_title.as_deref().unwrap_or_else(|| {
            source
                .rsplit_once(" [")
                .map_or(source.as_ref(), |(title, _)| title)
        });
        let mut stem = files::output_stem(
            &request.name_preset,
            &request.output_name,
            title,
            &source,
            platform_label(url),
        );
        // Source names are already distinct and every random name is new.
        if multiple && !matches!(request.name_preset.as_str(), "source" | "random") {
            stem.push_str(&format!("-{:03}", index + 1));
        }
        let file = match request.mode {
            Mode::Image if request.quality != "best" && failure.is_none() => {
                match resize_image(
                    file.clone(),
                    staging.path(),
                    index,
                    &request.quality,
                    cancel,
                )
                .await
                {
                    Ok(resized) => resized,
                    Err(error) => {
                        // Keep the completed original even when conversion fails.
                        failure = Some(error);
                        file
                    }
                }
            }
            Mode::Video
                if failure.is_none()
                    && (cfg!(target_os = "macos")
                        || (request.quality != "best"
                            && file.parent() == Some(staging.path()))) =>
            {
                match normalize_video(file.clone(), staging.path(), &request.quality, cancel).await
                {
                    Ok(converted) => converted,
                    Err(error) => {
                        failure = Some(error);
                        file
                    }
                }
            }
            _ => file,
        };
        let folder = request.folder.clone();
        // Cancellation stops network/conversion work, not preservation of files
        // that already completed. Publishing still never replaces existing files.
        let cancelled = CancellationToken::new();
        let published =
            tokio::task::spawn_blocking(move || files::publish(&file, &folder, &stem, &cancelled))
                .await?;
        match published {
            Ok(path) => saved.push(path),
            Err(error) => {
                // A full destination or failed copy must not discard its only
                // completed original. This folder contains media, never cookies.
                let recovery = staging.keep();
                return Err(error
                    .context(format!(
                        "Completed originals remain in {}",
                        files::display(&recovery)
                    ))
                    .context(SavedFiles(saved)));
            }
        }
    }
    if let Some(error) = failure {
        return Err(error.context(SavedFiles(saved)));
    }
    Ok(saved)
}
