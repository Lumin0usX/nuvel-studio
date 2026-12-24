# Project structure

The native application, download orchestration, local API, file operations,
updates and translation validation are Rust. `ui/` contains the local browser
interface; `ui/locales/` contains translation data. No project Python runtime
or updater is required.

```text
build.rs              Windows icon and version resource
src/
  main.rs             CLI commands and native window startup
  app.rs              application state, jobs and API dispatch
  web.rs              loopback HTTP, session authentication and allowed assets
  engine/
    mod.rs            download workflow and completed-file preservation
    request.rs        request types and validation
    auth.rs           temporary cookie storage and browser-cookie export
    direct.rs         HTTP redirects, transfer limits and media identification
    external.rs       yt-dlp/gallery-dl arguments and completed-file discovery
    completion.rs     validate reported completed files inside staging
    conversion.rs     FFmpeg inspection, normalization and image conversion
    metadata.rs       metadata retrieval
    process.rs        subprocess lifecycle, bounded output and cancellation
    progress.rs       transfer progress values
    tests.rs          download regression tests
  install/
    mod.rs            package layout, locks and maintenance startup
    inventory.rs      package inventory, path validation and verification
    archive.rs        local ZIPs, manifests and bounded extraction
    maintenance.rs    update replacement, rollback and uninstall
    tests.rs          package and maintenance regression tests
  updates.rs          release discovery and update download state
  source_update.rs    safe Git source update and native builder launch
  files.rs            names, publishing and preferences
  archive.rs          Web Archive lookup for removed X videos
  dialog.rs           system dialogs outside the web interface
  engines.rs          executable discovery and optional engine bundling
  cookies.rs          source-scoped Netscape cookie parsing
  animation.rs        bounded GIF/WebP/TIFF metadata and frame budgets
  png_info.rs         bounded PNG/APNG metadata
  io_limits.rs        bounded, cancellable synchronous copying
  line_reader.rs      bounded asynchronous engine progress lines
  localization.rs     JSON catalog loading and placeholder validation
  diagnostics.rs      actionable errors with a redacted engine cause
  assets.rs           asset verification and packaging
  audit.rs            repository audit
  credentials.rs      platform credential storage
ui/
  locales/            en, th, ja and zh-CN message catalogs
  *.js                rendering, browser state and API calls
  *.css, index.html   presentation
  fonts/, brand/      local assets
tests/
  rust_app.rs         full app integration over loopback
  support/engine.rs   native synthetic media-engine fixture
  *.cjs               browser behavior regression suites
```

`engine` and `install` keep their public entry points at the module root.
Callers should use those entry points; implementation helpers are private or
visible only within their parent module. Keep transport, command execution,
conversion and publishing separate so a failure cannot silently discard
completed media.

Untrusted input has explicit bounds: image transfers, cookie files, subprocess
lines/captured output, archive extraction and animated-image conversion.
Conversion writes into a separate staging directory and verifies known animated
containers before publishing. An unsupported/failed conversion retains its
completed original. Publishing never replaces an existing destination file.

Backend messages are English or Thai catalog entries. `ui/i18n.js` translates
each line; text after the details marker is the redacted engine error and stays
as written. `tests/test_i18n.cjs` fails when a backend message has no entry.

Translation changes belong in all four JSON catalogs. Preserve keys and
placeholders; Rust validates them before startup and package verification.

Run the checks in [CONTRIBUTING.md](CONTRIBUTING.md). The full locked Cargo
build/integration tests and native platform builds remain necessary; isolated
module tests cannot substitute for them. See
[the current verification report](VERIFICATION.md).
