// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::Result;

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn entry() -> keyring::Result<keyring::Entry> {
    keyring::Entry::new("NÜVEL Studio", "github-release-access")
}

pub fn load() -> Result<Option<String>> {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    match entry()?.get_password() {
        Ok(token) => return Ok(Some(token)),
        Err(keyring::Error::NoEntry) => {}
        Err(error) => return Err(error.into()),
    }
    Ok(None)
}

pub fn store(token: &str) -> Result<bool> {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        entry()?.set_password(token)?;
        Ok(true)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = token;
        Ok(false)
    }
}

pub fn forget() -> Result<()> {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}
