// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use crate::files;
use anyhow::{anyhow, bail, Context, Result};
use reqwest::Url;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Video,
    Audio,
    Image,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Image => "image",
        }
    }
}

fn default_quality() -> String {
    "best".into()
}
fn default_cookies() -> String {
    "none".into()
}
fn default_mode() -> Mode {
    Mode::Video
}

#[derive(Debug, Deserialize)]
pub struct JobRequest {
    pub url: String,
    pub folder: PathBuf,
    #[serde(default = "default_mode")]
    pub mode: Mode,
    #[serde(default = "default_quality")]
    pub quality: String,
    #[serde(default = "default_cookies")]
    pub cookies: String,
    #[serde(default)]
    pub cookie_path: PathBuf,
    #[serde(default)]
    pub output_name: String,
    #[serde(default)]
    pub name_preset: String,
}

impl JobRequest {
    pub fn validate(&mut self) -> Result<Url> {
        self.url = self.url.trim().into();
        let url = parse_url(&self.url)?;
        self.folder = files::expand_home(&self.folder)
            .canonicalize()
            .context("Choose an existing output folder first")?;
        if !self.folder.is_dir() {
            bail!("Choose an existing output folder first");
        }
        let choices = match self.mode {
            Mode::Video => &["4320", "2160", "1440", "1080", "720", "480", "360"][..],
            Mode::Audio => &["320", "256", "192", "128", "96"],
            Mode::Image => &["4096", "2560", "2048", "1920", "1280", "1024", "640"],
        };
        if self.quality != "best" && !choices.contains(&self.quality.as_str()) {
            bail!("Invalid quality for this media type");
        }
        self.output_name = files::literal_name(&self.output_name)?;
        if self.name_preset.is_empty() {
            self.name_preset = if self.output_name.is_empty() {
                "source"
            } else {
                "custom"
            }
            .into();
        }
        if ![
            "source",
            "title",
            "title_date",
            "platform_date",
            "date_time",
            "random",
            "custom",
        ]
        .contains(&self.name_preset.as_str())
        {
            bail!("Choose a naming preset from the list.");
        }
        if self.name_preset == "custom" && self.output_name.is_empty() {
            self.name_preset = "source".into();
        }
        check_cookies(&self.cookies, &self.cookie_path)?;
        Ok(url)
    }

    pub fn quality_label(&self) -> String {
        match (self.mode, self.quality.as_str()) {
            (Mode::Video, "best") => "สูงสุดจากต้นทาง".into(),
            (_, "best") => "ต้นฉบับจากต้นทาง".into(),
            (Mode::Video, quality) => format!("ไม่เกิน {quality}p"),
            (Mode::Audio, quality) => format!("MP3 {quality} kbps"),
            (Mode::Image, quality) => format!("ด้านยาวไม่เกิน {quality}px"),
        }
    }
}

pub fn parse_url(value: &str) -> Result<Url> {
    let url =
        Url::parse(value.trim()).map_err(|_| anyhow!("Paste a URL starting with https://"))?;
    if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
        bail!("Paste a URL starting with https://");
    }
    if !url.username().is_empty() || url.password().is_some() {
        bail!("Use a link without an embedded user name or password.");
    }
    Ok(url)
}

pub(super) fn check_cookies(cookies: &str, path: &Path) -> Result<()> {
    match cookies {
        "file" if !path.is_file() => bail!("cookies.txt file not found"),
        "file" | "none" | "chrome" | "edge" | "firefox" | "brave" | "opera" | "vivaldi"
        | "safari" => Ok(()),
        _ => bail!("Invalid cookie option"),
    }
}
#[derive(Deserialize)]
pub struct MetadataRequest {
    pub(super) url: String,
    #[serde(default = "default_mode")]
    pub(super) mode: Mode,
    #[serde(default = "default_cookies")]
    pub(super) cookies: String,
    #[serde(default)]
    pub(super) cookie_path: PathBuf,
}
