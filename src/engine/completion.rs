// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use std::path::{Path, PathBuf};

pub(super) fn completed_media(reported: &[PathBuf], work: &Path) -> Vec<PathBuf> {
    let Ok(root) = work.canonicalize() else {
        return Vec::new();
    };
    let mut media = reported
        .iter()
        .filter_map(|path| {
            if !path
                .symlink_metadata()
                .is_ok_and(|metadata| metadata.file_type().is_file())
            {
                return None;
            }
            let path = path.canonicalize().ok()?;
            path.starts_with(&root).then_some(path)
        })
        .collect::<Vec<_>>();
    media.sort();
    media.dedup();
    media
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn only_reported_regular_files_inside_staging_can_be_preserved() {
        let root = std::env::temp_dir().join(format!(
            "nuvel-completion-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let _fixture = Fixture(root.clone());
        let work = root.join("media");
        std::fs::create_dir(&work).unwrap();
        let finished = work.join("finished.mp4");
        let unreported = work.join("unfinished.temp.mp4");
        let outside = root.join("outside.mp4");
        for path in [&finished, &unreported, &outside] {
            std::fs::write(path, b"fixture").unwrap();
        }
        let reported = vec![
            finished.clone(),
            finished.clone(),
            outside,
            work.clone(),
            work.join("missing.mp4"),
        ];
        #[cfg(unix)]
        let reported = {
            let mut reported = reported;
            let linked = work.join("linked.mp4");
            std::os::unix::fs::symlink(&finished, &linked).unwrap();
            reported.push(linked);
            reported
        };
        assert_eq!(
            completed_media(&reported, &work),
            vec![finished.canonicalize().unwrap()]
        );
    }
}
