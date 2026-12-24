// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::inventory::valid_relative;
use super::maintenance::replace;
use super::*;
use std::fs;
use std::path::Path;
use tokio_util::sync::CancellationToken;

fn fixture(path: &Path) -> Installed {
    fs::create_dir_all(path).unwrap();
    let app = Installed {
        root: path.canonicalize().unwrap(),
    };
    fs::create_dir_all(app.ui()).unwrap();
    fs::write(app.ui().join("index.html"), "ui").unwrap();
    fs::create_dir(app.ui().join("locales")).unwrap();
    for language in crate::localization::LANGUAGES {
        fs::write(
            app.ui().join("locales").join(format!("{language}.json")),
            b"{\"Settings\":\"Settings\"}",
        )
        .unwrap();
    }
    fs::create_dir_all(app.executable().parent().unwrap()).unwrap();
    fs::write(app.executable(), "binary fixture").unwrap();
    seal(path).unwrap();
    app
}

#[test]
fn installation_inventory_rejects_user_files_and_preserves_rollback() {
    let dir = tempfile::tempdir().unwrap();
    let fresh = dir.path().join("fresh");
    let old = fixture(&dir.path().join("installed"));
    let new = fixture(&fresh);
    fs::write(old.root.join("user.mp4"), b"do not move").unwrap();
    assert!(old.verify(None).is_err());
    assert!(replace(&old, &new, env!("CARGO_PKG_VERSION")).is_err());
    assert!(old.root.join("user.mp4").is_file());
    fs::remove_file(old.root.join("user.mp4")).unwrap();
    let backup = replace(&old, &new, env!("CARGO_PKG_VERSION")).unwrap();
    assert!(backup.is_dir() && old.executable().is_file() && !fresh.exists());
}

#[test]
fn local_release_archive_round_trips_and_generates_a_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let package = fixture(&dir.path().join("original"));
    let output = dir.path().join("release");
    archive(&package.root, &output).unwrap();
    make_update_manifest(&output).unwrap();
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join("studio-rust-update.json")).unwrap()).unwrap();
    let asset = &manifest["platforms"][platform()];
    assert_eq!(asset["sha256"].as_str().unwrap().len(), 64);
    let target = dir.path().join("extracted");
    fs::create_dir(&target).unwrap();
    let target = target.canonicalize().unwrap();
    let file = output.join(asset["name"].as_str().unwrap());
    let root = extract(&file, &target, &CancellationToken::new()).unwrap();
    Installed { root }
        .verify(Some(env!("CARGO_PKG_VERSION")))
        .unwrap();
    let cancel = CancellationToken::new();
    cancel.cancel();
    assert!(extract(&file, &target, &cancel).is_err());
}

#[test]
fn paths_cannot_leave_the_package_or_use_windows_devices() {
    for invalid in [
        "../media",
        "/tmp/file",
        "ui/../user",
        "ui//file",
        "ui/C:bundle",
        "CON.txt",
        "ui/trailing.",
    ] {
        assert!(!valid_relative(invalid), "{invalid}");
    }
    assert!(valid_relative("Contents/Resources/ภาษาไทย.png"));
}

#[test]
fn installation_verification_rejects_invalid_translation_content() {
    let dir = tempfile::tempdir().unwrap();
    let package = fixture(&dir.path().join("package"));
    fs::write(package.ui().join("locales/ja.json"), b"not json").unwrap();
    assert!(package.verify(None).is_err());
}

#[cfg(unix)]
#[test]
fn bundled_engines_remain_executable_after_an_update_archive_round_trip() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let package = fixture(&dir.path().join("package"));
    let engine = package.ui().parent().unwrap().join("bin/ffmpeg");
    fs::create_dir_all(engine.parent().unwrap()).unwrap();
    fs::write(&engine, b"synthetic engine fixture").unwrap();
    fs::set_permissions(&engine, fs::Permissions::from_mode(0o755)).unwrap();
    seal(&package.root).unwrap();
    let output = dir.path().join("release");
    archive(&package.root, &output).unwrap();
    let stage = dir.path().join("extracted");
    fs::create_dir(&stage).unwrap();
    let root = extract(
        &output.join(format!("NUVEL-Studio-Rust-{}.zip", platform())),
        &stage,
        &CancellationToken::new(),
    )
    .unwrap();
    let relative = engine.strip_prefix(&package.root).unwrap();
    assert_ne!(
        root.join(relative).metadata().unwrap().permissions().mode() & 0o111,
        0
    );
}
