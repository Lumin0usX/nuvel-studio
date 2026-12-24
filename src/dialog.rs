// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

//! System dialogs for moments when the web interface cannot be used.

const TITLE: &str = "NÜVEL Studio";

#[cfg(windows)]
mod system {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(owner: isize, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    const OK_CANCEL: u32 = 0x1;
    const ICON_ERROR: u32 = 0x10;
    const ICON_WARNING: u32 = 0x30;
    const SET_FOREGROUND: u32 = 0x1_0000;
    const CANCELLED: i32 = 2;

    fn show(owner: isize, message: &str, kind: u32) -> i32 {
        let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<_>>();
        let (message, title) = (wide(message), wide(super::TITLE));
        // SAFETY: both strings are NUL-terminated and outlive this blocking call.
        unsafe {
            MessageBoxW(
                owner,
                message.as_ptr(),
                title.as_ptr(),
                kind | SET_FOREGROUND,
            )
        }
    }

    pub fn confirm(owner: isize, message: &str) -> bool {
        show(owner, message, OK_CANCEL | ICON_WARNING) != CANCELLED
    }

    pub fn error(message: &str) {
        show(0, message, ICON_ERROR);
    }
}

#[cfg(not(windows))]
mod system {
    use std::process::Command;

    // Text is always passed as an argument, never interpolated into a script.
    fn command(message: &str, confirm: bool) -> Command {
        if cfg!(target_os = "macos") {
            let script = if confirm {
                "on run argv\ndisplay dialog (item 2 of argv) with title (item 1 of argv) buttons {\"Cancel\", \"OK\"} default button \"OK\" cancel button \"Cancel\" with icon caution\nend run"
            } else {
                "on run argv\ndisplay alert (item 1 of argv) message (item 2 of argv) as critical\nend run"
            };
            let mut command = Command::new("/usr/bin/osascript");
            command.args(["-e", script, super::TITLE, message]);
            command
        } else {
            let mut command = Command::new("zenity");
            command
                .arg(if confirm { "--question" } else { "--error" })
                .arg("--no-markup")
                .arg(format!("--title={}", super::TITLE))
                .arg(format!("--text={message}"));
            command
        }
    }

    pub fn confirm(_owner: isize, message: &str) -> bool {
        // Without a dialog tool the window must still be able to close.
        command(message, true)
            .status()
            .map_or(true, |status| status.success())
    }

    pub fn error(message: &str) {
        // The same failure is also printed and logged by the caller.
        let _ = command(message, false).status();
    }
}

pub use system::{confirm, error};
