# Moving from Python to Rust

Rust 2.2.0 restores the download behavior of Python 2.1.0. Download engines
remain separate tools; the Rust application does not import Python modules.

## Existing source checkouts

Install stable Rust with the platform build prerequisites, update a clean
`main` checkout with Git, then run `build_windows.bat` on Windows or
`./build_macos.command` on macOS. Old Python source updaters cannot migrate
the checkout automatically; use Git and the Rust builder for this one-time
transition. Builds use a fresh output directory and preserve the previous app.

Current `update.bat` and `update_macos.command` run the Rust source updater.
It accepts a clean `main` checkout from the known project origin, rejects
unfinished Git operations and uses fast-forward merges. Rust starts the
freshly fetched builder, avoiding execution of a shell script that Git just
replaced. `--check` does not fetch or build.

## Existing installed Python apps

Install the Rust app once from a source build. A shipped Python updater
cannot consume `studio-rust-update.json`, the Rust package inventory or the
new macOS executable layout. A version bump alone cannot change that
already installed updater. This change does not publish a legacy-format
bridge release or replace an installed app automatically.

Rust loads existing non-secret preferences from the legacy preferences
location, then writes its separate store. Saved GitHub release credentials
use a different credential-store entry; reconnect if private release access
is needed. Keep the old application until the new copy opens successfully.

## Engines and personal builds

For a local copy, install `yt-dlp`, `gallery-dl` and `ffmpeg`. macOS Finder
launches also search `/opt/homebrew/bin`, `/usr/local/bin`, `/opt/local/bin`
and `~/.local/bin`. `NUVEL_ENGINE_DIR` takes precedence.

For a bundle containing engines, point `NUVEL_ENGINE_DIR` at prepared native
standalone binaries before building. The builders stage these into `bin`
and sign them on macOS before sealing the package. A pip entry-point script
is rejected because copying it does not include its interpreter/environment.
Provide engine binaries with their required runtime dependencies; the stage
command also includes sibling DLLs on Windows. It does not download or
install engines. The distribution review in `legal/AUDIT.md` still applies.

## Verification

`cargo test --locked` covers direct transfers, completed-file preservation,
private cookie staging, quality/codec decisions, APNG frame preservation,
platform mapping, archive permissions and source-update safeguards. FFmpeg
must be installed for conversion tests. Integration tests use a small Rust
fixture engine rather than a Python stub or live media site.

The JavaScript suites test the shared UI and do not require Python. Native
Windows/macOS packaging still requires verification on the corresponding
operating system.
