// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The resource compiler runs on Windows and is only useful for Windows builds.
    #[cfg(windows)]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        const ICON: &str = "assets/branding/app-icon.ico";
        println!("cargo:rerun-if-changed={ICON}");
        winresource::WindowsResource::new()
            // Resource 1 is also the window icon loaded in main.rs.
            .set_icon_with_id(ICON, "1")
            .set("ProductName", "NÜVEL Studio")
            .set("FileDescription", "NÜVEL Studio")
            .set("LegalCopyright", "Copyright © 2026 Lumin0usX")
            .compile()
            .expect("the Windows icon and version resource could not be compiled");
    }
}
