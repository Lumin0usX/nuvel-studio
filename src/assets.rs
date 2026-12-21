// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{ensure, Context, Result};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use skrifa::{FontRef, MetadataProvider, Tag};
use std::fs;
use std::path::Path;

const GROUPS: [(&str, usize); 4] = [("en", 5), ("th", 5), ("ja", 3), ("zh-CN", 3)];

pub fn check(ui: &Path, generate: bool) -> Result<()> {
    crate::localization::Catalogs::load(ui)?;
    let root = ui.join("fonts");
    let catalog: Value = serde_json::from_slice(&fs::read(root.join("catalog.json"))?)?;
    ensure!(
        catalog["schema"] == 1
            && catalog["languages"]
                .as_object()
                .is_some_and(|languages| languages.len() == GROUPS.len()),
        "Unsupported font catalog."
    );
    let mut css = String::from(
        "/* Vendored original font files. Licenses and hashes: fonts/catalog.json. */\n",
    );
    let mut front = Map::new();
    for (language, count) in GROUPS {
        let group = &catalog["languages"][language];
        let sample = group["sample"]
            .as_str()
            .context("Missing font preview text.")?;
        let default = group["default"].as_str().context("Missing default font.")?;
        let fonts = group["fonts"]
            .as_array()
            .context("Missing font families.")?;
        ensure!(
            fonts.len() == count,
            "Incomplete font catalog for {language}."
        );
        let mut options = Vec::new();
        let mut ids = std::collections::HashSet::new();
        for font in fonts {
            let id = font["id"].as_str().context("Missing font ID.")?;
            let name = font["name"].as_str().context("Missing font name.")?;
            ensure!(
                safe_name(id) && ids.insert(id),
                "Invalid or repeated font ID."
            );
            let license = font["license"]
                .as_str()
                .context("Missing font license name.")?;
            ensure!(
                safe_name(license)
                    && fs::read_to_string(root.join(license))?.contains("SIL OPEN FONT LICENSE"),
                "Missing license for {id}."
            );
            let faces = font["files"].as_array().context("Missing font files.")?;
            ensure!(!faces.is_empty(), "Missing faces for {id}.");
            for record in faces {
                let filename = record["file"].as_str().context("Missing font filename.")?;
                ensure!(
                    safe_name(filename) && filename.ends_with(".ttf"),
                    "Invalid UI font filename."
                );
                let data = fs::read(root.join(filename))?;
                ensure!(
                    record["size"].as_u64() == Some(data.len() as u64)
                        && record["sha256"] == format!("{:x}", Sha256::digest(&data)),
                    "Font changed: {filename}"
                );
                let face = FontRef::new(&data)
                    .map_err(|error| anyhow::anyhow!("Invalid font {filename}: {error}"))?;
                let weight = face
                    .axes()
                    .iter()
                    .find(|axis| axis.tag() == Tag::new(b"wght"))
                    .map(|axis| {
                        format!("{} {}", axis.min_value().round(), axis.max_value().round())
                    })
                    .unwrap_or_else(|| face.attributes().weight.value().round().to_string());
                ensure!(
                    record["weight"] == weight,
                    "Font weight changed: {filename}"
                );
                ensure!(
                    sample
                        .chars()
                        .filter(|character| !character.is_whitespace())
                        .all(|character| face.charmap().map(character).is_some()),
                    "Missing sample glyph in {filename}"
                );
                css.push_str(&format!("@font-face {{ font-family: \"Studio-{id}\"; src: url(\"fonts/{filename}\") format(\"truetype\"); font-style: normal; font-weight: {weight}; font-display: swap; }}\n"));
            }
            options.push(json!({"id":id,"name":name}));
        }
        ensure!(
            ids.contains(default),
            "Invalid default font for {language}."
        );
        front.insert(
            language.to_owned(),
            json!({"default":default,"sample":sample,"fonts":options}),
        );
    }
    let js = format!("// Generated from fonts/catalog.json. Regenerate with nuvel-studio --generate-fonts.\nwindow.StudioFontCatalog = {};\n",
        serde_json::to_string_pretty(&front)?);
    if generate {
        fs::write(ui.join("fonts.css"), &css)?;
        fs::write(ui.join("font-catalog.js"), &js)?;
    }
    ensure!(
        fs::read_to_string(ui.join("fonts.css"))? == css,
        "Generated UI font CSS is outdated."
    );
    ensure!(
        fs::read_to_string(ui.join("font-catalog.js"))? == js,
        "Generated UI font catalog is outdated."
    );
    for icon in ["app-icon-1024.png", "app-icon.ico", "app-icon.icns"] {
        let path = ui
            .parent()
            .context("Missing project root.")?
            .join("assets/branding")
            .join(icon);
        if path.exists() {
            ensure!(
                fs::metadata(&path)?.len() > 64,
                "Incomplete branding icon: {icon}"
            );
        }
    }
    Ok(())
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
}
