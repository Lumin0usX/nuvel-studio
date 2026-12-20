// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{ensure, Context, Result};
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    ensure!(
        output.status.success(),
        "Git did not complete the operation. The source updater never resets local changes."
    );
    String::from_utf8(output.stdout).context("Git returned invalid text.")
}

pub fn update(root: &Path, check: bool) -> Result<()> {
    let root = root.canonicalize()?;
    ensure!(
        root.join(".git").exists() && root.join("Cargo.toml").is_file(),
        "Choose the NÜVEL Studio Git checkout."
    );
    let origin = git(&root, &["remote", "get-url", "origin"])?;
    let origin = origin
        .trim()
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .to_ascii_lowercase();
    ensure!(
        matches!(
            origin.as_str(),
            "https://github.com/lumin0usx/nuvel-studio"
                | "git@github.com:lumin0usx/nuvel-studio"
                | "ssh://git@github.com/lumin0usx/nuvel-studio"
                | "https://github.com/lumin0usx/ytdl-studio"
                | "git@github.com:lumin0usx/ytdl-studio"
                | "ssh://git@github.com/lumin0usx/ytdl-studio"
        ),
        "The Git remote is not the NÜVEL Studio repository."
    );
    ensure!(
        git(&root, &["branch", "--show-current"])?.trim() == "main",
        "The source updater only updates a main checkout."
    );
    ensure!(
        git(
            &root,
            &["status", "--porcelain", "--untracked-files=normal"]
        )?
        .trim()
        .is_empty(),
        "Local source changes must be committed or moved before updating."
    );
    if !check {
        git(&root, &["fetch", "--no-tags", "origin", "refs/heads/main"])?;
        git(
            &root,
            &[
                "merge",
                "--ff-only",
                "--no-autostash",
                "--no-overwrite-ignore",
                "FETCH_HEAD",
            ],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_updater_accepts_clean_main_and_protects_local_edits() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path();
        git(path, &["init", "-q", "-b", "main"]).unwrap();
        git(path, &["config", "user.name", "Test Fixture"]).unwrap();
        git(path, &["config", "user.email", "fixture@example.invalid"]).unwrap();
        git(path, &["config", "commit.gpgsign", "false"]).unwrap();
        std::fs::write(path.join("Cargo.toml"), "[package]\nname='test'\n").unwrap();
        git(path, &["add", "Cargo.toml"]).unwrap();
        git(path, &["commit", "-qm", "initial"]).unwrap();
        git(
            path,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/Lumin0usX/nuvel-studio.git",
            ],
        )
        .unwrap();
        update(path, true).unwrap();
        let extra = path.join("private-notes.txt");
        std::fs::write(&extra, b"keep").unwrap();
        assert!(update(path, true).is_err());
        assert_eq!(std::fs::read(&extra).unwrap(), b"keep");
    }
}
