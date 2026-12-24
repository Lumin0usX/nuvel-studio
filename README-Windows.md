# NÜVEL Studio on Windows

Double-click `install.bat`. It checks for Rust, the Visual Studio C++ build
tools, the Microsoft Edge WebView2 Runtime, `yt-dlp`, `gallery-dl` and `ffmpeg`,
lists what is missing and asks before installing it with winget. It then builds
the app and creates the **NÜVEL Studio** shortcut in this folder. The C++ build
tools need several gigabytes and administrator approval. Run
`install.bat -Check` to see what is missing without changing anything.

To install the programs yourself, run `build_windows.bat` afterwards. The app
is placed in a new folder under `dist`; keep its `ui` directory and inventory
with it. Use `start.bat` to run from source, or `update.bat` to update a clean
`main` checkout and build again.

To include the media engines in the app, set `NUVEL_ENGINE_DIR` to a directory
of standalone executables before building. Pip launcher scripts are not
portable. See [migration](MIGRATION.md).

Updates and uninstall are available in **Settings** for a packaged copy.
`uninstall.bat` moves the newest local build to the Recycle Bin and keeps your
settings. An update that does not start is replaced by the previous version.
If the app cannot start, it shows the reason and writes `nuvel-startup.log` to
`%LOCALAPPDATA%\NuvelStudio`.
Keep downloaded files outside the application folder. See the
[distribution audit](legal/AUDIT.md) for the status of public binaries.
