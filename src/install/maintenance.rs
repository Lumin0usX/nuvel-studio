// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::inventory::{limited_file, regular};
use super::{bundle_name, validate_candidate, Installed};
use anyhow::{anyhow, bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use uuid::Uuid;

pub(super) const HELPER_PREFIX: &str = "nuvel-maintenance-";
const BACKUP_PREFIX: &str = ".nuvel-backup-";
const STARTUP_TIMEOUT: Duration = Duration::from_secs(45);

#[derive(Deserialize, Serialize)]
pub(super) struct Plan {
    pub(super) installation: PathBuf,
    pub(super) stage: Option<PathBuf>,
    pub(super) operation: Operation,
}

#[derive(Deserialize, Serialize)]
pub(super) enum Operation {
    Uninstall { preferences: bool },
    Update { candidate: PathBuf, version: String },
}

pub fn apply(plan_path: &Path) -> Result<()> {
    let plan: Plan = serde_json::from_slice(&limited_file(plan_path, 32 * 1024)?)?;
    let installed = Installed {
        root: plan.installation,
    };
    let lock = installed.lock_file()?;
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            Err(_) => bail!("NÜVEL Studio did not stop before maintenance."),
        }
    }
    installed.verify(None)?;
    match plan.operation {
        Operation::Uninstall { preferences } => uninstall(&installed, preferences)?,
        Operation::Update { candidate, version } => {
            let stage = plan.stage.context("Missing update staging folder.")?;
            ensure!(
                stage.canonicalize()? == stage
                    && stage.parent() == installed.root.parent()
                    && stage
                        .file_name()
                        .is_some_and(|name| name.to_string_lossy().starts_with(".nuvel-update-"))
                    && candidate == stage.join(bundle_name()),
                "Update staging folder is outside the installation directory."
            );
            let staged = Installed { root: candidate };
            let result = validate_candidate(&staged.root, &version)
                .and_then(|()| update(&installed, &staged, &version, lock));
            // Only the refused or already moved candidate was in here.
            let _ = fs::remove_dir_all(&stage);
            if let Err(error) = result {
                // The old version is back in place; do not leave the user without it.
                let _ = Command::new(installed.executable())
                    .current_dir(&installed.root)
                    .spawn();
                return Err(error);
            }
        }
    }
    #[cfg(unix)]
    if let Some(helper) = plan_path.parent().filter(|path| {
        path.file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(HELPER_PREFIX))
    }) {
        let _ = fs::remove_file(plan_path);
        let _ = fs::remove_file(helper.join("maintain"));
        let _ = fs::remove_dir(helper);
    }
    Ok(())
}

/// Replace the app, start the new version and keep it only when it works.
fn update(installed: &Installed, staged: &Installed, version: &str, lock: fs::File) -> Result<()> {
    let backup = replace(installed, staged, version)?;
    drop(lock);
    let ready = staged.root.with_file_name("ready");
    let started = Command::new(installed.executable())
        .current_dir(&installed.root)
        .env(super::STARTUP_READY, &ready)
        .spawn()
        .context("Could not start the updated app.")
        .and_then(|mut child| wait_until_ready(&mut child, &ready, STARTUP_TIMEOUT));
    let _ = fs::remove_file(&ready);
    if let Err(error) = started {
        // Browser processes of the stopped app can hold its files briefly.
        let deadline = Instant::now() + Duration::from_secs(10);
        while let Err(blocked) = fs::rename(&installed.root, &staged.root) {
            if Instant::now() >= deadline {
                return Err(blocked).context("The update could not restore its backup.");
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        fs::rename(&backup, &installed.root).context("The update could not restore its backup.")?;
        return Err(error).context("The previous version was restored.");
    }
    remove_older_backups(&backup);
    Ok(())
}

pub(super) fn wait_until_ready(child: &mut Child, ready: &Path, timeout: Duration) -> Result<()> {
    let deadline = Instant::now() + timeout;
    loop {
        if ready.is_file() {
            return Ok(());
        }
        if let Some(status) = child.try_wait()? {
            bail!("The updated app closed during startup ({status}).");
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("The updated app did not finish starting.");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Keep the newest backup for a manual rollback. Folders holding anything
/// except the sealed application files are never touched.
pub(super) fn remove_older_backups(newest: &Path) {
    for path in siblings(newest.parent(), BACKUP_PREFIX) {
        let backup = Installed { root: path };
        if backup.root != newest && backup.verify(None).is_ok() {
            let _ = fs::remove_dir_all(&backup.root);
        }
    }
}

/// Windows cannot delete a running helper, so the next one cleans up. A helper
/// that is still running keeps its executable and therefore its folder.
pub(super) fn remove_finished_helpers(folder: &Path) {
    for helper in siblings(Some(folder), HELPER_PREFIX) {
        let program = helper.join(if cfg!(windows) {
            "maintain.exe"
        } else {
            "maintain"
        });
        if !program.exists() || fs::remove_file(program).is_ok() {
            let _ = fs::remove_file(helper.join("plan.json"));
            let _ = fs::remove_dir(helper);
        }
    }
}

fn siblings(folder: Option<&Path>, prefix: &str) -> Vec<PathBuf> {
    let entries = folder.and_then(|folder| fs::read_dir(folder).ok());
    entries
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry.file_name().to_string_lossy().starts_with(prefix)
                && entry.file_type().is_ok_and(|kind| kind.is_dir())
        })
        .map(|entry| entry.path())
        .collect()
}

fn uninstall(installed: &Installed, preferences: bool) -> Result<()> {
    trash::delete(&installed.root)
        .context("Could not move the app to the Trash or Recycle Bin.")?;
    if preferences {
        crate::credentials::forget()
            .map_err(|_| anyhow!("Could not remove the saved release credential."))?;
        let path = crate::files::preferences_path();
        if path.exists() && regular(&path)? {
            trash::delete(path).context("Could not move preferences to the Trash.")?;
        }
        let mut data = vec![
            crate::files::data_path(crate::files::WEBVIEW_FOLDER)?,
            crate::files::data_path(crate::files::STARTUP_LOG)?,
        ];
        data.extend(crate::files::legacy_data());
        for path in data {
            if path.exists() {
                trash::delete(path).context("Could not move app data to the Trash.")?;
            }
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(data) = dirs::data_dir() {
        let launcher = data.join("applications/nuvel-studio.desktop");
        let executable = installed.executable();
        if regular(&launcher).unwrap_or(false)
            && fs::read_to_string(&launcher).is_ok_and(|text| {
                text.lines()
                    .any(|line| line == format!("X-Nuvel-Installation={}", executable.display()))
            })
        {
            trash::delete(launcher).context("Could not remove the desktop entry.")?;
        }
    }
    Ok(())
}

pub(super) fn replace(
    current: &Installed,
    candidate: &Installed,
    version: &str,
) -> Result<PathBuf> {
    current.verify(None)?;
    candidate.verify(Some(version))?;
    let backup = current
        .root
        .with_file_name(format!("{BACKUP_PREFIX}{}", Uuid::new_v4().simple()));
    fs::rename(&current.root, &backup).context("Could not back up the installed application.")?;
    if let Err(error) = fs::rename(&candidate.root, &current.root) {
        fs::rename(&backup, &current.root)
            .context("Could not roll back the application folder.")?;
        return Err(error).context("Could not replace the installed application.");
    }
    if let Err(error) = current.verify(Some(version)) {
        fs::rename(&current.root, &candidate.root)?;
        fs::rename(&backup, &current.root)
            .context("Could not roll back the application folder.")?;
        return Err(error);
    }
    Ok(backup)
}
pub(super) fn copy_executable(source: &Path, target: &Path) -> Result<()> {
    fs::copy(source, target)
        .map_err(|error| anyhow!(error).context("Could not prepare the maintenance executable."))?;
    Ok(())
}
