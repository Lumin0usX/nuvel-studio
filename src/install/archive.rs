// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::inventory::{regular, valid_relative, Inventory};
use super::{bundle_name, platform, Installed, MARKER, MAX_PACKAGE_FILES, MAX_UNPACKED};
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Map};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;
use unicode_normalization::UnicodeNormalization;

pub fn archive(root: &Path, output: &Path) -> Result<()> {
    let app = Installed {
        root: root.canonicalize()?,
    };
    app.verify(Some(env!("CARGO_PKG_VERSION")))?;
    fs::create_dir_all(output)?;
    let destination = output.join(format!("NUVEL-Studio-Rust-{}.zip", platform()));
    let mut file = tempfile::NamedTempFile::new_in(output)?;
    let mut zip = zip::ZipWriter::new(file.as_file_mut());
    for entry in walkdir::WalkDir::new(&app.root)
        .follow_links(false)
        .min_depth(1)
    {
        let entry = entry?;
        let name = entry
            .path()
            .strip_prefix(&app.root)?
            .components()
            .map(|part| {
                part.as_os_str()
                    .to_str()
                    .context("Invalid package file name")
            })
            .collect::<Result<Vec<_>>>()?
            .join("/");
        let name = format!("{}/{name}", bundle_name());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        if entry.file_type().is_dir() {
            zip.add_directory(format!("{name}/"), options.unix_permissions(0o755))?;
        } else {
            let mode = archive_mode(entry.path(), &app.executable())?;
            zip.start_file(name, options.unix_permissions(mode))?;
            std::io::copy(&mut File::open(entry.path())?, &mut zip)?;
        }
    }
    zip.finish()?;
    file.persist_noclobber(&destination)?;
    println!("Local ZIP: {}", destination.display());
    Ok(())
}

fn archive_mode(path: &Path, executable: &Path) -> Result<u32> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.metadata()?.permissions().mode() & 0o111 != 0 {
            return Ok(0o755);
        }
    }
    Ok(if path == executable { 0o755 } else { 0o644 })
}

pub fn make_update_manifest(output: &Path) -> Result<()> {
    let version = env!("CARGO_PKG_VERSION");
    let mut packages = Map::new();
    for platform in ["windows-x64", "macos-arm64", "linux-x64", "linux-arm64"] {
        let name = format!("NUVEL-Studio-Rust-{platform}.zip");
        let path = output.join(&name);
        if !path.exists() {
            continue;
        }
        ensure!(regular(&path)?, "Invalid update archive path.");
        let mut zipped = zip::ZipArchive::new(File::open(&path)?)?;
        let marker = if platform.starts_with("macos") {
            format!("NÜVEL Studio.app/Contents/Resources/{MARKER}")
        } else {
            format!("NÜVEL Studio/{MARKER}")
        };
        let mut bytes = Vec::new();
        zipped
            .by_name(&marker)?
            .take(4 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= 4 * 1024 * 1024,
            "Update inventory exceeds the size limit."
        );
        let inventory: Inventory = serde_json::from_slice(&bytes)?;
        ensure!(
            inventory.schema == 1
                && inventory.product == "NÜVEL Studio Rust"
                && inventory.version == version
                && inventory.platform == platform,
            "Inconsistent update archive inventory."
        );
        let mut file = File::open(&path)?;
        let size = file.metadata()?.len();
        ensure!(
            size > 0 && size <= 1024 * 1024 * 1024,
            "Invalid package size."
        );
        let mut digest = Sha256::new();
        std::io::copy(&mut file, &mut digest)?;
        packages.insert(
            platform.into(),
            json!({"name":name,"size":size,"sha256":format!("{:x}", digest.finalize())}),
        );
    }
    ensure!(!packages.is_empty(), "No compatible Rust ZIPs were found.");
    let mut manifest = tempfile::NamedTempFile::new_in(output)?;
    serde_json::to_writer_pretty(
        &mut manifest,
        &json!({"schema":1,"version":version,"platforms":packages}),
    )?;
    manifest.persist_noclobber(output.join("studio-rust-update.json"))?;
    Ok(())
}

pub fn extract(archive: &Path, stage: &Path, cancel: &CancellationToken) -> Result<PathBuf> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    ensure!(
        !zip.is_empty() && zip.len() <= MAX_PACKAGE_FILES,
        "Invalid update archive."
    );
    let mut names = BTreeSet::new();
    let mut size = 0u64;
    for index in 0..zip.len() {
        ensure!(!cancel.is_cancelled(), "cancelled");
        let mut entry = zip.by_index(index)?;
        let entry_name = entry.name()?;
        let name = entry_name.trim_end_matches('/');
        ensure!(valid_relative(name), "Invalid archive path.");
        let first = name.split('/').next().unwrap_or_default();
        ensure!(first == bundle_name(), "Unexpected package folder.");
        ensure!(
            names.insert(name.nfc().collect::<String>().to_lowercase()),
            "Archive contains colliding paths."
        );
        let kind = entry.unix_mode().unwrap_or(0) & 0o170000;
        ensure!(
            matches!(kind, 0 | 0o040000 | 0o100000),
            "Package contains an unsupported file type."
        );
        size = size
            .checked_add(entry.size())
            .context("Invalid archive size.")?;
        ensure!(size <= MAX_UNPACKED, "Update archive is too large.");
        let output = stage.join(name);
        if entry.is_dir() {
            fs::create_dir_all(output)?;
        } else {
            fs::create_dir_all(output.parent().context("Invalid archive file path.")?)?;
            let mut file = File::create_new(&output)?;
            let declared = entry.size();
            let copied = crate::io_limits::copy_bounded(&mut entry, &mut file, declared, || {
                cancel.is_cancelled()
            })?;
            ensure!(
                copied == declared,
                "Archive entry size does not match its contents."
            );
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = if entry.unix_mode().unwrap_or(0) & 0o111 != 0 {
                    0o755
                } else {
                    0o644
                };
                fs::set_permissions(&output, fs::Permissions::from_mode(mode))?;
            }
        }
    }
    let root = stage.join(bundle_name());
    ensure!(root.is_dir(), "Missing application folder.");
    Ok(root)
}

pub fn validate_candidate(candidate: &Path, version: &str) -> Result<()> {
    let installed = Installed {
        root: candidate.to_path_buf(),
    };
    installed.verify(Some(version))?;
    #[cfg(target_os = "macos")]
    ensure!(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(candidate)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?
            .success(),
        "The macOS package signature did not validate."
    );
    let mut child = Command::new(installed.executable())
        .arg("--verify-install")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Could not start the staged application verifier.")?;
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        if let Some(status) = child.try_wait()? {
            ensure!(
                status.success(),
                "The staged application rejected its own package metadata."
            );
            break;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("The staged application verification timed out.");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}
