# NÜVEL Studio

A desktop downloader for video, audio, and images, built with Rust.

## Get started

On macOS and Linux, install [Rust](https://rustup.rs/) first. Direct image links, including extensionless links, use the Rust downloader. For media sites and conversion, install `yt-dlp`, `gallery-dl`, and `ffmpeg`. macOS video downloads use FFmpeg to prepare QuickTime-compatible H.264/AAC MP4.

- **Windows** — Double-click `install.bat`. It asks before installing anything that is missing, builds the app and creates a shortcut. [Windows setup](README-Windows.md)
- **macOS** — Run `./build_macos.command`. [macOS setup](README-macOS.md)
- **Linux** — Run `./install-linux.sh` with GTK3 and WebKitGTK 4.1 development libraries installed. For a browser window, run `cargo run --locked --release -- --browser`.

These commands build a local copy. Download only media you have permission to save.

To include engines in a portable copy, set `NUVEL_ENGINE_DIR` to a prepared directory of standalone `yt-dlp`, `gallery-dl` and `ffmpeg` binaries for the current platform, then build. Pip launcher scripts are not standalone binaries. Unix update ZIPs preserve executable permissions. macOS also searches standard Homebrew/MacPorts locations when launched from Finder.

Existing Python checkouts and installed Python apps need a one-time Rust installation. Install Rust, update a clean source checkout with Git, then run the native builder. The application and current updater are Rust; third-party engines may contain their own Python runtime. See [migration details](MIGRATION.md).

[GPL-3.0-only](LICENSE) · [Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Verification](VERIFICATION.md) · [Release status](legal/AUDIT.md)

## Interface languages

Translations live in `ui/locales/en.json`, `th.json`, `ja.json` and `zh-CN.json`.
Rust loads and validates these catalogs, then sends only the selected language
and source-message aliases through the authenticated `translations` API.
JavaScript displays the text and caches each requested language. All assets
are bundled locally, so language switching works without internet access.
