// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{bail, Result};
use jiff::Zoned;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

const MEDIA_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "webm", "mov", "m4v", "avi", "mp3", "m4a", "aac", "opus", "ogg", "wav", "flac",
    "aiff", "jpg", "jpeg", "png", "webp", "gif", "avif", "bmp", "tif", "tiff", "heic", "heif",
    "jxl", "ico",
];

pub fn literal_name(name: &str) -> Result<String> {
    let normalized: String = name.trim().nfc().collect();
    let mut name = normalized.as_str();
    if name.is_empty() {
        return Ok(String::new());
    }
    if name.chars().any(invalid_character) || name.ends_with('.') {
        bail!("Use a file name without folders or reserved characters.");
    }
    while let Some((stem, extension)) = name.rsplit_once('.') {
        if !MEDIA_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()) {
            break;
        }
        name = stem.trim_end();
    }
    if name.is_empty() || name.ends_with('.') || name.len() > 160 || reserved_name(name) {
        bail!("Choose a shorter, valid file name.");
    }
    Ok(name.to_owned())
}

fn invalid_character(character: char) -> bool {
    character.is_control() || "<>:\"/\\|?*".contains(character)
}

pub fn literal_name_for_package(name: &str) -> bool {
    !reserved_name(name)
}

fn reserved_name(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|index| {
                matches!(
                    index,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
}

pub fn sanitized(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|character| {
            if invalid_character(character) {
                '_'
            } else {
                character
            }
        })
        .collect();
    let name = name.trim_matches([' ', '.']);
    if name.is_empty() || reserved_name(name) {
        "media".into()
    } else {
        name.into()
    }
}

pub fn output_stem(
    preset: &str,
    custom: &str,
    title: &str,
    source: &str,
    platform: &str,
) -> String {
    let now = Zoned::now();
    match preset {
        "custom" => custom.into(),
        "title" => title.into(),
        "title_date" => format!("{title} {}", now.strftime("%F")),
        "platform_date" => format!("{platform} {}", now.strftime("%F %H-%M-%S")),
        "date_time" => now.strftime("%F %H-%M-%S").to_string(),
        "random" => {
            let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            let mut value = Uuid::new_v4().as_u128();
            (0..4)
                .map(|_| {
                    (0..4)
                        .map(|_| {
                            let character = alphabet[(value % 62) as usize] as char;
                            value /= 62;
                            character
                        })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("-")
        }
        _ => source.into(),
    }
}

pub fn publish(
    source: &Path,
    folder: &Path,
    stem: &str,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let extension = source
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("bin");
    let stem = sanitized(stem);
    for number in 0..10_000 {
        if cancel.is_cancelled() {
            bail!("Download cancelled");
        }
        let suffix = if number == 0 {
            format!(".{extension}")
        } else {
            format!(" ({number}).{extension}")
        };
        let prefix = truncate_utf8(&stem, 240usize.saturating_sub(suffix.len()));
        let target = folder.join(format!("{prefix}{suffix}"));
        match fs::hard_link(source, &target) {
            Ok(()) => return Ok(target),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) => {
                let mut staged = tempfile::NamedTempFile::new_in(folder)?;
                let mut input = File::open(source)?;
                let mut buffer = vec![0; 1024 * 1024];
                loop {
                    if cancel.is_cancelled() {
                        bail!("Download cancelled");
                    }
                    let count = input.read(&mut buffer)?;
                    if count == 0 {
                        break;
                    }
                    staged.write_all(&buffer[..count])?;
                }
                if cancel.is_cancelled() {
                    bail!("Download cancelled");
                }
                match staged.persist_noclobber(&target) {
                    Ok(_) => return Ok(target),
                    Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(error.error.into()),
                }
            }
        }
    }
    bail!("Too many files already have this name.")
}

fn truncate_utf8(value: &str, max: usize) -> &str {
    let mut boundary = max.min(value.len());
    while !value.is_char_boundary(boundary) {
        boundary -= 1;
    }
    &value[..boundary]
}

/// Browser data of the desktop window (Windows only).
pub const WEBVIEW_FOLDER: &str = "nuvel-webview";
/// The most recent startup failure.
pub const STARTUP_LOG: &str = "nuvel-startup.log";

pub fn preferences_path() -> PathBuf {
    std::env::var_os("NUVEL_PREFERENCES")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            configuration_directory()
                .unwrap_or_else(std::env::temp_dir)
                .join("NuvelStudio")
                .join("rust-preferences.json")
        })
}

/// A path beside the preferences, always outside the sealed installation folder.
pub fn data_path(name: &str) -> io::Result<PathBuf> {
    std::path::absolute(preferences_path().with_file_name(name))
}

fn configuration_directory() -> Option<PathBuf> {
    if cfg!(windows) {
        dirs::data_local_dir()
    } else {
        dirs::config_dir()
    }
}

pub fn load_preferences(path: &Path) -> Value {
    let load = |file: &Path| -> Option<Value> {
        if fs::metadata(file).ok()?.len() > 65_536 {
            return None;
        }
        serde_json::from_slice(&fs::read(file).ok()?).ok()
    };
    // Match the legacy location once, then save into the Rust store.
    let raw = load(path).or_else(|| {
        configuration_directory()
            .and_then(|dir| load(&dir.join("NuvelStudio").join("preferences.json")))
    });
    preferences(&raw.unwrap_or(Value::Null))
}

pub fn preferences(input: &Value) -> Value {
    let folder = dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir);
    let mut result = json!({
        "folder": folder, "sidebar": "auto", "reducedMotion": false, "density": "comfortable",
        "language": "th", "theme": "dark", "visualStyle": "obsidian", "glassOpacity": 72,
        "namePreset": "source", "fonts": {}
    });
    for (key, choices) in [
        ("sidebar", &["auto", "expanded", "collapsed"][..]),
        ("density", &["comfortable", "compact"]),
        ("language", &["th", "en", "ja", "zh-CN"]),
        ("theme", &["dark", "light", "system"]),
        ("visualStyle", &["obsidian", "glass"]),
        (
            "namePreset",
            &[
                "source",
                "title",
                "title_date",
                "platform_date",
                "date_time",
                "random",
                "custom",
            ],
        ),
    ] {
        if input[key]
            .as_str()
            .is_some_and(|value| choices.contains(&value))
        {
            result[key] = input[key].clone();
        }
    }
    if let Some(folder) = input["folder"]
        .as_str()
        .filter(|path| Path::new(path).is_dir())
    {
        result["folder"] = json!(folder);
    }
    if let Some(value) = input["reducedMotion"].as_bool() {
        result["reducedMotion"] = json!(value);
    }
    if let Some(value) = input["glassOpacity"].as_u64() {
        result["glassOpacity"] = json!(value.min(100));
    }
    for language in ["th", "en", "ja", "zh-CN"] {
        if let Some(font) = input["fonts"][language]
            .as_str()
            .filter(|value| value.len() <= 64)
        {
            result["fonts"][language] = json!(font);
        }
    }
    result
}

pub fn save_preferences(path: &Path, data: &Value) -> Result<()> {
    let folder = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    serde_json::to_writer(&mut file, data)?;
    file.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn random_names_keep_the_legacy_four_group_shape() {
        for _ in 0..20 {
            let name = output_stem("random", "", "", "", "media");
            let groups: Vec<_> = name.split('-').collect();
            assert_eq!(groups.len(), 4);
            assert!(groups
                .iter()
                .all(|group| group.len() == 4
                    && group.bytes().all(|byte| byte.is_ascii_alphanumeric())));
        }
    }

    #[test]
    fn literal_names_normalize_unicode_and_strip_image_extensions() {
        assert_eq!(literal_name("photo.heif").unwrap(), "photo");
        assert_eq!(literal_name("Cafe\u{301}.png").unwrap(), "Café");
        assert!(literal_name("../photo").is_err());
        assert!(literal_name("CON.heif").is_err());
    }
}
