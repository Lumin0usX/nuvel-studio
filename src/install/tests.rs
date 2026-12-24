// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::inventory::valid_relative;
use super::maintenance::{
    remove_finished_helpers, remove_older_backups, replace, wait_until_ready,
};
use super::*;
use std::fs;
use std::path::Path;
use std::time::Duration;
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
fn an_update_is_kept_only_after_its_interface_reports_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ready = dir.path().join("ready");
    let sleeper = || {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("ping");
            command.args(["-n", "30", "127.0.0.1"]);
            command
        } else {
            let mut command = Command::new("sleep");
            command.arg("30");
            command
        };
        command.stdout(Stdio::null()).spawn().unwrap()
    };
    let mut stuck = sleeper();
    let error = wait_until_ready(&mut stuck, &ready, Duration::from_millis(300)).unwrap_err();
    assert!(error.to_string().contains("did not finish"), "{error}");
    assert!(stuck.try_wait().unwrap().is_some(), "it must be stopped");

    let mut closed = sleeper();
    closed.kill().unwrap();
    let error = wait_until_ready(&mut closed, &ready, Duration::from_secs(10)).unwrap_err();
    assert!(error.to_string().contains("closed during"), "{error}");

    fs::write(&ready, []).unwrap();
    let mut healthy = sleeper();
    wait_until_ready(&mut healthy, &ready, Duration::from_secs(10)).unwrap();
    assert!(healthy.try_wait().unwrap().is_none());
    healthy.kill().unwrap();
}

#[test]
fn cleanup_keeps_the_newest_backup_and_anything_with_other_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let old = fixture(&root.join(".nuvel-backup-1"));
    let edited = fixture(&root.join(".nuvel-backup-2"));
    fs::write(edited.root.join("user.mp4"), b"keep").unwrap();
    let newest = fixture(&root.join(".nuvel-backup-3"));
    let unrelated = fixture(&root.join("other"));
    remove_older_backups(&newest.root);
    assert!(!old.root.exists());
    assert!(edited.root.join("user.mp4").is_file());
    assert!(newest.executable().is_file() && unrelated.executable().is_file());

    let program = if cfg!(windows) {
        "maintain.exe"
    } else {
        "maintain"
    };
    let finished = root.join("nuvel-maintenance-1");
    let shared = root.join("nuvel-maintenance-2");
    for helper in [&finished, &shared] {
        fs::create_dir(helper).unwrap();
        fs::write(helper.join(program), b"fixture").unwrap();
        fs::write(helper.join("plan.json"), b"{}").unwrap();
    }
    fs::write(shared.join("notes.txt"), b"keep").unwrap();
    remove_finished_helpers(&root);
    assert!(!finished.exists());
    assert!(shared.join("notes.txt").is_file());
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
