// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{anyhow, bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

const MARKER: &str = ".nuvel-rust-install.json";
const MAX_PACKAGE_FILES: usize = 16_384;
const MAX_UNPACKED: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Installed {
    pub root: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
struct Inventory {
    schema: u8,
    product: String,
    platform: String,
    version: String,
    files: BTreeSet<String>,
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

    fn marker(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.root.join("Contents/Resources").join(MARKER)
        } else {
            self.root.join(MARKER)
        }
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

    fn inspect(&self) -> Result<Inventory> {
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

    fn verify(&self, version: Option<&str>) -> Result<()> {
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
        Ok(())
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
        let helper = tempfile::Builder::new()
            .prefix("nuvel-maintenance-")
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

fn regular(path: &Path) -> Result<bool> {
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

fn limited_file(path: &Path, max: u64) -> Result<Vec<u8>> {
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

fn valid_relative(path: &str) -> bool {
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

#[derive(Deserialize, Serialize)]
struct Plan {
    installation: PathBuf,
    stage: Option<PathBuf>,
    operation: Operation,
}

#[derive(Deserialize, Serialize)]
enum Operation {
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

fn replace(current: &Installed, candidate: &Installed, version: &str) -> Result<PathBuf> {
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
            let mode = if entry.path() == app.executable() {
                0o755
            } else {
                0o644
            };
            zip.start_file(name, options.unix_permissions(mode))?;
            std::io::copy(&mut File::open(entry.path())?, &mut zip)?;
        }
    }
    zip.finish()?;
    file.persist_noclobber(&destination)?;
    println!("Local ZIP: {}", destination.display());
    Ok(())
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
            let mut buffer = [0; 64 * 1024];
            loop {
                ensure!(!cancel.is_cancelled(), "cancelled");
                let length = entry.read(&mut buffer)?;
                if length == 0 {
                    break;
                }
                file.write_all(&buffer[..length])?;
            }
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

fn copy_executable(source: &Path, target: &Path) -> Result<()> {
    fs::copy(source, target)
        .map_err(|error| anyhow!(error).context("Could not prepare the maintenance executable."))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(path: &Path) -> Installed {
        let app = Installed {
            root: path.to_owned(),
        };
        fs::create_dir_all(app.ui()).unwrap();
        fs::write(app.ui().join("index.html"), "ui").unwrap();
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
            serde_json::from_slice(&fs::read(output.join("studio-rust-update.json")).unwrap())
                .unwrap();
        let asset = &manifest["platforms"][platform()];
        assert_eq!(asset["sha256"].as_str().unwrap().len(), 64);
        let target = dir.path().join("extracted");
        fs::create_dir(&target).unwrap();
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
}
