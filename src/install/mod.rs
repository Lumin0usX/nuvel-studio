// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

//! Packaged installation layout and lifecycle.
mod archive;
mod inventory;
mod maintenance;
#[cfg(test)]
mod tests;

use anyhow::{ensure, Context, Result};
pub use archive::{archive, extract, make_update_manifest, validate_candidate};
use inventory::regular;
pub use inventory::{seal, verify_current};
pub use maintenance::apply;
use maintenance::{copy_executable, Operation, Plan};
use std::fs::{File, OpenOptions};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const MARKER: &str = ".nuvel-rust-install.json";
/// Names the file a newly installed version creates once its interface works.
pub const STARTUP_READY: &str = "NUVEL_STARTUP_READY";
const MAX_PACKAGE_FILES: usize = 16_384;
const MAX_UNPACKED: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Installed {
    pub root: PathBuf,
}

pub fn platform() -> String {
    let architecture = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{}-{architecture}", std::env::consts::OS)
}

pub fn bundle_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "NÜVEL Studio.app"
    } else {
        "NÜVEL Studio"
    }
}

impl Installed {
    pub fn current() -> Option<Self> {
        let executable = std::env::current_exe().ok()?.canonicalize().ok()?;
        let mut root = executable.parent()?;
        if cfg!(target_os = "macos") {
            root = root.parent()?.parent()?;
        }
        let installed = Self {
            root: root.to_owned(),
        };
        installed.inspect().ok()?;
        (installed.executable() == executable).then_some(installed)
    }

    pub fn executable(&self) -> PathBuf {
        self.root.join(if cfg!(target_os = "macos") {
            "Contents/MacOS/nuvel-studio"
        } else if cfg!(windows) {
            "NÜVEL Studio.exe"
        } else {
            "nuvel-studio"
        })
    }

    pub fn ui(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.root.join("Contents/Resources/ui")
        } else {
            self.root.join("ui")
        }
    }

    fn lock_file(&self) -> Result<File> {
        let parent = self
            .root
            .parent()
            .context("The app must have a parent directory.")?;
        let name = self
            .root
            .file_name()
            .context("Invalid installation folder.")?
            .to_string_lossy();
        let path = parent.join(format!(".{name}.nuvel.lock"));
        if path.exists() {
            ensure!(regular(&path)?, "Invalid installation lock.");
        }
        Ok(OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?)
    }

    pub fn lock_running(&self) -> Result<File> {
        let lock = self.lock_file()?;
        lock.try_lock()
            .context("Another copy of NÜVEL Studio is using this installation.")?;
        Ok(lock)
    }

    pub fn start_uninstall(&self, preferences: bool) -> Result<()> {
        self.verify(None)?;
        self.launch_helper(Operation::Uninstall { preferences }, None)
    }

    pub fn start_update(
        &self,
        candidate: PathBuf,
        version: String,
        staging: tempfile::TempDir,
    ) -> Result<()> {
        let installation = Self {
            root: candidate.clone(),
        };
        self.verify(None)?;
        installation.verify(Some(&version))?;
        ensure!(
            candidate.starts_with(staging.path()),
            "Invalid update staging folder."
        );
        let stage_path = staging.path().to_owned();
        self.launch_helper(Operation::Update { candidate, version }, Some(stage_path))?;
        let _ = staging.keep();
        Ok(())
    }

    fn launch_helper(&self, operation: Operation, stage: Option<PathBuf>) -> Result<()> {
        maintenance::remove_finished_helpers(&std::env::temp_dir());
        let helper = tempfile::Builder::new()
            .prefix(maintenance::HELPER_PREFIX)
            .tempdir()?;
        let program = helper.path().join(if cfg!(windows) {
            "maintain.exe"
        } else {
            "maintain"
        });
        copy_executable(&self.executable(), &program)?;
        let plan = helper.path().join("plan.json");
        let data = Plan {
            installation: self.root.clone(),
            stage,
            operation,
        };
        serde_json::to_writer(File::create_new(&plan)?, &data)?;
        let mut command = Command::new(program);
        command
            .arg("--apply-maintenance")
            .arg(plan)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0000_0008); // DETACHED_PROCESS
        }
        command
            .spawn()
            .context("Could not start the maintenance helper.")?;
        let _ = helper.keep();
        Ok(())
    }
}
