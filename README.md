# NÜVEL Studio

A desktop downloader for video, audio, and images, built with Rust.

## Get started

Install [Rust](https://rustup.rs/) to build from source. Direct MP4 and image links work out of the box. For media sites and conversion, put `yt-dlp`, `gallery-dl`, and `ffmpeg` on your PATH.

- **Windows** — Run `build_windows.bat`. [Windows setup](README-Windows.md)
- **macOS** — Run `./build_macos.command`. [macOS setup](README-macOS.md)
- **Linux** — Run `./install-linux.sh` with GTK3 and WebKitGTK 4.1 development libraries installed. For a browser window, run `cargo run --locked --release -- --browser`.

These commands build a local copy. Download only media you have permission to save.

[GPL-3.0-only](LICENSE) · [Contributing](CONTRIBUTING.md) · [Release status](legal/AUDIT.md)
