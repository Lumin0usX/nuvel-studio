# Verification

Results for the Rust application, version 2.2.0, checked on 2026-12-24 on
Windows 11 x64 with Rust 1.99, yt-dlp 2026.10.26 and FFmpeg 9.0. Reports about
the Python version and the first Rust rewrite are in the Git history.

## Repeatable checks

[CONTRIBUTING.md](CONTRIBUTING.md) lists the commands.

| Check | Result |
| --- | --- |
| `cargo fmt --check`, Clippy with warnings denied | Pass, with and without `desktop` |
| `cargo test --features desktop` | 53 unit and 9 integration tests pass |
| `tests/*.cjs` | 8 suites pass |
| `--check-assets` on the release build | Pass |
| `cargo audit` | No known vulnerabilities in 406 dependencies |
| `cargo check` for Linux x64 (without `desktop`) and macOS ARM64 (with `desktop`) | Pass; type check only |

## Checked by hand or with local scripts on Windows

- The Rust and Python 2.1.0 versions downloaded from the same local test site.
  File names, titles, playlists and error cases matched.
- Real downloads: a Wikimedia Commons image page and video, and Internet
  Archive audio converted to MP3. A missing X post and an unsupported link gave
  the expected messages.
- Desktop window: a second copy is refused with a message, closing during a
  download asks first, and a cancelled download leaves no files.
- Update: a working version is kept. A version that fails to start is replaced
  by the previous one, which opens again.
- `install.bat`, the shortcut and `uninstall.bat` in a folder with a Thai name.
- The interface at 360 px wide has no horizontal scrolling or console errors.

## Not checked

- Running the app on macOS or Linux, and the Linux `desktop` build.
- Installing missing tools with WinGet; the test computer already had them.
- Downloads that need a signed-in account or browser cookies.
- Choosing a folder by hand in the native folder dialog.
- GitHub Actions; workflows were disabled when these checks ran.
