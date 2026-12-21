# Recheck and refactor — 2026-12-21

Status: confirmed problems below were fixed locally and the two large backend
modules were split by responsibility. **This is not a certification of zero
bugs or vulnerabilities. The complete application has not yet compiled in
this environment because its locked dependencies cannot be fetched.**

## Findings and fixes

| Finding | Change |
| --- | --- |
| Completed video/audio could be discarded when an external engine failed or a job was cancelled before publishing. Extension-based scanning could also include unfinished FFmpeg outputs. | Preserve only files reported by completion markers, validate regular files inside staging, exclude unreported intermediates, avoid X archive fallback when media already completed, and preserve originals after conversion failure. Drain buffered completion markers briefly after cancellation. Publishing remains non-overwriting. |
| External-engine progress used unbounded lines; version/catalog capture used unbounded output. | Bound progress lines to 64 KiB, metadata lines/captured catalogs to 4 MiB, retain at most 8 KiB of redacted diagnostics, terminate failed/cancelled process groups and bound diagnostic draining. |
| Gallery completion output could remain buffered until exit, and engine text encoding could differ on Windows. | Configure gallery-dl stdout as line-buffered UTF-8 and request UTF-8 from yt-dlp, so completion receipts and progress arrive before cancellation and filenames decode consistently. |
| Private engine-cookie copying could exceed the direct-cookie parser's limit. | Reuse bounded copying with a 4 MiB ceiling; create Unix copies with mode 0600 inside private temporary directories. |
| Cancellation during update verification could still leave an installable ready result. | Check cancellation after verification and again under the state lock before publishing readiness; show cancellation throughout verification. |
| ZIP extraction relied on declared sizes for its overall budget. | Independently bound each copy to its declared size, require an exact size match and check cancellation between blocks; retain existing path/type/collision and total-size checks. |
| Animated-image conversion could consume too many frames or silently lose animation/pages. | Read bounded PNG/GIF/WebP/TIFF metadata; cap image decoding, frames and total output pixels; use a 180-second image conversion deadline; preserve loops and verify output frame/loop metadata for known animations. Refuse multi-page TIFF resizing and retain its original. |
| Reserved Windows names could lose a direct media file's extension. | Preserve the extension after sanitizing the name, including metadata previews. |
| Relative engine-directory paths could prevent yt-dlp from locating FFmpeg. | Canonicalize discovered executable paths before passing them to engines. |

No project dependency was added for these changes. No Python source or runtime
was introduced.

## Refactor

- `src/engine.rs` became `src/engine/`, separating requests, cookie handling,
  HTTP transport, external engines, subprocess lifecycle, conversion, metadata,
  progress and regression tests.
- `src/install.rs` became `src/install/`, separating inventory verification,
  archives/manifests, maintenance/rollback and regression tests.
- Their public module entry points remain stable. Helpers use parent-scoped
  visibility. Bounded copying/line reading and animation metadata are reusable
  Rust modules rather than duplicated logic inside the workflow.
- Function inventory comparison found no missing functions after extraction:
  installation 34 before/34 after; engine 44 before/56 after including new
  subprocess helpers/tests. This is a structural check, not a type/build check.

See [ARCHITECTURE.md](ARCHITECTURE.md) for ownership and entry points.
Final-file markers follow the documented
[yt-dlp after-move filepath](https://github.com/yt-dlp/yt-dlp#output-template)
and [gallery-dl Print option](https://gdl-org.github.io/docs/options.html).

## Verification

Passed locally:

- 25 tests using the exact source modules for cookies, PNG metadata, animation,
  bounded copying/lines, engine staging, localization, diagnostics and process
  execution and completed-file scope. Process tests cover oversized unterminated output, total capture
  limits, redacted failures, cancellation and conversion timeout.
- Clippy with warnings denied for those source modules in the same isolated
  harness. Unused production-only subprocess entry points are allowed only in
  the harness, where their callers are absent. Cached third-party crates emit
  deprecation warnings; full-project Clippy remains unrun.
- Eight Node suites, including update cancellation during verification.
- The native Rust fixture-engine program compiles; no Python fixture is used.
- Formatting, fixture formatting, `git diff --check` and macOS shell syntax.
- Dependency advisory scan: 405 lockfile entries, zero matching vulnerabilities
  and zero informational warnings against all 127 RustSec records for locked
  package names in the pinned database snapshot below. Yanked versions were
  **not** checked.

The isolated Rust harness used cached older test dependencies, including
Tokio 1.36.0 with `tokio_unstable` solely to expose its process-group API,
plus local temporary dependency patches. Product manifests/lockfiles were not
changed to these versions. These results do **not** validate the application's
actual locked dependency graph. Harness, logs and audit JSON are stored under
`/private/tmp/nuvel-recheck-refactor/` on this machine.

The full Cargo project remains blocked: `cargo test --locked --offline`
reports missing `axum`; online fetching cannot resolve `index.crates.io`.
Therefore full-project Clippy, Rust integration tests, asset CLI, native desktop
builds and packaging are **not passed**. Added integration coverage for partial
video/audio preservation is pending that full run. No new live-site or real
browser-cookie tests were performed. New GIF/WebP conversion behavior has not
been exercised with a real FFmpeg binary in this recheck; failure or metadata
mismatch retains the original.

Run the full checks in [CONTRIBUTING.md](CONTRIBUTING.md) and inspect native
Windows/macOS/Linux behavior before treating the refactor as release-ready.

## Advisory provenance

Database: [RustSec advisory-db snapshot](https://github.com/RustSec/advisory-db/tree/6fe4086e32f60eab01f048dee05c271c9b681994),
commit time 2026-12-20T22:22:42Z. The complete non-truncated tree was filtered
by every locked package name and all matching advisory documents were fetched
at that immutable commit, then checked with:

```sh
cargo audit --db /private/tmp/nuvel-recheck-refactor/advisory-db \
  --no-fetch --no-yanked --file Cargo.lock --json
```

This covers published RustSec advisories in that snapshot, not undisclosed
issues, all possible dependency behavior, yanked status, external media-engine
versions or a complete application penetration test. See
[RustSec](https://rustsec.org/) and [cargo-audit documentation](https://github.com/rustsec/rustsec/blob/main/cargo-audit/README.md).
