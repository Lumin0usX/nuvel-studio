# NÜVEL Studio — public source and binary readiness audit

> Licensing update — 2026-11-01: the owner selected **GPL-3.0-only** for
> eligible original code, Copyright © 2026 Lumin0usX. Earlier Proprietary or
> decision-pending statements below are historical observations, not the current
> license grant. See [COPYRIGHT](../COPYRIGHT), [license decision](LICENSE-RECOMMENDATION.md),
> [brand notice](../BRAND-NOTICE.md) and [third-party notices](../THIRD_PARTY_NOTICES.md).
> Local Strategy B history remediation is complete; the current sprite uses
> Feather 4.29.2 under MIT. Earlier unknown-sprite and no-local-rewrite statements
> are superseded. No remote update or publication is implied. Public Windows and
> macOS binary releases remain **BLOCKED**. This license change does not clear
> dependencies, assets or packages for distribution, or validate pending code.

Audit period: 2026-10-31–2026-11-01 (Asia/Bangkok) · Baseline: `edc6736` · Host: macOS ARM64 / Python 3.15.0.
The working tree was clean at the start. `9133cb5` is an ancestor of HEAD.
No applicable AGENTS.md was found. This report supersedes the earlier freeware
objective; that historical audit remains available in Git.

**Latest source-publication decision (2026-11-01): BLOCKED.** Original owned
code remains **GPL-3.0-only**, Copyright © 2026 Lumin0usX. Sprite origin/terms and
historical platform-art rights remain unresolved. The owner accepts the existing
Git email/development-path disclosure and confirms the kit's ChatGPT Image
Generation origin; those earlier unknown/approval findings are superseded.
No rewrite or publication has occurred. See [targeted follow-up](#targeted-asset-remediation--2026-11-01)
and [approval plan](RELEASING.md#source-publication-remediation-plan--approval-required).
Public Windows/macOS binaries remain **BLOCKED**. The earlier license
[implementation record](#gpl-30-only-owner-decision--2026-11-01), [COPYRIGHT](../COPYRIGHT)
and [brand notice](../BRAND-NOTICE.md) remain applicable. Earlier dated sections retain their
historical test/licensing state; their “Proprietary/decision pending”, unknown
kit-origin and pending email/path decisions are superseded by the later owner
decisions, not by binary clearance.

## 1. Executive summary

**Public Source Repository: BLOCKED. Public Binary Release: BLOCKED.**
Confirmed ZIP/security defects were fixed locally and tested. The project is
now GPL-3.0-only for covered original source. The initial Proprietary LICENSE
had SHA-256
`9e80bd293ea89303389a11b6642a2ffd5dc2fe4144944a8c37c37e068c3b0f5b`.
The owner license decision is implemented; source/asset provenance and public
history review remain. See the [adopted decision](LICENSE-RECOMMENDATION.md).

Existing Mac FFmpeg executables are GPL, not the required LGPL. No reviewed
replacement exists here for either OS. Corresponding-source/native dependency
closure, Windows execution and native acceptance remain blocked. No new app was
accepted, no installed app replaced, and no commit, push, tag, upload, publication
or visibility change was performed in this audit. No tests/self-tests were disabled.

### Verified architecture and inventory

| Area | Actual implementation |
| --- | --- |
| Desktop | Python + pywebview; WebKit/PyObjC on Mac, Edge WebView2/.NET on Windows; optional legacy Tk via --classic |
| Frontend | Local HTML/CSS and five project JS modules plus generated font catalog; no React/Electron/npm project |
| Packages | pip requirements with version ranges; no complete cross-platform version/hash lock; PyInstaller native builders |
| Engines | yt-dlp Python API in GUI; gallery-dl external frozen CLI; FFmpeg external executable; EJS scripts with external JS runtime requirements |
| Native content | Python framework/extensions, Pillow/curl/SSL libraries, WebView2/.NET DLLs, OS framework references |
| Build/release | Native Windows/Mac scripts, transactional install/rollback, in-app updater, manual gh-based publisher; edited CI now validates only |
| Third-party assets | 16 offline font families with OFL/hash catalog; owner-supplied NÜVEL branding; platform artwork remains in old history/packages |

[Inventory](DEPENDENCIES.md) and [machine-readable records](dependency-inventory.json)
cover 34 installed distributions, observed module/package metadata in the old Mac
app, and 19 configured FFmpeg external libraries with unresolved exact versions/
licenses. The local app scan records 150 native files and 27 notice-named files.
Counts or wrapper licenses do not establish completeness. Windows standalone
artifacts were not present. Static declared-version evidence additionally identifies
mutagen 1.48.1, PyInstaller 6.22.3 and gallery CLI 1.32.19. The copied gallery
source/BUILD.txt also says 1.32.19, distinct from environment 1.32.17. Version
declarations do not establish unmodified source or complete correspondence. Mac package metadata verifies some versions (yt-dlp
2026.10.26, certifi 2026.10.19, pywebview 6.2.1, Pillow 13.0.0, curl-cffi 0.16.3,
websockets 17.2, EJS 0.8.0); do not substitute environment versions for others.

## 2. Findings

Severity describes release/operational risk, not a CVSS score or legal verdict.

| ID | Severity | Finding / disposition |
| --- | --- | --- |
| C0 | CRITICAL | No newly confirmed critical exploit or owner credential leak. This is not a clean vulnerability-database result. |
| H1 | HIGH | LGPL objective unmet: actual Mac files enable GPL; Windows binary/source/provenance absent. BLOCKED. |
| H2 | HIGH | GUI PYZ contains mutagen GPL-2.0-or-later and PyInstaller build-utility modules. Full source/notices not established; main original-code license is now GPL-3.0-only, which does not supply those materials. Build utilities excluded for future candidates; new binary unverified. |
| H3 | HIGH | Frozen gallery CLI source closure, GPLv2-only/dependency compatibility, Python/native libraries and Microsoft DLL redistribution terms incomplete. BLOCKED. |
| H4 | HIGH | Native startup/codec/CLI checks fail in this launch context; no accepted new package or Windows native test. BLOCKED. |
| H5 | HIGH | Complete online vulnerability assessment and reproducible dependency/artifact provenance unavailable. Current FFmpeg 7.1 build/backports cannot be cleared by its version banner. BLOCKED. |
| M1 | MEDIUM | Confirmed extraction into an existing directory could follow a pre-existing child symlink and write outside it. FIXED: fresh private destination required before extraction. |
| M2 | MEDIUM | Confirmed ditto UTF-8 filename bytes lacked the ZIP UTF-8 flag; Python decoded NÜVEL/Thai incorrectly. FIXED for newly created archives, preserving contents/signatures. Old archives not modified. |
| M3 | MEDIUM | Native extraction previously lacked an explicit local/central filename agreement check. HARDENED: zipfile validates each local header before native extraction. |
| M4 | MEDIUM | Raw engine diagnostics could expose signed URL queries/userinfo or authentication fields. FIXED for covered formats with redaction and no engine debug output; arbitrary upstream formats remain a limitation. |
| M5 | MEDIUM | Direct-image browser/file jars could supply unrelated sites' cookies on redirects. FIXED for direct-image HTTP by source-scope filtering and strict host-only behavior. yt-dlp/gallery extractor/account scope still needs separate review. |
| M6 | MEDIUM | gallery-dl default SQLite cache can persist extractor results. FIXED: memory-only cache, explicit netrc false; real parser/SQLite regression passed. No existing user cache deleted. |
| M8 | MEDIUM | urllib owned HTTP paths did not explicitly use the bundled CA store; inspected OpenSSL defaults pointed to Homebrew. FIXED: updater/direct-image HTTPS use certifi (or explicit trust overrides), keeping certificate/hostname checks enabled. Clean-machine end-to-end validation remains BLOCKED. |
| M7 | MEDIUM | Resizing/format conversion can lose copyright/attribution metadata. Default original-image bytes preserved; comprehensive EXIF/XMP/IPTC and A/V rights metadata handling still OPEN. |
| L1 | LOW | Actions use mutable major tags and dependencies lack complete hash locks. Full action SHAs could not be retrieved for verification; none invented. Pin/review before release. |
| L2 | LOW | Author identifiers and local paths remain in history; previous platform artwork and brand provenance need owner review before public visibility. No history rewrite performed. |
| I1 | INFORMATIONAL | Public-repo updater unnecessarily required a token. FIXED: anonymous public API checks allowed; private authorization, fixed-host credentials and redirects remain guarded. Visibility unchanged. |
| I2 | INFORMATIONAL | No first-party analytics/telemetry endpoint found in reviewed application code. This does not certify OS/WebView/upstream behavior or every extractor. |

## 3. Changes made

| Files | Purpose |
| --- | --- |
| macos_distribution.py | Set both ZIP header UTF-8 bits only on newly produced, validated ditto archives; preserve compressed bytes/resource forks/symlink metadata and verify CRC. Never reinterpret untrusted updates. |
| update_installer.py | Reject existing extraction destinations; create a private fresh directory; check local/central filenames before native extraction. Existing traversal/canonical-alias/link/device protections remain. |
| diagnostics.py (new), download_engine.py, glass_app.py, image_download.py, legacy_tk.py | Redact common auth fields, cookie parse dumps, userinfo/query/fragment and token formats; suppress upstream debug; sanitize returned/captured engine errors. |
| image_download.py | Scope direct-image cookies to the source; keep supplied jars unchanged; memory-only gallery cache and explicit netrc false. No browser is read without explicit cookie selection. |
| ffmpeg_distribution.py | Reject declared GPL/unknown non-system library licenses even with an LGPL banner, using a conservative LGPL2 policy. Hash/source checks and real codecs remain mandatory. Allowed identifiers do not prove correspondence. |
| build_macos.py, build_windows.py | Exclude unintentionally collected PyInstaller build utilities and yt-dlp build-support modules; keep bootloader/runtime hooks and native checks. Exclusion needs new artifact verification. |
| secure_http.py (new), release_client.py, image_download.py | Use the packaged CA bundle for owned HTTPS paths; retain explicit SSL_CERT_FILE/SSL_CERT_DIR trust configuration and fail closed on invalid files. No TLS verification disabled. |
| app_updates.py | Permit public anonymous checks without storing a token; preserve private-repo auth and existing transactional installation checks. |
| requirements.txt | Require certifi >=2026.10.19 for current trust-store compatibility. Environment was not silently upgraded; its .18 is the upstream security-fix version. |
| tests/test_app_updates.py, test_macos_distribution.py, test_image_download.py, test_ffmpeg_distribution.py, test_windows_build.py; new test_diagnostics.py, test_artifact_audit.py and test_secure_http.py | Regressions for security, Unicode/signature-sensitive layout, auth/cache, anonymous updates and packaging exclusions. |
| .github/workflows/release.yml | Remove tag-triggered build and all binary uploads/publication/write token; retain manual candidate checks, native gates, secret scan and strict vulnerability audit. |
| .github/workflows/tests.yml (new) | Native Windows/macOS Python 3.12 + Node 22 source tests, Tk availability, secret and strict dependency checks; no publication. Not run remotely here. |
| artifact_audit.py (new) | Inspect local PYZ, copied metadata, native hashes/linkage, notices, signatures and FFmpeg copies without launching the application. Build/audit tool only; engine execution is opt-in, GUI is never launched by this tool. |
| README.md, README-macOS.md, README-Windows.md, THIRD_PARTY_NOTICES.md, BUILD-VERIFICATION.md | Correct readiness/publication instructions and preserve actual/historical verification boundaries. |
| CONTRIBUTING.md, SECURITY.md; legal/DEPENDENCIES.md, dependency-inventory.json, LICENSE-RECOMMENDATION.md, RELEASING.md; FFMPEG-LGPL.md and historical freeware draft | Scope contribution/security/licensing/release responsibilities and unresolved obligations without changing LICENSE. |

No UI redesign, stack replacement, extractor removal or change to default
best-source selection. Offline fonts/branding resources remain. No actual
browser/account/cookie database was used for tests; privacy tests use synthetic data.

## 4. Test results

Python commands used `.venv-macos-handoff-20261023/bin/python` (3.15.0).
Node used the existing local binary at
`/Applications/ChatGPT.app/Contents/Resources/cua_node/bin/node`.

| Command/check | Actual result |
| --- | --- |
| python -m unittest discover -s tests (baseline) | 248 results: 232 passed, 12 skipped, 1 failure, 3 errors |
| python -m unittest discover -s tests -v (after changes) | 264 results: 249 passed, 12 skipped, 0 assertion failures, 3 errors; later focused updater check also passed |
| python -m unittest discover -s tests -p test_macos_distribution.py | 20 passed, including original failing Unicode round trip and added Unicode/permissions/framework-link regression |
| python -m unittest discover -s tests -p test_app_updates.py | 29 passed, 1 platform skip |
| python -m unittest discover -s tests -p test_image_download.py | 23 passed; includes real CLI parser + SQLite memory-only test and synthetic cookie-scope test |
| python -m unittest discover -s tests -p test_ffmpeg_distribution.py | 8 passed; mocked evidence tests, not proof of a real LGPL executable |
| python -m unittest discover -s tests -p test_windows_build.py | 5 passed, 4 Windows-only skips; native tools mocked |
| python -m unittest discover -s tests -p test_secure_http.py | 2 passed; real CA context requires certificates and hostnames, invalid trust override fails closed; no live handshake claimed |
| python -m unittest discover -s tests -p test_artifact_audit.py | 3 passed; no module/engine execution by default, constrained executable path and static version reading |
| python -m unittest discover -s tests -p test_build_gallery_tool.py | 4 passed; wrapper/CLI verification behavior |
| node tests/test_{theme,appearance,workspace,snapshot_polling,fonts,i18n,platform_directory}.cjs (each) | All 7 suites passed |
| ruby YAML parser for all 3 workflows | Parsed successfully; not GitHub runner execution |
| repository_audit.py --fail-on-secrets | Local source/history scan passed its heuristics; see scope below |
| artifact_audit.py existing app --probe-engines | Static inventory and explicitly requested trusted-engine probes completed; deep/strict ad-hoc code signature verified; not native startup or legal clearance |
| Full existing-app archive → updater extraction → codesign verification | Passed; original executable hash unchanged; fresh QA archive below |
| python build_macos.py | BLOCKED at missing reviewed NUVEL_FFMPEG_BUNDLE; preflight fonts/branding/ARM64 imports passed |
| Existing app native startup test | FAILED LaunchServices -10827; no valid startup receipt |
| Minimal independent signed C .app probe | Direct execution exit 0; LaunchServices also -10827 despite executable existing and executable permissions; diagnostic only, not an app test |
| Exact existing FFmpeg VideoToolbox codec probe | FAILED compression-session creation -12908; existing GPL binary, not LGPL acceptance |
| Existing packaged gallery CLI --config-ignore --list-modules | FAILED sync semaphore / semctl Operation not permitted |
| python -m pip_audit --strict | NOT EXECUTED as an audit: module unavailable; shell DNS to PyPI also fails. No clean security-database result claimed |
| Native Windows startup/download/conversion/installation | NOT EXECUTED on this Mac; BLOCKED |
| Remote Actions/release assets / clean-install current LGPL app | NOT EXECUTED; no remote changes/retrieval or accepted candidate |

### The remaining three Python errors

1. `test_download_ui` cannot import `_tkinter`. Only the legacy Tk test module
   needs this binding; the primary pywebview architecture does not require Tk.
   Its three test cases were not executed (unittest reports one failed-import
   placeholder). No Tk dependency was added to ordinary runtime requirements.
2. The real audio/video preservation test's isolated HTTP server cannot bind
   127.0.0.1 (EPERM).
3. The real QuickTime download pipeline test fails at the same bind operation.

Independent raw socket probes on 127.0.0.1 and ::1 also return EPERM, before any
app/server logic. Tests already use loopback and ephemeral ports and clean up
servers. No switch to all interfaces, skip or fake-network replacement was made.
The native Python 3.12 CI matrix is prepared for these tests but has not run;
appropriate-environment validation is still required. LaunchServices,
VideoToolbox and semaphore root causes are not established; do not classify
these as application bugs or generic OS limitations from these results alone.

### Local artifacts and evidence

New QA archive of the **existing** app:
`dist/public-audit-20261031/existing-bundle-roundtrip.zip`
(144,656,759 bytes), SHA-256
`a2a0c216c692b275e18a8f71b5678850af2b1c9db5ecf263943f253526dace8d`.
It verifies the archive fix/signature preservation, **not** new source execution,
LGPL compliance or release readiness. Do not publish it.
The original local Oct-29 ZIP was read and CRC-checked, not changed; its Unicode
root still decodes incorrectly in Python. No remote archive was retrieved.

Raw redacted scans, dependency notices, PYZ/native evidence and command logs are
under ignored `dist/public-audit-20261031/`. Installed apps/media/preferences/
credentials were not replaced or reset.

## 5. Licensing status

| Executable | Verified evidence | Status |
| --- | --- | --- |
| Environment FFmpeg 7.1 | SHA-256 6d175a4743ca50256e89a8cdd731100f9cee33bd79aeea46894d209410dc6617; --enable-gpl, x264/x265; -L GPL version 2 or later | GPL banner/config verified; matching source/provenance incomplete; NOT LGPL |
| Old Mac app bin/ffmpeg | SHA-256 aff8eb0bd7d1c53c1a7f32d0545330dcbee762e893e66a29c58ff683e5b3bcff; same version/GPL configuration | NOT LGPL |
| Old Mac app imageio FFmpeg copy | SHA-256 48b1be93fb370a60a67e3196d7164e9bf5416eb1f84b7aefe747846a07373ef0; version/GPL configuration inspected | NOT LGPL |
| Windows FFmpeg | No current standalone executable/build source available here; historical GPLv3+ statement not independently reconfirmed | BLOCKED, never labeled LGPL-compliant |
| Replacement LGPL2 FFmpeg, both targets | No binary, exact linked source closure or reproducible build/provenance supplied | BLOCKED |

GUI integration is an external subprocess/FFmpeg CLI through yt-dlp, with the
executable copied under bin. No direct FFmpeg library linking into the GUI was
found. FFmpeg itself has internal compiled/link dependencies and OS frameworks;
configuration plus `otool -L` does not establish their complete source closure.
LGPL compliance must cover the actual FFmpeg work and distribution method,
matching sources/libraries/patches/build instructions, notices and applicable
modification/replacement rights. A URL or hash list alone is insufficient.
[FFmpeg legal guidance](https://ffmpeg.org/legal.html).

Other licenses/obligations and verified-vs-unverified versions are in
[DEPENDENCIES.md](DEPENDENCIES.md). GPL source duties are not satisfied merely
by offering the GUI source on GitHub. The exact gallery CLI/requests combination,
PyInstaller exception scope, Microsoft SDK terms, native/vendored components and
complete corresponding-source delivery require further review.
Main-license recommendation and MIT/Apache-2.0/GPLv3 comparison are separate in
[LICENSE-RECOMMENDATION.md](LICENSE-RECOMMENDATION.md). No main license changed.

## 6. Legal and security risk review

### Media/authentication

- Video/audio use yt-dlp; images use direct HTTP or isolated gallery CLI. Generic
  URL support extends beyond the 50-source catalog. Public access is not a content
  license or automatic-download authorization.
- No application integration for Widevine/CDMs, user DRM keys or intentional
  DRM removal was found. `allow_unplayable_formats=False` is enforced and requests
  cannot override it. This is not proof that every upstream technical measure is
  legally clear: yt-dlp/EJS handles player signatures/JavaScript challenges.
- Browser/file cookies require explicit selection; defaults are none. Existing
  jars are not exported by app code, file jar filenames are cleared in memory,
  caches are disabled/memory-only, and no telemetry endpoint was found. Direct
  image jar scope is now tested. The broader extractor/redirect/account behavior
  of yt-dlp/gallery remains reviewable; it is not certified safe for every site.
- yt-dlp netrc is false. Inspected gallery source also disables Requests' implicit
  netrc header injection; the adapter now explicitly sets extractor.netrc=false.
  Proxy/CA environment behavior is different from netrc and remains available.
- Credentials for releases go only to a fixed GitHub API origin and are removed
  on asset redirects to other permitted hosts; OS-store errors do not expose
  token command lines. Anonymous public access does not bypass private access.
- Metadata preview is automated source access, not a rights check. Account viewing
  permission may differ from copying/adaptation permission. No paywall/password
  guessing or arbitrary extractor flags were added. No live third-party media,
  protected account or real browser database was tested in this audit.
- Original-image default is byte-preserving; explicit resizing/conversion may
  discard rights metadata. Do not advertise attribution preservation until fixed
  and tested. Original content can contain personal metadata; the app does not
  establish its privacy/rights status merely by downloading it.

### Terms/copyright/brands

The [50-source register](PLATFORM_REVIEW.md) records 11 restrictions, 5 conditional
licenses, 18 pending clause reviews, 15 blocked document checks and 1 instance-
specific case. These statuses are not permission decisions; legal_clearance is
false for every entry. YouTube/TikTok/Wikimedia official documents were revisited
for this follow-up. No claim is made that every platform/region was newly read
or approved. Content permission, platform automated-access terms and technical-
measure issues require separate professional analysis. Disclaimers do not resolve
those questions. [YouTube terms](https://www.youtube.com/static?template=terms),
[TikTok regional terms](https://www.tiktok.com/legal/page/row/terms-of-service/en),
[Wikimedia file-license obligations](https://commons.wikimedia.org/wiki/Commons:Reusing_content_outside_Wikimedia),
[GitHub DMCA policy](https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy).

Platform names are plain text in current UI; four-language rights/nonaffiliation
notices and fonts remain. Historical logos and the supplied NÜVEL artwork still
need a provenance/redistribution decision before making the full history public.
Noncommercial portfolio intent does not remove third-party license, copyright,
patent, trademark, contract or privacy duties. Target jurisdictions are unspecified.

### Secrets and dependency security scope

The local object database is not shallow; baseline scope is 26 commits, 501 blobs
and 4 tags, including unreachable stored objects, plus working source and Git
config. The source/history heuristic scan found no credential candidate matching
its patterns and no skipped source objects. Author identifiers/local paths remain.
No historical Git paths matching the checked executable/archive/MP4/MP3 patterns were found.
A separate old-app scan finds upstream credential-like extractor constants; they
are not presumed to be the owner's secrets, validated against services or revoked.
Large FFmpeg files exceed the secret scanner's limit; binary inspection is separate.
Remote-only refs, remote release/Actions assets, forks/caches, LFS payloads and OS
credential stores were not fetched/exhaustively scanned. Heuristics have false
positives/negatives; do not claim the repository is guaranteed secret-free.

Official advisory review confirmed the environment/app yt-dlp versions are newer
than fixes for GHSA-c6mh-fpjc-4pr3 and GHSA-6v4j-43gg-vj32; this is only a partial
check. Certifi .18 is the security fix for GHSA-6q48-6c7w-9gw2; .19 restores
unaffected trust roots and is now the required compatibility floor. Do not call
these current inspected certifi versions vulnerable based on the older affected
range. No complete online vulnerability or native-library scan passed here.
[yt-dlp advisory](https://github.com/yt-dlp/yt-dlp/security/advisories/GHSA-c6mh-fpjc-4pr3),
[write-link advisory](https://github.com/yt-dlp/yt-dlp/security/advisories/GHSA-6v4j-43gg-vj32),
[certifi advisory](https://github.com/certifi/python-certifi/security/advisories/GHSA-6q48-6c7w-9gw2),
[Python trust-store guidance](https://discuss.python.org/t/information-for-python-users-regarding-emudhra-emsign-ca-certificate-security-incident/109576/1).

## 7. Independent readiness decisions

**A. Public Source Repository — BLOCKED.** Owner license decision, code/artwork
provenance and history/privacy review remain. The source scan and relevant fixes
are positive evidence, but LICENSE is still Proprietary. Public source can be
prepared independently of a binary once these source-specific blockers are closed;
untracked GPL binaries need not be published with it.

**B. Public Binary Release — BLOCKED.** No verified LGPL binaries/source builds for
both targets; no complete redistributed dependency source/notices/native review;
no complete vulnerability assessment; native startup/codec/CLI failures and Windows
acceptance unresolved. Clean install, real bridge/fonts/engines, shutdown/update/
uninstall preservation must pass on exact candidates. Signing alone is not startup,
notarization, ownership or license compliance. The workflows do not publish/upload.

## 8. Prioritized remaining actions

1. Owner approves source license (proposed GPLv3), original/contributor/artwork
   ownership and public-history privacy treatment. Keep LICENSE/visibility unchanged
   until then; no automatic history rewrite.
2. Build/provision and independently review LGPL2 FFmpeg per target with exact
   sources, all linked-library sources/notices, patches, build logs/scripts and
   hashes. Investigate VideoToolbox/MF limits without weakening highest-source modes.
3. Resolve mutagen/gallery CLI/requests GPL compatibility and full corresponding
   source; audit Python, native image/curl/SSL and Windows SDK/runtime redistribution.
   Verify build utilities/imageio are absent from newly produced GUI artifacts.
4. Run strict online advisory checks, review native CVEs/backports and establish
   reproducible version/hash inputs and verified action SHAs. Refresh the build
   environment to match requirements; never interpret network failure as success.
5. Run the unchanged Tk/loopback tests in a suitable native environment and obtain
   native Windows/Mac startup/UI/bridge/font/engine receipts from exact candidates.
   Diagnose LaunchServices/semaphore/VT failures with evidence; validate JS runtimes.
6. Preserve/test rights metadata and review broader cookie scope, extractor
   challenges, region/platform permissions and codec patent questions professionally.
7. Inspect remote history/artifacts before exposure, then verify clean installs,
   output permissions/Unicode, conversion, cancellation, cleanup, shutdown, update
   rollback and uninstall preservation on both OS. Review [release instructions](RELEASING.md).
8. Only after blockers are closed, obtain explicit authorization separately for
   push, visibility change, upload and release. None was performed in this audit.


## Implementation follow-up — 2026-11-01

This section records the subsequent **implementation** task on the same dirty
`edc6736` checkout. Earlier sections/results remain historical. Existing user
changes were preserved. No dependency or root license was changed, no installed
app was replaced, and no commit, push, upload, publication or visibility change
was performed. No installer or new application/FFmpeg binary was generated.

### Completed engineering changes

| Files changed in this task | Implemented behavior |
| --- | --- |
| `build_gallery_tool.py` | Read installed gallery/requests terms and notice hashes without importing engines. Refuse unresolved/changed-unreviewed CLI license combinations before freezing/output creation. No environment waiver. This is a distribution hold, not resolution of compatibility. |
| `release_tools.py` | Apply the same hold before collecting old archives or invoking any publication command; prior archives cannot bypass this check. No publisher was executed. |
| `ffmpeg_distribution.py` | Reject wrong CPU/native format, empty primary materials, unreadable/placeholder source archives, unsafe archive member paths and missing expected FFmpeg source tree. Corroborate buildconf/version flags. Recheck and stage all manifested runtime libraries/resources under bin, preserving relative directories. |
| `dependency_audit.py` | Record `-version`, `-L`, `-buildconf`, `-encoders`, `-decoders` from exact executables. |
| `native_materials.py` (new) | Inventory native formats/CPUs and frozen containers without execution. Require hashed notices, source dispositions, provenance/review/build evidence and exact pre-sign artifact coverage; reject missing/changed/unassigned files, path escapes and duplicate assignments. Source exemptions cannot waive declared GPL/LGPL/MPL/CDDL duties. Evidence coverage is not legal certification. |
| `build_macos.py`, `build_windows.py` | Include complete supplied FFmpeg runtime and native compliance materials; run candidate coverage before archive/install. Mac records final native hashes outside the bundle after both signing passes. Require real codec checks from packaged FFmpeg location as well as original input. Existing native startup/bridge/font/engine gates remain. |
| `tests/test_build_gallery_tool.py`, `test_dependency_audit.py`, `test_ffmpeg_distribution.py`, `test_windows_build.py` | Regression coverage for holds, additional CLI probes, source/archive/CPU rejection, runtime library preservation and builder wiring. |
| `tests/test_native_materials.py`, `test_release_compliance.py` (new); `tests/test_brand_packages.py` | Material/hash/path/source-disposition and publication-hold tests. Unicode fixture collection explicitly mocks and asserts its separate preflight; real hold denial is independently tested before side effects. All prior Unicode/security assertions remain. |
| `legal/LICENSE-RESOLUTION.md`, `legal/DEPENDENCIES.md`, `legal/FFMPEG-LGPL.md`, `legal/RELEASING.md`, `THIRD_PARTY_NOTICES.md`, this file | Record actual blockers, material schema, sources/hashes, test scope and unchanged license decision. |

No UI/download behavior, authentication/TLS checks, DRM policy, legitimate feature
or platform target was changed. No third-party license text/exception was edited.

### gallery-dl: BLOCKED, no compatible replacement verified

Local gallery-dl **1.32.17** metadata and source header explicitly specify
GPLv2-only. Its LICENSE SHA-256 is
`8177f97513213526df2cf6184d8ff986c675afb514d4e68a404010521b880643`.
Requests **2.34.2** is Apache-2.0, LICENSE SHA-256
`09e8a9bcec8067104652c168685ab0931e7868f9c8284b66f5ae6edae5f1130b`,
NOTICE SHA-256
`f5110972dedad2b4e9d314518daf3b7d72d6e02e499acd802181de6f74571dcc`.
Fresh existing-app PYZ inspection finds gallery **1.32.19** plus requests
**2.34.2** inside the same frozen CLI. Previously inspected copied 1.32.19 source
specifies v2 without a later grant. Version declarations are not pristine-source
attestations. The upstream mirror LICENSE/README were retrieved; no applicable
additional permission was established. Pinned remote 1.32.19 source retrieval
failed. No supported dual grant, safe upgrade or replacement has been verified.

The GPLv2-only/Apache compatibility concern therefore remains an unresolved
combined-work review, not a new infringement verdict. GUI subprocess separation
does not settle the internal CLI. No dependency was downgraded, removed or
relicensed; current source-runtime image support remains intact. Obtain an
applicable permission or verified compatible upstream release, or approve and
test a different implementation after engineering/legal review. The new hold
intentionally accepts no unreviewed future version automatically.
Primary guidance: [upstream mirror](https://github.com/mikf/gallery-dl),
[upstream LICENSE](https://raw.githubusercontent.com/mikf/gallery-dl/master/LICENSE),
[ASF compatibility guidance](https://apache.org/licenses/GPL-compatibility.html).

### FFmpeg and native artifacts: both OS targets BLOCKED

Both old Mac executables were actually probed with all five commands above,
`file`, `otool -L` and `otool -l`: **7.1, GPL enabled, ARM64**, deployment load
commands **minos 12.0 / SDK 12.1**. SHA-256 remains:

- `Contents/Frameworks/bin/ffmpeg`:
  `aff8eb0bd7d1c53c1a7f32d0545330dcbee762e893e66a29c58ff683e5b3bcff`.
- `Contents/Frameworks/imageio_ffmpeg/binaries/ffmpeg-macos-aarch64-v7.1`:
  `48b1be93fb370a60a67e3196d7164e9bf5416eb1f84b7aefe747846a07373ef0`.

These are **not LGPL replacements**. A HEAD reachability probe and a real
`curl --fail --location --max-time 20 --output <staging>/ffmpeg-9.0.2.tar.xz
https://ffmpeg.org/releases/ffmpeg-9.0.2.tar.xz` attempt both failed with exit 6,
`Could not resolve host: ffmpeg.org`. No source archive was obtained. The URL
comes from the [official download page](https://ffmpeg.org/download.html); it
is not an adopted/verified project build version. No reviewed local source/LGPL
bundle was available. Windows native toolchain/runtime and a current Windows
standalone artifact were not available. No unverified substitute was used.

Fresh static app evidence again found **150 native files**, **27 notice-named
files**, two FFmpeg copies, and ad-hoc signature integrity exit 0. The additional
cross-platform native/container inventory found **153 files** (broader scope,
including suffixless main/frozen containers). Exact Python/native/vendor/SDK
versions, source closure and redistribution terms remain unverified for many
files. Neither counts nor signature integrity establish compliance or startup.
No real complete native-material bundle or LGPL candidate passed the new gates.

### Actual tests and evidence

Python below is `.venv-macos-handoff-20261023/bin/python -B` (3.15.0).
Focused commands use `-m unittest discover -s tests -p <filename>`.

| Command / scope | Result in this implementation |
| --- | --- |
| `-m unittest discover -s tests -v` | **277 results: 262 passed, 12 skipped, 3 errors, 0 assertion failures**; exit 1. |
| `test_build_gallery_tool.py` | 6 passed; existing CLI diagnostics plus license holds. |
| `test_ffmpeg_distribution.py` | 11 passed; mocked probes/header/source fixtures, **not a real LGPL build**. |
| `test_native_materials.py` | 7 passed; evidence/coverage fixtures, **not a compliance approval**. |
| `test_release_compliance.py` | 1 passed; no filesystem release output/remote command on hold. |
| `test_dependency_audit.py` | 2 passed. |
| `test_windows_build.py` | 5 passed, 4 Windows-only skips; native tools mocked. |
| `test_macos_distribution.py` | 20 passed; packaging/transaction tests, not a new native launch. |
| `test_app_updates.py` | 29 passed, 1 platform skip. |
| `test_image_download.py` | 23 passed, including real source CLI configuration and synthetic cookie tests. |
| `test_brand_packages.py` | 4 passed, all Unicode/alias/security assertions retained. |
| Existing local Node `--test` with all seven `tests/test_{theme,appearance,workspace,snapshot_polling,fonts,i18n,platform_directory}.cjs` paths | 7 passed, 0 failed/skipped. Node path is recorded in the earlier test section. |
| `repository_audit.py --fail-on-secrets --output <staging>/repository-audit.json` | exit 0; local 501 blobs, 26 commits, 4 tags. 119 privacy-identifier findings: 111 email identifiers, 8 local-home paths; no heuristic secret-class hit. Not exhaustive clearance or remote inspection. |
| `artifact_audit.py 'NÜVEL Studio.app' --output <staging>/existing-app.json` | exit 0; static PYZ/native/notice/linkage/signature evidence; GUI not launched. |
| `native_materials.py 'NÜVEL Studio.app' --output <staging>/existing-native-files.json` | exit 0; 153 native/frozen files, no automatic license clearance. |
| `-m pip_audit --strict` | NOT EXECUTED as a vulnerability audit: module unavailable; command exited 1. No clean vulnerability result claimed. |
| New LGPL build, native startup, real LGPL media/download acceptance, clean install, Windows execution, remote CI/assets | NOT EXECUTED / BLOCKED. |

The three full-suite errors remain the prior missing `_tkinter` import and two
loopback `127.0.0.1` binds denied with EPERM. No test was skipped/disabled to hide
them, and no bind was widened. The missing Tk module's tests do not execute.
These failures do not establish a new application defect or the root cause of
prior native startup/codec failures.

Raw outputs and inventories: ignored `dist/licensing-remediation-20261101/`.
No distributable app/installer was created there. Hash manifests here verify
material consistency/coverage; they do not prove upstream authorship, source-to-
binary correspondence, legal review accuracy or complete expanded vendor terms.

Final `git diff --check`, Python AST parsing, UTF-8/relative documentation links,
root LICENSE hash and recorded installed main-executable hashes passed. The
task-start source snapshot identifies 17 modified and 3 new files, listed in
`change-validation.json`; pre-existing changes outside those paths were retained.

### Acceptance decisions and next actions

**A. Public source: BLOCKED.** Root LICENSE remains Proprietary (original SHA-256
unchanged). Owner license selection, copyright/contribution/brand provenance and
final intended-public history/privacy review remain. The local heuristic scan
passed its secret gate but still exposes identifiers for owner review. Binary
startup/signing are not legal prerequisites for original-source publication.

**B. Public binaries: BLOCKED on Windows and macOS.** Clear the CLI permission/
combination; obtain authenticated FFmpeg/library sources and build native LGPL
candidates; complete exact GUI/CLI/Python/native/SDK source/notice provenance;
pass candidate coverage and final-hash review; run security checks and clean
native acceptance on both OS. Current release holds must be resolved with actual
evidence/code review, never waived merely to obtain a green build. Main-project
GPL adoption alone would not clear these third-party obligations.

No further broad audit or architecture change is needed before those focused
items. Any replacement affecting functionality or owner licensing needs explicit
approval; ask qualified counsel about combined-work boundaries, applicable
permissions, SDK distribution, source-delivery terms and codec/content risks.


## GPL-3.0-only owner decision — 2026-11-01

The owner explicitly selected GPL-3.0-only for original project code the owner
has authority to license. This implements that decision; it is not a repeat
full audit or approval to publish. Copyright attribution is
**Copyright © 2026 Lumin0usX**. Root LICENSE is the complete unmodified GNU GPLv3
text; COPYRIGHT selects **version 3 only**. The generic “or later” wording in
GPL's How to Apply appendix is preserved verbatim and is not the project grant.

License text was copied byte-for-byte from local GNU gettext 1.0 COPYING:
35,151 bytes, SHA-256
`e79e9c8a0c85d735ff98185918ec94ed7d175efc377012787aebcf3b80f0d90b`.
The full text was independently compared with the
[SPDX license-list reference](https://raw.githubusercontent.com/spdx/license-list-data/main/text/GPL-3.0-only.txt):
all text matches after whitespace, straight/curly quote and copyright-symbol
normalization for comparison only. The distributed license file was **not**
normalized or edited. Direct GNU TXT retrieval was unavailable here (shell DNS,
web timeout); no direct GNU download is claimed. FSF's license-document
copyright remains intact, separate from Lumin0usX's project attribution.

### Implementation and preserved boundaries

- Added comment-only GPL-3.0-only/copyright headers to 94 first-party source
  files: 68 Python, five maintained UI JavaScript, seven JS test scripts, one
  stylesheet, five shell launchers, five batch scripts and three workflows.
  Original bodies, existing notices, shebangs, line endings and workflow gates
  remain unchanged. No application functionality/build configuration changed.
- COPYRIGHT states scope/version and ownership/notice retention. Contributors
  retain copyright; CONTRIBUTING adds no CLA or assignment. No additional
  always-visible GUI credit condition is imposed; applicable GPL duties remain.
- BRAND-NOTICE.md separates trademark/artwork rights without asserting
  registration or restricting GPL code/lawful redistribution. Supplied 03-Fluid
  artwork is excluded from the new code grant; its existing permissions are
  unchanged. Designer/assignment/public redistribution evidence is still needed.
- No GPL header or new grant was applied to third-party fonts/artwork, generated
  font files, the HTML's uncertain SVG sprite, external dependencies, SDKs or
  runtimes. No third-party license text/notice was edited. The original-template
  portions are scoped separately from uncertain icon paths in COPYRIGHT.
- README, contribution/third-party notices, branding documentation and current
  legal/release records now identify the adopted decision. Historical audit
  conclusions remain labeled as prior evidence rather than fabricated new tests.
- SECURITY.md, dependencies, asset/font/generated bytes and all executable
  compliance-gate bodies are preserved. No binary/installer was generated,
  installed app replaced, commit/push/upload/publication/visibility action taken.

The exact list of every modified/added repository file, ownership evidence and
uncertain provenance is in
[the implementation appendix](LICENSE-RESOLUTION.md#gpl-30-only-implementation-file-list).

### Compatibility and readiness

Mutagen remains GPL-2.0-or-later with its applicable GPLv3 path; its own license
and source/notice duties are not replaced. yt-dlp/other packages keep their
existing terms. The GPLv2-only gallery/Apache-2.0 requests combination inside the
frozen CLI and any covered generated shim remain unresolved. No GPLv2-compatible
shim grant/exception is adopted. FFmpeg LGPL replacement/provenance/materials,
Python/native/SDK closure, security and native acceptance remain **BLOCKED**.
The existing build/collect/publish holds have exactly their prior executable
bodies; adopting GPL for original code does not waive them.

**Public Source Repository: REQUIRES REVIEW.** The owner license-selection item
is resolved for scoped original code. Confirm sprite/brand and inherited-source
provenance plus intended-public history/privacy before changing visibility.
This task does not repeat or certify a fresh full history/secret audit.

**Public Windows Binary: BLOCKED. Public macOS Binary: BLOCKED.** Complete all
existing third-party/source/native/security/native-acceptance gates. A Windows
build, signing or notarization is not a legal prerequisite for publishing only
original source. No permission to publish or protection against lawsuits is
inferred from this licensing implementation.

### Licensing validation results

| Actual command/check in this task | Result |
| --- | --- |
| `.venv-macos-handoff-20261023/bin/python -B /tmp/nuvel_gpl_license_validation.py` | **9 passed**: full GPL text/reference, explicit version/scope/attribution, 94 correct headers with original body bytes retained, 68 unchanged Python ASTs, protected third-party/generated/security/dependency files, brand/contribution boundaries, unchanged release bodies/HEAD, no unrelated files and valid documentation links/anchors. Task-specific licensing validation, not the app suite. |
| Existing local Node `--check` for each modified `.js`/`.cjs` | **12 parsed**, no syntax failures; no application execution claimed. |
| `/bin/bash -n` for each modified `.command` | **5 parsed**, no syntax failures. Batch files' original bodies/line endings and `@echo off` were byte-checked; native Windows execution was not performed. |
| `.venv-macos-handoff-20261023/bin/python -B font_assets.py --check` | **Passed**: 16 offline families, original font bytes/licenses/checksums. Generated files unchanged. |
| Ruby `YAML.load_file` on all three workflows | **Parsed**; workflow bodies are byte-identical after removing inserted comments. No remote CI run. |
| `git diff --check` | **Passed**. |
| Root license comparison | **Passed** byte-for-byte against GNU gettext COPYING and full text against the independent SPDX reference after comparison-only typography/whitespace normalization; license bytes themselves unchanged. |
| Protected files / installed main executables | **Passed** task-start source hashes for unrelated files, including SECURITY.md, requirements, fonts, branding and generated/HTML content; previously recorded installed main executable hashes unchanged. |
| Application suites / native builds / startup / installers / online vulnerability audit | **Not executed in this licensing task**. Only source comments and licensing documents changed; no functional code/build configuration change required rerunning application suites. Earlier test results/errors remain historical and are not reported as new passes. |

Raw licensing/syntax evidence and the temporary validation script are retained
under ignored `dist/gpl-3-only-20261101/`. No app or installer was generated.
The validator uses task-start snapshots; it is not an added permanent CI test.
Before a future binary release, packaging must also deliver the new COPYRIGHT
scope and BRAND-NOTICE.md with applicable notices; current builders were not
functionally changed to ship them in this source-licensing task. Existing source/
native/compliance holds remain active pending that separately validated work.


## Final public-source review — 2026-11-01

**Public Source Repository: BLOCKED.** This task reviews source publication
only. GPL-3.0-only / Copyright © 2026 Lumin0usX remain unchanged. Windows and
macOS binary releases remain **BLOCKED**, outside this task; no native dependency,
FFmpeg executable, installer or app was built, replaced or cleared.

### Confirmed remediation and changed files

| File changed in this task | Reason |
| --- | --- |
| `BUILD-VERIFICATION.md` | Removed the actual identifying Windows home/project path from the current documentation while preserving the historical technical result. Five historical blob versions still need separately approved treatment. |
| `README.md` | Accurate BLOCKED source status and link to the source-only remediation/approval plan. |
| `BRAND-NOTICE.md` | Record exact kit-origin evidence without inventing authorship, assignment, public permissions or registration. Existing artwork terms remain unchanged. |
| `assets/branding/README.md` | Record 15 exact kit matches / three documented conversions; distinguish origin from redistribution permission. |
| `legal/DEPENDENCIES.md` | Public asset register: every current brand asset and font family/file, holders/notices, permissions, limitations, historical graphic rights and source/binary boundaries. |
| `legal/LICENSE-RESOLUTION.md` | Current source-only findings and ownership/privacy/rights blockers, separate from the implemented GPL decision and binary track. |
| `legal/LICENSE-RECOMMENDATION.md` | Update source readiness after the owner selected privacy remediation planning; retain GPL decision and all third-party holds. |
| `legal/RELEASING.md` | Concrete history/privacy and historical-asset plan for later approval, plus remote visibility exposure controls. No rewrite command executed. |
| `legal/AUDIT.md` | Current decision, evidence scope/results and exact changed-file record. |

No application/source logic, build behavior, UI, required asset, third-party
notice, dependency, SECURITY.md, root LICENSE or COPYRIGHT was changed. No
secrets/real test credentials were confirmed, so no synthetic fixture was
rewritten merely to reduce finding counts. `.gitignore` already excludes local
credentials/cookies/profiles, environments/builds/apps/media/logs and audit
output under dist; no currently tracked path matches ignore rules. This does
not remove historical content. No new public report/data file was needed;
raw/redacted evidence is in ignored `dist/source-readiness-20261101/`.

### Ownership and public asset findings

The owner has declared the eligible original software grant. All 26 reachable
commits record the same Lumin0usX identity; application-specific code/history
and existing notices were reviewed, not merely GPL headers. No additional
contributor record or explicit external copied-code notice was found. This is
supporting evidence, not independent proof of rights in every line. Generated
font glue and third-party font/asset/dependency boundaries remain explicit.
No claim is made that a header confers ownership or transfers contributor rights.

Current assets: 18 brand files, 16 font families / 22 TTFs with their 16 notice
files/catalog, and 19 inline SVG symbols. Fifteen brand files exactly match the
supplied 03-Fluid kit; the remaining three are documented native-icon conversions.
The guide gives no identified creator or explicit public redistribution grant.
Creator/assignment/license, redistribution/modification permission and attribution
conditions for the brand assets and sprite remain **REQUIRES OWNER REVIEW**.
The owner's instruction to use judgment did not supply that provenance. Required
assets were retained; no new artwork license or trademark registration was asserted.

Fonts match catalog hashes and embedded OFL metadata; their local license/holder/
Reserved Font Name statements support redistribution with the included notices.
No font bytes or rights were changed. Local consistency is verified; a fresh
remote font-source download was not authenticated. See the complete
[asset register](DEPENDENCIES.md#public-source-asset-register--2026-11-01).

Historical platform images: 50 PNG paths / 49 distinct blobs, plus preview.
Generator code shows drawn approximations/system-font rendering, which does
not establish platform permissions or conclusively settle copyright/trademark
scope. These files are absent from the current source but remain in history.
Propose rights review or approved exclusion of obsolete graphics, also reviewing
historical graphic-generating source and old-checkout buildability. No file,
branch/tag or historical code was deleted. Supplied kit previews/PDF/alternatives,
local apps, logs and build output were not imported into source publication.

### Git history, privacy and security scope

Reviewed one local branch main, cached origin refs, four current tags and all
locally available objects: **501 blobs, 89 trees, 26 commits, four tag objects**.
All 26 commit trees were enumerated, including deleted files/path aliases.
Three current tags are annotated, one lightweight; one additional unreferenced
local tag object was scanned too. It is not automatically published by pushing
refs. No local commit/tag signatures, promisor packs, Gitlinks or LFS pointers
were found. `git lfs` was unavailable; pointer absence comes from content/tree
inspection, not a successful LFS tool run. No object was skipped for size.

The repository scanner uses patterns plus entropy. Context review of its initial
119 findings classified 56 owner-private metadata occurrences (55 reachable,
one in the unreferenced tag), five historical identifying-path blobs plus one
current path, 12 synthetic test identities, 39 SSH URL syntax matches, four
required OFL contact/attribution matches, and two scanner-pattern-definition
matches. Counts refer to this scanner's occurrences, not unique people. The
current real path was redacted; no private values are reproduced here. The
owner requested **a history-remediation plan for later approval**, not acceptance
of publication exposure. The plan preserves the public author name/copyright,
third-party font contacts and synthetic tests and never substitutes .gitignore
or .mailmap display changes for actual history treatment.

Supplementary checks, rather than relying exclusively on regex:

- Parsed **267 Python source versions** (199 historical blobs plus 68 current
  files) with AST. Evaluated bounded constant/concatenation/repetition expressions
  and credential-like assignment/dict/keyword fields without executing code.
  All 25 candidate occurrences were reviewed test-fixture contexts; no static
  application credential was confirmed. This is not a complete data-flow analysis.
- Inspected image structure/metadata for 58 historical PNG blobs and current
  branding. No identifying text/EXIF finding was returned in the inspected fields.
- Decoded name-table fields of all 22 historical font blobs, including UTF-16.
  Eight additional email occurrences are in copyright/license metadata; reviewed
  as upstream attribution, not the owner's private identity. They were retained.
- Checked historical blob headers and file types: no PE/Mach-O/ELF/ZIP executable
  or archive signature was found. No installer/key/HAR/log artifact by reviewed
  suffix appeared in any local commit tree. Font/icon binaries are intentional
  assets and are not misclassified as runnable engines.

Gitleaks, TruffleHog and detect-secrets were **NOT EXECUTED: unavailable**. No
service credential was tested against a provider, and no exhaustive clean bill
is claimed. Repository/release metadata requests via gh failed; remote-only refs,
GitHub release/Actions assets/logs, issues/attachments/wiki/security settings and
external stores were **NOT VERIFIED**, not declared absent. All three local
workflows use contents:read and nonpersistent checkout credentials, have no
pull_request_target trigger, and retain checks/no automatic binary upload.
Mutable action tags remain a hardening limitation; attempted primary tag-SHA
retrieval failed, so no commit pin was invented or unverified ref substituted.

### Source-publication decision and next actions

Only these unresolved items materially block source publication:

1. Verify current brand/sprite rights and disposition of historical artwork/source.
2. Approve the exact privacy/history plan and validate the intended public refs;
   known owner identifiers/path remain in history and were not approved for exposure.
3. Review and record the intended current GPL/source tree, still uncommitted here,
   and verify remote visibility exposure so source publication does not expose
   private logs or uncleared old binary assets inadvertently. This requires no
   new binary build and is distinct from legal clearance of any binary.

No confirmed live credential requires a rotation recommendation from these
findings. If one is later found, revoke/rotate it before history cleanup.
The [separate approval plan](RELEASING.md#source-publication-remediation-plan--approval-required)
contains concrete scopes, private mapping requirements, rollback/review steps
and acceptance criteria. It was requested for later approval; no rewrite,
ref deletion, commit, push, upload, release or visibility change was performed.
Binary FFmpeg/gallery/native/source/acceptance holds remain independent and
were not re-audited or waived to obtain a source-ready label.

### Validation results for this source-only task

Commands use the existing local Python 3.15 interpreter; temporary validators
and snapshots are retained in ignored evidence, not added as permanent CI tests.

| Actual command/check | Status and result |
| --- | --- |
| `python -B repository_audit.py --fail-on-secrets --output dist/source-readiness-20261101/history-audit-final.json` | **PASSED its heuristic gate**: 501 blobs / 26 commits / four tag objects; zero skipped. 118 final findings: 111 email-pattern occurrences and seven path-pattern occurrences. All are the contextual categories above; no new confirmed service credential. Five private historical path blobs and owner-private metadata remain unresolved, so this is **not privacy/publication clearance**. |
| `PYTHONPATH=. python -B /tmp/nuvel_source_context_review.py` | **PASSED inspection execution**: 267 ASTs, zero parse errors; 25 synthetic test candidate contexts reviewed. Initial 119 scanner findings classified without reporting private values. |
| Structured Git blob, image and font review | **PASSED execution**: all 501 blob headers checked for PE/ELF/Mach-O 32/64/universal/ZIP; no such header found. 58 historical PNG blobs decoded for metadata/EXIF; no identifying finding in those fields. 22 fonts' UTF-16/name fields decoded; eight legitimate copyright/license contact occurrences retained. Not an embedded-payload/steganography proof. |
| `python -B /tmp/nuvel_gpl_license_validation.py` | **PASSED: 9 checks**. Complete unchanged GPL text/hash, attribution/scope, prior 94 comment-only headers/68 Python ASTs, third-party/generated assets, contribution/brand boundaries, source bytes, links and release bodies. |
| `python -B font_assets.py --check` | **PASSED** local integrity: 16 families / 22 faces, hashes/license files and generated font assets. No fresh remote source-authentication claim. |
| `python -B branding.py` | **PASSED** presence/dimensions/icon integrity only; **not** creator/redistribution permission. |
| Tracked file, .gitignore and workflow review | **PASSED inspection**: 163 tracked + 19 intended untracked source files; zero tracked files matching ignore rules. Required assets retained; three workflows preserve read-only/nonpersistent checkout and no automatic binary publication. Remote security settings not verified. |
| Task-start byte comparison / `git diff --check` | **PASSED**: exactly nine Markdown files changed; every non-Markdown file, root GPL/COPYRIGHT, application/build/CI code, required assets and third-party notice text unchanged. Local refs/HEAD preserved; no new source/data file added. |
| `git fsck --full --no-reflogs` | **PASSED**, exit 0; expected unreferenced tag reported, no corruption detected. Nothing pruned, deleted or rewritten. |
| Gitleaks / TruffleHog / detect-secrets | **NOT EXECUTED**: not installed/available. No missing-tool result counted as a successful independent scan. |
| `gh api repos/Lumin0usX/nuvel-studio` and `/releases` | **FAILED requests**, exit 1; metadata/settings/content **NOT VERIFIED**. No artifacts downloaded or settings modified. |
| Native/application suites, FFmpeg/native packaging, installers or releases | **NOT EXECUTED**: no functional code/build changes; binary work explicitly outside scope. |
| Public source publication | **BLOCKED** by the rights/privacy/history/exposure decisions above. No publication attempted. |

## Targeted asset remediation — 2026-11-01

This later owner-confirmation follow-up supersedes the earlier unknown kit
origin and pending email/path decisions. It does not repeat the general audit
or binary release work. Baseline remains `edc6736`, with pre-existing pending
licensing/security/build changes preserved.

### Confirmed decisions and remaining source blockers

- The owner accepts the existing author/committer email, historical Windows
  development path and public Lumin0usX identity. **Closed as privacy blockers**;
  no further approval or rewrite is required for these findings. Actual private
  identifiers are not copied into this report.
- 03-Fluid: **AI-generated artwork created using OpenAI ChatGPT Image Generation
  at the direction of the project owner.** This is an owner-confirmed statement,
  not an independently inspected generation transcript. The prior 15 byte
  matches / three documented conversions remain traceability evidence. Existing
  artwork terms are unchanged; no human-only authorship, automatic copyright,
  exclusivity, third-party clearance or trademark registration is asserted.
- **MEDIUM / unresolved:** the 19 SVG symbols in `ui/index.html` have UNKNOWN
  creator/upstream license. The current set first appears in `5d67359`; nine
  earlier symbols existed at `31c8e9a`. A targeted search of source/docs across
  the 26 local commit trees found no identified icon-library attribution.
  The proposed Feather v4.29.2 replacement has an inspected upstream MIT grant;
  its 19-ID mapping and notice/source-validation steps are in LICENSE-RESOLUTION.
  No Feather files were vendored, no current shapes attributed to Feather, and
  no sprite was changed. Any forward replacement also needs consideration of
  the old reachable shapes; it does not silently clear them.
- **MEDIUM / unresolved:** the owner says Codex sourced historical platform
  artwork, but upstream creators/URLs and redistribution rights remain UNKNOWN.
  Rechecked 50 PNG paths / 49 blobs plus preview: all removed from HEAD at
  `edc6736`, first introduced in `31c8e9a`, `5d67359`, `c9848ac`. Old HTML data
  URLs and generator drawing code remain historical representations. These
  support-list marks/contact sheet are not an identified unrelated photo/art
  collection. Current runtime needs none of these old graphics. Unknown rights
  are not a confirmed infringement finding. Options A/B/C are explicit in
  RELEASING; no historical exclusion or rewrite was performed.

**Public source: BLOCKED** until sprite/historical-art resolution and the
separate hosted exposure review are completed. Accepted privacy fields and
confirmed kit origin are not remaining blockers. Hosted refs, release assets,
Actions/attachments and visibility were not retrieved or changed here.
**Public Windows binary: BLOCKED. Public macOS binary: BLOCKED** on their prior
independent compliance/native-validation track; no packaging/build was attempted.

### Files changed in this targeted follow-up

| File | Reason |
| --- | --- |
| `BRAND-NOTICE.md` | Record owner-confirmed AI origin and contractual/statutory-rights limitations; preserve artwork terms and software/trademark boundary. |
| `COPYRIGHT` | Replace stale unknown-kit-origin wording; preserve GPL-3.0-only and all exclusions. |
| `assets/branding/README.md` | Correct human/original/generated-art implications; document supplied AI artwork and deterministic conversions. |
| `README.md` | Accurate remaining blockers, accepted privacy and confirmed AI brand origin. |
| `THIRD_PARTY_NOTICES.md` | Record AI brand/Codex sourcing accurately; distinguish proposed Feather from included dependencies without changing third-party grants. |
| `legal/DEPENDENCIES.md` | Correct asset provenance register and privacy disposition; retain font/package licenses and binary holds. |
| `legal/LICENSE-RESOLUTION.md` | Current decisions, SVG evidence, verified-license replacement proposal, history options and scoped commit plan. |
| `legal/LICENSE-RECOMMENDATION.md` | Preserve GPL decision and update current asset/privacy status. |
| `legal/RELEASING.md` | Supersede mandatory privacy rewrite with acceptance; preserve same repository/history by default and give A/B/C artwork choices. |
| `legal/GIT-HISTORY-OWNER-REVIEW.md` | Record follow-up dispositions while retaining the original inspection/inventory and its limitations. |
| `legal/AUDIT.md` | This delta, changed-file record and executed validation results. |

Only these 11 documentation/notice files changed from this task's start.
Application source, assets, generated files, fonts, third-party license texts,
requirements, SECURITY.md, root LICENSE and release gates are unchanged.
The 94 inserted headers remain intact. Comparison to HEAD after removing only
those headers identifies 56 existing header-only files, 28 with pre-existing
body changes and ten new functional files. The scoped GPL commit plan names
the mixed/new groups and defers unrelated logic; no staging or commit occurred.

### Validation for this targeted follow-up

The temporary task-specific validator reuses eight applicable checks from the
previous GPL validator and adds six current-scope checks. Its fresh task-start
inventory replaces the old scope check that predates the owner-review document;
no application/CI test or release gate was changed. No runtime behavior changed,
so full Python/JavaScript application suites are **NOT EXECUTED** in this task.

The first in-progress run returned 12 passed / two link-check failures because
this section's new anchor had not yet been added. Both failures pointed to that
same unfinished documentation target; no application failure was involved.
Final commands/results:

| Command / check | Actual result |
| --- | --- |
| `.venv-macos-handoff-20261023/bin/python -B /tmp/nuvel_asset_validation.py` | **PASSED, 14 checks.** Full GPLv3/reference/hash; version-only scope and attribution; all 94 header/body records and 68 Python ASTs; third-party/generated/security/dependency integrity; contribution/brand boundaries; unchanged release bodies/HEAD; document links/anchors; 11-file change scope with no added/removed intended source files; unchanged refs/index; 19 SVG definitions and reference checks; 18 brand hashes; 16 font notices/22 catalog hashes; owner facts and active holds. |
| `.venv-macos-handoff-20261023/bin/python -B branding.py` | **PASSED**, required artwork/favicon/native-icon structure and dimensions. This verifies assets, not copyright or redistribution rights. |
| `git diff --check` | **PASSED**, no diff whitespace errors. |
| Targeted `git rev-list --reverse --all`, `ls-tree`, `show` and `log --diff-filter=D` inspection via read-only Python | **PASSED evidence extraction** over 26 commits: 50 historical PNG paths plus preview, zero in HEAD; sprite 9 → 19 symbols; no identified icon-library attribution in searched historical source/docs. This is not proof of originality or a new general secret scan. |
| Upstream Feather v4.29.2 LICENSE inspected through browser/web read | **VERIFIED MIT candidate license** and Cole Bemis notice. Candidate icons were not downloaded/vendored or visually accepted. Current sprite's origin remains UNKNOWN. |
| Full application suites, native/binary validation, remote repository/releases/Actions exposure | **NOT EXECUTED**, outside this documentation/asset-evidence task. Earlier application results are not relabeled as new passes. |

Root LICENSE remains 35,151 bytes, SHA-256
`e79e9c8a0c85d735ff98185918ec94ed7d175efc377012787aebcf3b80f0d90b`.
No build, installer, installed-app replacement, stage, commit, push, rewrite,
tag/ref deletion, release or visibility change occurred. The same repository and
existing history are preserved. See the scoped proposed commit in
[LICENSE-RESOLUTION.md](LICENSE-RESOLUTION.md#targeted-asset-remediation-and-commit-preparation--2026-11-01).
