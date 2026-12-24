// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::inventory::{limited_file, regular};
use super::{bundle_name, validate_candidate, Installed};
use anyhow::{anyhow, bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use uuid::Uuid;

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
            validate_candidate(&staged.root, &version)?;
            let backup = replace(&installed, &staged, &version)?;
            drop(lock);
            if let Err(error) = Command::new(installed.executable())
                .current_dir(&installed.root)
                .spawn()
            {
                let rollback_lock = installed.lock_running()?;
                fs::rename(&installed.root, &staged.root)?;
                fs::rename(&backup, &installed.root)
                    .context("The update could not restore its backup.")?;
                drop(rollback_lock);
                return Err(error).context("Could not restart the updated app.");
            }
            let _ = fs::remove_dir(&stage);
        }
    }
    #[cfg(unix)]
    if let Some(helper) = plan_path.parent().filter(|path| {
        path.file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("nuvel-maintenance-"))
    }) {
        let _ = fs::remove_file(plan_path);
        let _ = fs::remove_file(helper.join("maintain"));
        let _ = fs::remove_dir(helper);
    }
    Ok(())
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
        for name in [crate::files::WEBVIEW_FOLDER, crate::files::STARTUP_LOG] {
            let path = crate::files::data_path(name)?;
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
        .with_file_name(format!(".nuvel-backup-{}", Uuid::new_v4().simple()));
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
