# NÜVEL Studio on Windows

Install stable Rust with the MSVC build prerequisites and make sure the
Microsoft Edge WebView2 Runtime is present. Install `yt-dlp`, `gallery-dl` and
`ffmpeg` separately for site extraction and conversions, or set
`NUVEL_ENGINE_DIR` to the directory that contains their executables.
When building, that directory must contain standalone binaries to include
them in the app. Pip launcher scripts are not portable. See [migration](MIGRATION.md).

Run `build_windows.bat` for a personal local build. Open **NÜVEL Studio.exe**
inside the generated folder under `dist` and keep its `ui` directory and
inventory with it. The app uses WebView2 in its own desktop window. Use
`start.bat` to run from source, or `update.bat` to update a clean `main`
checkout and build again.

Updates and uninstall are available in **Settings** for a packaged copy.
Keep downloaded files outside the application folder. See the
[distribution audit](legal/AUDIT.md) for the status of public binaries.
