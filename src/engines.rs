// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub fn resolve(program: &str) -> OsString {
    let name = if cfg!(windows) {
        format!("{program}.exe")
    } else {
        program.into()
    };
    let executable = std::env::current_exe().ok();
    let root = executable.as_deref().and_then(Path::parent);
    let mut directories = Vec::new();
    if let Some(path) = std::env::var_os("NUVEL_ENGINE_DIR") {
        directories.push(PathBuf::from(path));
    }
    if let Some(root) = root {
        directories.extend([root.join("bin"), root.join("../Resources/bin")]);
    }
    if let Some(path) = std::env::var_os("PATH") {
        directories.extend(std::env::split_paths(&path));
    }
    if cfg!(unix) {
        // Finder/desktop launchers often have a shorter PATH than a terminal.
        directories.extend([
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/usr/local/bin"),
            PathBuf::from("/opt/local/bin"),
        ]);
        if let Some(home) = std::env::var_os("HOME") {
            directories.push(PathBuf::from(home).join(".local/bin"));
        }
    }
    directories
        .into_iter()
        .map(|directory| directory.join(&name))
        .find(|path| path.is_file())
        .and_then(|path| path.canonicalize().ok())
        .map(PathBuf::into_os_string)
        .unwrap_or_else(|| name.into())
}

pub fn stage(destination: &Path) -> io::Result<()> {
    let Some(source) = std::env::var_os("NUVEL_ENGINE_DIR").map(PathBuf::from) else {
        println!("Local build uses installed media engines. Set NUVEL_ENGINE_DIR to a prepared standalone engine bundle to include them.");
        return Ok(());
    };
    stage_from(&source, destination)
}

fn stage_from(source: &Path, destination: &Path) -> io::Result<()> {
    if destination.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "The engine destination already exists.",
        ));
    }
    // Validate the entire input before creating the output. A pip entry-point
    // script is not portable and must never be advertised as a bundled engine.
    let mut selected = Vec::new();
    for program in ["yt-dlp", "gallery-dl", "ffmpeg", "ffprobe"] {
        let name = if cfg!(windows) {
            format!("{program}.exe")
        } else {
            program.into()
        };
        let path = source.join(&name);
        if program == "ffprobe" && !path.exists() {
            continue;
        }
        if !path.symlink_metadata()?.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Use regular standalone engine binaries, not links.",
            ));
        }
        let mut magic = [0; 4];
        std::fs::File::open(&path)?.read_exact(&mut magic)?;
        if !native_binary(magic) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{program} is not a standalone native executable. A pip launcher cannot be copied into a portable app.")));
        }
        selected.push((path, name));
    }
    std::fs::create_dir_all(destination)?;
    for (path, name) in selected {
        let target = destination.join(name);
        std::fs::copy(path, &target)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o755))?;
        }
    }
    // Windows standalone distributions may need sibling runtime libraries.
    if cfg!(windows) {
        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            if entry.file_type()?.is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
            {
                std::fs::copy(entry.path(), destination.join(entry.file_name()))?;
            }
        }
    }
    Ok(())
}

fn native_binary(magic: [u8; 4]) -> bool {
    if cfg!(windows) {
        magic.starts_with(b"MZ")
    } else if cfg!(target_os = "macos") {
        matches!(
            magic,
            [0xcf, 0xfa, 0xed, 0xfe]
                | [0xce, 0xfa, 0xed, 0xfe]
                | [0xfe, 0xed, 0xfa, 0xcf]
                | [0xfe, 0xed, 0xfa, 0xce]
                | [0xca, 0xfe, 0xba, 0xbe]
                | [0xbe, 0xba, 0xfe, 0xca]
                | [0xca, 0xfe, 0xba, 0xbf]
                | [0xbf, 0xba, 0xfe, 0xca]
        )
    } else {
        magic == *b"\x7fELF"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pip_and_shell_launchers_are_not_standalone_binaries() {
        assert!(!native_binary(*b"#!/b"));
        assert!(!native_binary(*b"#!/u"));
        let magic = if cfg!(windows) {
            *b"MZ\0\0"
        } else if cfg!(target_os = "macos") {
            [0xcf, 0xfa, 0xed, 0xfe]
        } else {
            *b"\x7fELF"
        };
        assert!(native_binary(magic));
    }

    #[test]
    fn staging_includes_only_runtime_files_and_rejects_scripts_before_writing() {
        struct Fixture {
            root: PathBuf,
        }
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.root);
            }
        }
        let root = std::env::temp_dir().join(format!(
            "nuvel-engine-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let source = root.join("input");
        std::fs::create_dir(&source).unwrap();
        let _fixture = Fixture { root: root.clone() };
        let suffix = if cfg!(windows) { ".exe" } else { "" };
        let magic = if cfg!(windows) {
            *b"MZ\0\0"
        } else if cfg!(target_os = "macos") {
            [0xcf, 0xfa, 0xed, 0xfe]
        } else {
            *b"\x7fELF"
        };
        for name in ["yt-dlp", "gallery-dl", "ffmpeg"] {
            std::fs::write(source.join(format!("{name}{suffix}")), magic).unwrap();
        }
        std::fs::write(source.join("private-fixture.txt"), b"must not be bundled").unwrap();
        let output = root.join("output");
        stage_from(&source, &output).unwrap();
        assert!(!output.join("private-fixture.txt").exists());
        assert_eq!(std::fs::read_dir(&output).unwrap().count(), 3);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                output
                    .join("ffmpeg")
                    .metadata()
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o755
            );
        }
        std::fs::write(
            source.join(format!("gallery-dl{suffix}")),
            b"#!/usr/bin/python\n",
        )
        .unwrap();
        let rejected = root.join("rejected");
        assert!(stage_from(&source, &rejected).is_err());
        assert!(!rejected.exists());
    }
}
