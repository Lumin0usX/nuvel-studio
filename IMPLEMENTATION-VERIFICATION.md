# Rust rewrite regression fixes — verification

Implemented on `fix/rust-rewrite-regressions`, based on upstream
`927de5013d0b906b29077a034326ff67f2edf6fe`. Application version: 2.2.0.

## Changes

1. Use Rust/native scripts for the current updater and builders, without a
   Python compatibility handoff. Legacy Python users migrate once using Git
   and the Rust builder. Reject unfinished Git operations and let Rust start
   the freshly fetched builder instead of resuming a replaced shell script.
2. Publish completed media after failure/cancellation, retain originals
   after conversion errors, preserve staging if publishing fails, and report
   the saved count separately in the localized UI.
3. Keep engine cookie copies in private OS temporary directories. Direct
   transfers load Netscape cookies in memory and restrict redirect headers to
   the selected source scope. Opt-in browser extraction uses gallery-dl's
   domain-filtered noop export into private temporary storage.
4. Restore the 256 MiB direct-image ceiling, checking both advertised size and
   bytes received, and restrict gallery selection to supported image types.
5. Inspect actual video codecs and prepare H.264/yuv420p + AAC LC/faststart
   MP4 on macOS, retaining compatible streams without re-encoding. Preserve
   completed originals if conversion fails.
6. Select APNG output explicitly, preserve frame/loop metadata, constrain
   decoding/animation size and use a separate conversion directory to avoid
   overwriting inputs named `converted.mp4` or `resized-0.png`.
7. Restore extensionless image probing and HEIF recognition using magic bytes.
8. Correct the 9GAG extractor mapping, restore four-group random names,
   normalize custom names, preserve executable bits in update archives,
   stage explicitly provided standalone engines and search common macOS tool
   locations from Finder. Restore actionable diagnostics without echoing raw
   upstream output.
9. Move translations into four JSON catalogs. Rust loads and validates keys
   and placeholders, serves the selected locale through the authenticated
   API, and checks catalogs during asset/package verification. The browser
   caches requested catalogs and preserves the active language on failed or
   obsolete requests; progress polling does not retransmit translations.

## Passed locally on macOS

- Seven Rust tests compiled directly with `rustc --test`: cookie scope and
  validation (2), PNG/APNG metadata and bounds (2), redacted diagnostic hints
  (1), native-engine detection and staging (2). These do not require the
  missing Cargo dependencies.
- Seven Node suites: appearance, fonts, i18n, platform
  directory, snapshot polling, theme and workspace.
- The native Rust fixture-engine program compiles.
- Direct Clippy checks with warnings denied pass for the four standalone
  modules and the fixture-engine program. This is not full-project Clippy.
- `cargo fmt --check`, fixture `rustfmt --check`, `git diff --check` and bash
  syntax checks for the modified macOS scripts.
- The revised FFmpeg APNG command completes on a synthetic two-frame fixture
  and retains two frames at 640×356 with the original loop setting.
- The exact Rust localization module compiles and its four tests pass in an
  isolated offline Cargo harness using cached `anyhow` 1.0.79 and `serde_json`
  1.0.113. The browser translation tests also pass using payloads emitted by
  this Rust module. This does not validate the full application's locked
  dependency set or its HTTP integration tests.

## Blocked / not run

- Full `cargo test --locked` cannot fetch `axum`: this environment cannot
  resolve `index.crates.io`. Offline mode also fails because `axum` is absent
  from the local cache. The application and new async integration tests have
  therefore **not been compiled or executed as a complete Cargo project**.
- Full Clippy, asset-verification CLI, native desktop build and Windows/native
  packaging checks have not run. Do not infer they passed from the standalone
  module tests.
- No live-site downloads, real browser-cookie extraction, release publication
  or GitHub write was performed. The subsequent dependency scan and backend
  refactor are documented in [RECHECK-REFACTOR.md](RECHECK-REFACTOR.md); that
  report also records the continuing full-build blocker and expanded tests.

Once dependency access is available, run the checks in `CONTRIBUTING.md`,
including `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked`, `cargo run --locked -- --check-assets` and native
desktop builds on each target system. Conversion tests require FFmpeg; CI
installs it. Integration tests compile a native Rust fixture engine and cover
partial albums, cancellation, resize failure, cookie staging and redirect
scope without contacting a media site.

## Migration and packaging limits

Shipped Python applications still require a one-time Rust installation;
their installed updater cannot read the new package layout or manifest.
Legacy source checkouts also require a manual Git update and Rust build for
the one-time transition. See `MIGRATION.md`.

Portable builds require a prepared bundle of standalone third-party engine
binaries for the target platform. No binaries were downloaded or generated
for redistribution here. Pip entry-point scripts are rejected by staging.
