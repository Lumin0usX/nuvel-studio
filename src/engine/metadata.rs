// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::auth::apply_cookies;
use super::direct::direct_filename;
use super::process::{engine_process, run_engine_options};
use super::request::check_cookies;
use super::{parse_url, MetadataRequest, Mode};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::time::Duration;
use tokio_util::sync::CancellationToken;

pub async fn metadata(request: MetadataRequest, stop: &CancellationToken) -> Result<Value> {
    let url = parse_url(&request.url)?;
    check_cookies(&request.cookies, &request.cookie_path)?;
    if let Some(name) = direct_filename(request.mode, &request.cookies, &url) {
        let (title, format) = name.rsplit_once('.').unwrap_or((&name, ""));
        return Ok(
            json!({"title":title,"source":url.host_str(),"formats":[format],"resolutions":[]}),
        );
    }
    if request.mode == Mode::Image {
        return Ok(unavailable(
            "โหมดภาพอ่านโพสต์หรืออัลบั้มเมื่อเริ่มดาวน์โหลด คุณภาพต้นฉบับจะเก็บไฟล์ตามที่ต้นทางส่งให้",
        ));
    }
    let mut command = engine_process("yt-dlp");
    command.args([
        "--ignore-config",
        "--no-cache-dir",
        "--no-playlist",
        "--playlist-items",
        "1",
        "--socket-timeout",
        "10",
        "--dump-single-json",
    ]);
    let _cookie_guard = apply_cookies(&mut command, &request.cookies, &request.cookie_path)?;
    command.arg("--").arg(url.as_str());
    let mut info = None;
    run_engine_options(
        command,
        stop,
        4 * 1024 * 1024,
        Some(Duration::from_secs(20)),
        |line| {
            if let Ok(value) = serde_json::from_str::<Value>(line) {
                info = Some(value);
            }
        },
    )
    .await?;
    let info = info.context("The source returned no metadata.")?;
    if info["_type"] == "playlist" || info["entries"].is_array() {
        return Ok(unavailable(
            "ใช้ลิงก์คลิปโดยตรงเพื่อดูตัวอย่าง · คุณยังลองดาวน์โหลดลิงก์นี้ได้",
        ));
    }
    let formats = info["formats"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let resolutions = formats
        .iter()
        .filter_map(|value| value["height"].as_u64())
        // Audio formats can report a height of zero.
        .filter(|height| *height > 0)
        .collect::<std::collections::BTreeSet<_>>();
    let extensions = formats
        .iter()
        .filter_map(|value| value["ext"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    Ok(
        json!({"title":info["title"],"source":info["extractor_key"],"duration":info["duration"],
              "thumbnail":info["thumbnail"],"resolutions":resolutions,"formats":extensions}),
    )
}

fn unavailable(detail: &str) -> Value {
    json!({"unavailable":true,"detail":detail})
}
