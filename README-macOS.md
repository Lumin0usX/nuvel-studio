# NÜVEL Studio on macOS

Install stable Rust and the Xcode command-line tools. For site extraction and
conversions, install `yt-dlp`, `gallery-dl` and `ffmpeg` separately. The app
looks in `NUVEL_ENGINE_DIR`, within its bundle, on `PATH` and in standard
Homebrew/MacPorts directories, including when launched from Finder.
Set `NUVEL_ENGINE_DIR` to prepared standalone binaries before building to
include the engines. Pip launcher scripts are rejected. See [migration](MIGRATION.md).

Run `./build_macos.command` to create an ad-hoc signed personal copy under
`dist`. Open **NÜVEL Studio.app**, which uses WKWebView in its own window.
Run `./start_macos.command` from a source checkout, or
`./update_macos.command` to fast-forward a clean `main` checkout and build.

Use **Settings** for updates and to move an installed copy to the Trash.
An ad-hoc local build does not provide notarized distribution. See the
[distribution audit](legal/AUDIT.md) for the current publication controls.
