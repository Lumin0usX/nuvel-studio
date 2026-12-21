// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::{platform, Installed, MARKER, MAX_PACKAGE_FILES};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Inventory {
    pub(super) schema: u8,
    pub(super) product: String,
    pub(super) platform: String,
    pub(super) version: String,
    pub(super) files: BTreeSet<String>,
}

impl Installed {
    pub(super) fn marker(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.root.join("Contents/Resources").join(MARKER)
        } else {
            self.root.join(MARKER)
        }
    }

    pub(super) fn inspect(&self) -> Result<Inventory> {
        ensure!(
            self.root.is_absolute() && self.root.canonicalize()? == self.root,
            "Invalid installation location."
        );
        ensure!(
            !self.root.join(".git").exists() && !self.root.join("Cargo.toml").exists(),
            "A source checkout is not an installed package."
        );
        let marker = self.marker();
        ensure!(
            regular(&marker)? && regular(&self.executable())?,
            "Invalid installation files."
        );
        let inventory: Inventory =
            serde_json::from_slice(&limited_file(&marker, 4 * 1024 * 1024)?)?;
        ensure!(
            inventory.schema == 1
                && inventory.product == "NÜVEL Studio Rust"
                && inventory.platform == platform(),
            "The package inventory does not belong to this application."
        );
        semver::Version::parse(&inventory.version)?;
        Ok(inventory)
    }

    pub(super) fn verify(&self, version: Option<&str>) -> Result<()> {
        let inventory = self.inspect()?;
        ensure!(
            version.is_none_or(|version| version == inventory.version),
            "Package version does not match the update."
        );
        ensure!(inventory.files == installed_files(self)?, "The installation has changed or contains extra files. Move your own files outside it first.");
        ensure!(
            self.ui().join("index.html").is_file(),
            "The package does not contain its UI."
        );
        crate::localization::Catalogs::load(&self.ui())?;
        Ok(())
    }
}

pub(super) fn regular(path: &Path) -> Result<bool> {
    let info = path.symlink_metadata()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if info.file_attributes() & 0x400 != 0 {
            return Ok(false);
        }
    }
    Ok(info.file_type().is_file())
}

pub(super) fn limited_file(path: &Path, max: u64) -> Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= max, "Package record is too large.");
    Ok(bytes)
}

fn installed_files(installed: &Installed) -> Result<BTreeSet<String>> {
    let marker = installed.marker();
    let mut files = BTreeSet::new();
    let mut folded = BTreeSet::new();
    for entry in walkdir::WalkDir::new(&installed.root)
        .follow_links(false)
        .min_depth(1)
    {
        let entry = entry?;
        ensure!(
            !entry.file_type().is_symlink(),
            "Package contains a symbolic link."
        );
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(
                entry.path().symlink_metadata()?.file_attributes() & 0x400 == 0,
                "Package contains a linked path."
            );
        }
        if entry.path() == marker {
            continue;
        }
        let path = entry.path().strip_prefix(&installed.root)?;
        let name = path
            .components()
            .map(|part| {
                part.as_os_str()
                    .to_str()
                    .context("Invalid package file name")
            })
            .collect::<Result<Vec<_>>>()?
            .join("/");
        ensure!(valid_relative(&name), "Invalid package path.");
        let normalized: String = name.nfc().collect();
        ensure!(
            folded.insert(normalized.to_lowercase()),
            "Package contains colliding paths."
        );
        ensure!(
            entry.file_type().is_dir() || entry.file_type().is_file(),
            "Package contains an unusual file type."
        );
        files.insert(normalized);
        ensure!(
            files.len() <= MAX_PACKAGE_FILES,
            "Package contains too many paths."
        );
    }
    Ok(files)
}

pub(super) fn valid_relative(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
        && path.split('/').all(|part| {
            !part.is_empty()
                && !part.ends_with(['.', ' '])
                && !part.chars().any(char::is_control)
                && crate::files::literal_name_for_package(part)
        })
        && Path::new(path)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

pub fn seal(path: &Path) -> Result<()> {
    let installed = Installed {
        root: path.canonicalize()?,
    };
    ensure!(
        installed.root.is_dir()
            && !installed.root.join(".git").exists()
            && !installed.root.join("Cargo.toml").exists(),
        "Choose a packaged installation, not a source checkout."
    );
    ensure!(
        regular(&installed.executable())? && installed.ui().join("index.html").is_file(),
        "Package layout is incomplete."
    );
    let marker = installed.marker();
    if marker.exists() {
        ensure!(regular(&marker)?, "Invalid inventory destination.");
    }
    let inventory = Inventory {
        schema: 1,
        product: "NÜVEL Studio Rust".into(),
        platform: platform(),
        version: env!("CARGO_PKG_VERSION").into(),
        files: installed_files(&installed)?,
    };
    let mut staged =
        tempfile::NamedTempFile::new_in(marker.parent().context("Invalid inventory path.")?)?;
    serde_json::to_writer(staged.as_file_mut(), &inventory)?;
    staged.persist(marker)?;
    installed.verify(Some(env!("CARGO_PKG_VERSION")))
}

pub fn verify_current() -> Result<()> {
    Installed::current()
        .context("This executable has no installed package.")?
        .verify(Some(env!("CARGO_PKG_VERSION")))
}
