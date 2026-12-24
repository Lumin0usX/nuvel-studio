# NÜVEL Studio — license resolution and implementation plan

Evidence reviewed: **2026-11-01**, macOS ARM64, source HEAD
`edc6736259a63d25de5fab8e231b642f2c123e6b`, with pre-existing local audit changes.
This is an engineering record, not a legal opinion; the software grant is in
LICENSE/COPYRIGHT rather than this report.
The owner's subsequent **GPL-3.0-only** decision is now implemented for original
work the owner has authority to license. See the current record below;
earlier recommendation/audit sections retain their dated evidence and must
not be read as a current “Proprietary/decision pending” statement.

## Final public-source review — 2026-11-01

**Public Source Repository: BLOCKED** pending current sprite and historical
platform-art rights resolution. The owner has accepted the existing Git identity,
historical Windows development path and Lumin0usX attribution. They are not
blockers and no privacy rewrite is required. The owner's earlier privacy-plan
request is superseded. No history or remote state has been changed.

The owner confirms the 03-Fluid kit is **AI-generated artwork created using
OpenAI ChatGPT Image Generation at the direction of the project owner.**
Fifteen kit matches and three documented native-icon conversions corroborate
origin; they do not prove statutory copyright, exclusivity or third-party
clearance. Existing asset terms remain unchanged. The unknown-human-designer
assumption is superseded, without inventing a new artwork license.

Earlier local source/history/font checks remain evidence, not fresh remote
clearance. This targeted follow-up does not repeat a general security, dependency
or binary audit. The 26 local commits support project-specific authorship history
but do not prove ownership in every snippet. No new copied-code claim is made.
All 16 font families/22 faces retain their OFL notices and catalog hashes.
GPL-3.0-only applies only within the scope in [COPYRIGHT](../COPYRIGHT).

The sprite, historical artwork and scoped commit plan are detailed in the next
section. [RELEASING.md](RELEASING.md#source-publication-remediation-plan--approval-required)
records options A/B/C and the remaining hosted exposure check. GPL/source edits
are still uncommitted. Windows and macOS binaries remain **BLOCKED** on their
independent existing compliance/native-validation track, untouched here.

## Targeted asset remediation and commit preparation — 2026-11-01

### SVG sprite: evidence and proposed resolution

The current 19 identifiers are listed below. Nine earlier symbols (different
identifiers) first appeared in `31c8e9a`; the current 19-symbol set first appears
in `5d67359` and remains in HEAD. A targeted search across all 26 local commit
trees found no Feather/Lucide/Heroicons/Tabler/Iconoir/Phosphor/Font Awesome
source attribution, manifest or license reference. No repository creation record
establishes whether these shapes were project-created, Codex-generated, adapted
or copied. **Origin and applicable icon license: UNKNOWN.** Git author identity,
simple geometry and visual resemblance do not establish an upstream source.
The owner confirmed Codex sourcing for historical platform art, not this sprite.

Do not invent attribution or apply a whole-file GPL grant to these paths.
No symbol has been changed. A replacement is not proven necessary by an
infringement finding; it is a practical way to resolve missing provenance if
creation records cannot be recovered.

Recommended candidate: **Feather v4.29.2**, whose upstream
[MIT license](https://raw.githubusercontent.com/feathericons/feather/v4.29.2/LICENSE)
permits redistribution/modification with the copyright and permission notice
retained. Upstream copyright: **Copyright (c) 2013-2023 Cole Bemis**.
See the [pinned icon directory](https://github.com/feathericons/feather/tree/v4.29.2/icons).
This verifies the candidate's license, not the origin of the current sprite.
Feather is not yet vendored; no current third-party grant is invented.

| Existing symbol ID | Proposed Feather SVG stem |
| --- | --- |
| `download-icon` | `download` |
| `overview-icon` | `grid` |
| `history-icon` | `clock` |
| `settings-icon` | `sliders` |
| `sidebar-icon` | `sidebar` |
| `link-icon` | `link` |
| `clipboard-icon` | `clipboard` |
| `video-icon` | `play-circle` |
| `audio-icon` | `music` |
| `image-icon` | `image` |
| `folder-icon` | `folder` |
| `arrow-icon` | `arrow-right` |
| `search-icon` | `search` |
| `close-icon` | `x` |
| `check-icon` | `check` |
| `info-icon` | `info` |
| `retry-icon` | `refresh-cw` |
| `trash-icon` | `trash-2` |
| `chevron-icon` | `chevron-down` |

A future reviewed replacement should retrieve the exact selected SVG files,
record their hashes and upstream revision, retain the full MIT text/notice,
preserve these IDs and 24×24 viewBoxes, and check appearance in both themes and
all existing controls. This is a proposed mapping, not a completed visual or
per-file source validation. Changes such as grid/play-circle need visual review.
No JS library, runtime network access or new dependency is required.
A forward replacement would resolve today's sprite, not retroactively clear
the uncertain shapes still reachable in older commits; assess those records too.

### Historical artwork: current versus historical exposure

The owner confirms **historical platform artwork was sourced by Codex**.
Upstream URLs, original creators and applicable redistribution grants could not
be identified from the available records. Sourcing agent identity is not an
artwork license. Rights remain UNKNOWN, not confirmed violations.

- 50 PNG paths / 49 distinct blobs under `assets/platforms/`: 11 first in
  `31c8e9a`, 19 in `5d67359`, 20 in `c9848ac`.
- `assets/platforms-preview.png` first appears in `31c8e9a`.
- All 50 PNGs and preview were removed in `edc6736`; none remains in HEAD or
  is required for the current plain-text support list.
- Historical `ui/index.html` also contains 11 → 30 → 50 embedded PNG data URLs;
  historical `build_platform_icons.py` contains drawing/font-rendering code.
  Both paths remain in HEAD with those old graphics removed.
- This group depicts platform/support-list marks and their contact sheet,
  not an identified collection of unrelated photographs or illustrations.
  No blanket trademark, copyright or attribution conclusion is drawn.

The exact filenames/commits are retained in
[GIT-HISTORY-OWNER-REVIEW.md](GIT-HISTORY-OWNER-REVIEW.md#3-exact-historical-asset-inventory).
Options **A keep with established rights/use basis**, **B separately approved
targeted history remediation**, **C keep private until resolved** are in
[RELEASING.md](RELEASING.md#source-publication-remediation-plan--approval-required).
No option is chosen on the owner's behalf. Current deletion is not historical
clearance. Do not rewrite solely for the accepted email/path disclosure.

### Proposed commit plan — review only, not executed

Suggested licensing/source-documentation message:
`chore(license): adopt GPL-3.0-only and clarify asset provenance`

Review these metadata/documents for inclusion:
`LICENSE`, `COPYRIGHT`, `BRAND-NOTICE.md`, `CONTRIBUTING.md`, `SECURITY.md`,
`README.md`, `THIRD_PARTY_NOTICES.md`, `assets/branding/README.md`,
`legal/AUDIT.md`, `legal/LICENSE-RESOLUTION.md`,
`legal/LICENSE-RECOMMENDATION.md`, `legal/DEPENDENCIES.md`,
`legal/RELEASING.md`, `legal/GIT-HISTORY-OWNER-REVIEW.md` and the existing
audit data `legal/dependency-inventory.json` referenced by the inventory.
Review the new security policy/inventory as their own pre-existing changes;
they were not rewritten during this targeted task.

The 94-header appendix below is the exact source list. Comparison against HEAD
after removing only the recorded inserted header gives:

| Group | Count | Proposed staging treatment in a later authorized task |
| --- | --- | --- |
| Existing tracked files, body identical to HEAD | 56 | Review/stage their comment-only licensing changes. |
| Existing tracked files, other pending body changes | 28 | Stage only licensing hunks against HEAD, or first review/record the functional change separately. Never stage the whole file merely for its header. |
| New functional files bearing headers | 10 | Do not create header-only placeholder files. Review code/tests in a separate functional commit; keep their headers when the complete files are added. |

A licensing-first commit can contain the 84 existing-file headers plus the
reviewed metadata; the scoped GPL grant still applies to eligible original
code when the ten new files are later added. Do not publish an incomplete
intermediate tree or treat new modules as validated merely because they have
headers. A later independently reviewed/tested functional-security/build commit
must cover the actual pending implementation and any dependent docs/tests.
The GPL license itself does not require asset clearance to record a private
licensing commit; public-source publication remains blocked as stated above.

Existing files with mixed changes (28):

- `.github/workflows/release.yml`
- `app_updates.py`
- `build_gallery_tool.py`
- `build_macos.py`
- `build_windows.bat`
- `build_windows.py`
- `dependency_audit.py`
- `download_engine.py`
- `ffmpeg_distribution.py`
- `glass_app.py`
- `image_download.py`
- `install.bat`
- `legacy_tk.py`
- `macos_distribution.py`
- `release_client.py`
- `release_tools.py`
- `start.bat`
- `tests/test_app_updates.py`
- `tests/test_brand_packages.py`
- `tests/test_build_gallery_tool.py`
- `tests/test_dependency_audit.py`
- `tests/test_ffmpeg_distribution.py`
- `tests/test_image_download.py`
- `tests/test_macos_distribution.py`
- `tests/test_windows_build.py`
- `uninstall.bat`
- `update.bat`
- `update_installer.py`

New functional files (10), deferred from a licensing-only commit:

- `.github/workflows/tests.yml`
- `artifact_audit.py`
- `diagnostics.py`
- `native_materials.py`
- `secure_http.py`
- `tests/test_artifact_audit.py`
- `tests/test_diagnostics.py`
- `tests/test_native_materials.py`
- `tests/test_release_compliance.py`
- `tests/test_secure_http.py`

Other pending files outside this licensing/source-documentation scope include
`requirements.txt`, the platform READMEs, `BUILD-VERIFICATION.md`,
`legal/FFMPEG-LGPL.md` and `legal/FREEWARE-PERMISSION-DRAFT.md`.
Review their prior changes independently. No automatic staging, index patch,
commit, push, rewrite or publication was performed. The working tree is not
safe to stage wholesale with `git add .`.

## Owner license decision implemented — 2026-11-01

**Copyright © 2026 Lumin0usX.** Root LICENSE is the complete, unmodified GPLv3
text; [COPYRIGHT](../COPYRIGHT) selects **version 3 only** for covered original
code. The generic “or later” example in the license appendix is not this grant.
Original-code permissions are granted without transferring copyright ownership.
Contributors retain their rights; [CONTRIBUTING.md](../CONTRIBUTING.md) introduces
neither a CLA nor assignment.

### Scope and provenance evidence

Reviewed current source headers/attributions, application-specific code and
project history (26 local commits, one recorded author identity, Lumin0usX).
No other copyright holder or explicit copied-code notice was found in the
selected first-party code. The owner's explicit instruction authorizes the
grant for original project work; Git attribution and absence of notices alone
are **not** conclusive ownership evidence for every line. The grant cannot
relicense someone else's work.

| Material | Treatment / evidence and limitation |
| --- | --- |
| Root Python modules, tests, project shell/batch scripts and CI workflows, five hand-maintained UI JS modules and `ui/studio.css` | Application/test/build-specific first-party work, covered to the extent owned/licensable by the owner. Added practical comment-only GPL-3.0-only/copyright headers; existing notices and executable bodies preserved. Exact file list follows in the implementation appendix. |
| Original project documentation | Covered original text under the scoped project grant; third-party quotes and normative license texts retain their own terms. |
| `ui/font-catalog.js`, `ui/fonts.css` | Generated glue from `font_assets.py`; bytes unchanged, original generator terms apply to original glue. Fonts/third-party metadata not relicensed. |
| `ui/fonts/` and its OFL notices/catalog | Third-party font assets; all bytes/notices unchanged. No GPL headers added. |
| `ui/index.html` | Original template portions fall within the scoped grant, but inline SVG sprite origin/author/terms are unrecorded. No whole-file GPL header or icon authorship/permission asserted. Review sprite source/any upstream grant or owner-created provenance before publication; no UI change made. |
| `ui/brand/` and branding PNG/ICO/ICNS files | Owner confirms ChatGPT Image Generation at their direction; 15 kit matches / three documented conversions. Excluded from the new software grant. Existing asset terms unchanged; no automatic copyright, exclusivity or third-party clearance asserted. |
| Engines, native libraries, frozen CLI/runtime/SDK components | External third-party works, not relicensed. No third-party license text/notice changed. Distribution holds remain active. |
| Generated gallery CLI shim | No alternate per-file grant/exception adopted. If copyrightable/covered original work, GPL-3.0-only does not settle GPLv2-only combined-CLI compatibility; keep review/packaging hold. |
| Historical commits, old binaries and absent upstream/LFS/remote objects | No rewrite or retroactive whole-history/binary licensing assertion. Intended-public history still needs rights/privacy review; this task is not a fresh full secret/security audit. |

[BRAND-NOTICE.md](../BRAND-NOTICE.md) documents separate trademark/artwork scope,
does not claim registration and adds no restriction on GPL-covered code or
lawful redistribution. No new always-visible GUI credit condition is imposed;
applicable GPL notice duties still apply.

### Third-party compatibility and release status

Mutagen 1.48.1 stays GPL-2.0-or-later; its later-version grant permits the
documented GPLv3 path for a covered combination, with applicable source/notice
duties. yt-dlp keeps its Unlicense and other dependencies keep their own grants.
Main-project GPL adoption does **not** clear gallery-dl GPLv2-only plus requests
Apache-2.0 inside the frozen CLI, the generated entry, native/SDK terms, matching
sources/notices or FFmpeg migration. Existing Mac FFmpeg is still GPL, not a
verified LGPL replacement; the current LGPL packaging policy remains unchanged.

**Public Source Repository: BLOCKED** by the current sprite/historical-artwork
issues described above, not the accepted email/path or the confirmed kit origin.
The owner-license-selection blocker is resolved for scoped original code. **Public Windows Binary: BLOCKED.
Public macOS Binary: BLOCKED.** No build, dependency change, installed app
replacement, publication, push or visibility change was performed.

The sections below are the earlier resolution/comparison and implementation
history, superseded only as to the owner's license decision/current source status.

### Implementation follow-up — 2026-11-01

The documentation-only scope below describes the earlier resolution task.
The subsequent implementation added distribution holds and packaging checks;
it **did not clear either licensing blocker or build a replacement FFmpeg**.
See [implementation evidence and actual tests](AUDIT.md#implementation-follow-up--2026-11-01).

- `build_gallery_tool.verify_licenses` now refuses the unresolved frozen CLI
  combination before imports/freezing/output creation. It deliberately refuses
  changed/unreviewed combinations too; there is no environment waiver. The
  same hold guards manual archive collection and publishing before side effects.
  No application download feature/dependency/license was removed or changed.
- Local 1.32.17 metadata/header and the previously packaged 1.32.19 source
  identify gallery as GPLv2-only; requests 2.34.2 is Apache-2.0 and imported
  inside that CLI. No applicable additional permission was verified. Retrieved
  upstream mirror LICENSE/README did not establish one; pinned remote 1.32.19
  files could not be retrieved. This is an unresolved combined-work review,
  **not a new legal finding of infringement**. No safe upgrade was established.
- Smallest remaining options: obtain an applicable upstream additional grant
  or verify a compatible upstream release and its dependency closure. A transport
  replacement or new packaging boundary needs design/legal/regression review;
  no requests downgrade, extractor rewrite or architecture change is authorized
  by this hold. Owner selection of GPLv3 for the GUI alone cannot clear it.
- FFmpeg packaging now validates source archive structure and native CPU/format,
  records five CLI probes, preserves supplied shared libraries/resources, and
  requires codecs to pass in the actual packaged location as well as input.
  No matching sources could be downloaded (shell DNS failure); no LGPL candidate
  for either OS was built or substituted. Both platforms remain **BLOCKED**.
- Native material delivery/coverage is now checked before signing/publication.
  It requires hashed notices, provenance/review/build evidence, explicit source
  dispositions and exact pre-sign artifact coverage. Copyleft source may not be
  waived with a `not-required` field. A complete exact Python/vendor/native
  source inventory and independent legal/provenance review remain outstanding.
  See [material schema and signing boundaries](RELEASING.md#native-materials-gate).

Public source and public binaries remain independently **BLOCKED**. The root
license/ownership decision is still reserved for the owner; no root license,
installed app, remote repository or published asset was changed.

## 1. Executive summary

**Preferred strategy: retain mutagen and propose GPL-3.0-only for independently
owned original NÜVEL code, subject to owner approval and provenance review.**
Keep third-party licenses distinct. Resolve the frozen gallery CLI's internal
compatibility and source delivery independently. Replace the old GPL FFmpeg
executables with verified, source-bearing LGPL builds in a later engineering
task. No dependency replacement or architecture change is recommended merely
to make the original source permissively licensed.

The important qualification is that **mutagen does not prohibit MIT or
Apache-2.0 licensing of the owner's original code**. Both can be compatible
with a GPLv3 combined-work distribution. They would not make that entire
distribution MIT-only or Apache-only, or remove its GPL duties. Choosing GPL
for original code is an operational recommendation here, not a conclusion
that GPL is the only legally available license.

Public source: **BLOCKED**, pending an actual owner-approved open-source grant
and provenance/privacy review. Public binaries: **BLOCKED**, additionally by
the observed GPL FFmpeg artifacts, incomplete corresponding-source/native
inventory and unresolved component combinations. Neither status is a finding
that all public media downloading is unlawful. Licensing does not settle
content rights, platform terms, patents or anti-circumvention law.

### Scope and strength of evidence

Read `AUDIT.md`, `DEPENDENCIES.md`, the prior recommendation, root `LICENSE`,
requirements, runtime integration and native build scripts. Rechecked local
distribution metadata/license texts and the installed Mac archive. Consulted
pinned mutagen upstream source and primary license/licensor guidance linked
below. Sources described as inspected are local unless a URL is supplied.

The local development environment and installed application **differ**. A
package version in pip is not the application's version. A PYZ declaration is
version evidence, not an attestation of pristine source. Existing raw evidence
is under ignored `dist/public-audit-20261031/`; it is not automatically part of
a source release or complete source offer. Remote release assets, a current
Windows binary and future LGPL FFmpeg candidates were **not** retrieved.

This task changes only this document, `LICENSE-RECOMMENDATION.md` and
evidence-supported clarifications in `DEPENDENCIES.md`. Previous application
changes and their test results are historical evidence, not tests rerun here.
No installer/build, FFmpeg replacement, publication, push or visibility change
is part of this resolution.

## 2. Verified dependency matrix

### Architecture and integration boundaries

The GUI is Python + pywebview, with local HTML/CSS/JavaScript. pip requirements
use ranges, not a complete Windows/macOS dependency lock. Native builders use
PyInstaller. yt-dlp is **imported into the GUI interpreter**; FFmpeg is executed
as a separate CLI through yt-dlp/runtime paths. gallery-dl is a separately
frozen executable built by `build_gallery_tool.py`, invoked by image-download
code; GUI builders exclude its Python package. No GUI linking against libav
was found. FFmpeg's own internal linking is a separate question.

The fuller version/presence inventory is [DEPENDENCIES.md](DEPENDENCIES.md).
The following matrix adds compliance interpretation; **? means unverified,
not absent**. G = existing GUI archive; C = gallery CLI; B = build tooling.
Version notation is local environment / observed artifact. A dash means no
exact artifact version was established. Original-code compatibility is
separate from licensing the distributed combination.

| Package | Version: environment / artifact | Inspected terms; alternative grant | Integration / redistribution | Duties and compatibility assessment |
| --- | --- | --- | --- | --- |
| yt-dlp | 2026.8.19 / 2026.10.26 | Unlicense; no alternative needed for this assessment | Imported, G | Unlicense covers yt-dlp's own code, not its dependencies. Original MIT/Apache/GPLv3 code possible; inspect EJS and native/default dependencies separately. |
| mutagen | 1.48.1 / 1.48.1 | GPL-2.0-or-later; no permissive/commercial alternative grant found | Indirect import, G; 48 PYZ modules | Use later-version permission for GPLv3 combination; preserve notices/license and applicable complete source/build materials. Original MIT/Apache possible; whole covered combination cannot be permissive-only. See §3. |
| gallery-dl (`gallery_dl`) | 1.32.17 / 1.32.19 | Local metadata GPL-2.0-only; copied 1.32.19 source specifies v2 without a later grant | Imported inside C, separate process from G | GPLv2 source/notices and combined CLI compatibility need resolution. MIT original GUI code is not inherently barred; Apache/GPLv3 code cannot simply be combined with GPLv2-only code without an applicable permission/boundary. See below. |
| requests | 2.34.2 / 2.34.2 | Apache-2.0; LICENSE and NOTICE inspected | Imported, G+C | Retain applicable notices, license, change notices if modified. Compatible GPLv3 path; GPLv2-only combination issue in C. |
| certifi | 2026.10.18 / 2026.10.19 | MPL-2.0 | Imported/data, G+C | Preserve notices and make covered source available as required. File-level copyleft does not automatically license whole GUI MPL. Review exact source/secondary-license provisions for combinations. |
| curl_cffi | 0.16.3 / 0.16.3 | MIT wrapper | Imported/native, G | Wrapper notices; curl/TLS/native components require their own inventory. No whole-bundle compatibility conclusion from MIT wrapper. |
| cffi | 2.1.1 / 2.1.1 | MIT-0 default, per-file exceptions | Imported/native, G+C | Default grant has no attribution condition; preserve exception terms and audit libffi/native content separately. Compatible permissive/GPLv3 path for cleared wrapper code. |
| pywebview | 6.2.1 / 6.2.1 | BSD-3-Clause wrapper | Imported/native bridge, G | BSD notices/non-endorsement; Microsoft DLL/SDK terms independent and unresolved. |
| imageio-ffmpeg | 0.6.0 / ? | BSD-2-Clause wrapper | G in old app; excluded by current GUI builders | Wrapper notices; embedded FFmpeg is GPL, not BSD. New exclusion not verified in a new artifact. |
| Pillow (`pillow`) | 13.0.0 / 13.0.0 | MIT-CMU wrapper and bundled third-party terms | Imported/native, G | Preserve wrapper terms; codec/font native source/license closure unverified. |
| yt-dlp-ejs | 0.8.0 / 0.8.0 | Unlicense AND MIT AND ISC, not an either/or choice | Embedded scripts, G; external JS runtime | Retain applicable MIT/ISC notices; inspect vendored portions. No JS runtime was found packaged; any future runtime is a new dependency to audit. |
| packaging | 26.3 / ? | Apache-2.0 OR BSD-2-Clause, expressly dual licensed | Imported, G+C | Choose and satisfy an available grant; record the BSD choice where needed for GPLv2 compatibility. This choice cannot fix requests' separate terms. |
| pyinstaller | 6.22.3 / 6.22.3 | GPL-2.0-or-later with specified bootloader/related-file exception; Apache-2.0 runtime hooks/fake-modules; isolated submodule additionally MIT | B, bootloader; build-utility modules also in old G | Review actual file scope. The exception does not mean every build-utility module is permissive. Current builders exclude unnecessary utility imports; unverified in a new binary. |
| pyinstaller-hooks-contrib | 2026.8 / ? | GPL-2.0-or-later build hooks; Apache-2.0 runtime hooks | B; runtime-hook provenance ? | Distinguish build-only hooks from copied runtime code. Preserve licenses required for actual redistributed files. |
| altgraph | 0.17.5 / ? | MIT | G through build utilities | Retain MIT notices; compatible with all four original-code candidates. |
| bottle | 0.13.4 / 0.13.4 | MIT | Imported, G | MIT notice duties; compatible candidates. |
| brotli | 1.2.0 / ? | MIT package | Imported/native, G+C | MIT notices; attest exact native source/version as well. |
| charset-normalizer | 3.5.2 / 3.5.2 | MIT | Imported, G+C | MIT notices; compatible candidates. |
| idna | 3.20 / 3.20 | BSD-3-Clause | Imported, G+C | BSD notices/non-endorsement; compatible candidates. |
| macholib | 1.16.4 / ? | MIT | G through build utilities | MIT notices; compatible candidates. |
| proxy_tools | 0.1.0 / ? | MIT declared in metadata; top-level license file missing locally | Imported, G | Retrieve exact upstream license/copyright evidence before notice completion; no blanket clearance from classifier. |
| pycparser | 3.11 / ? | BSD-3-Clause | Imported, G+C | BSD notices/non-endorsement; compatible candidates. |
| pycryptodomex | 3.24.1 / ? | BSD-2-Clause and Public Domain, file-dependent (not a blanket dual-license choice) | Imported/native, G+C | Preserve applicable BSD notices, distinguish public-domain files and native code. Exact per-file closure outstanding. |
| setuptools | 79.0.1 / ? | MIT plus separate vendored licenses | Imported, G+C; B | Retain MIT and each relevant vendor term; top-level MIT is not a vendor inventory. |
| typing_extensions | 4.16.0 / ? | PSF-2.0 | Imported, G+C | Preserve license/notices; compatible candidates for cleared files. |
| urllib3 | 2.8.0 / ? | MIT | Imported, G+C | MIT notices; compatible candidates. |
| websockets | 17.2 / 17.2 | BSD-3-Clause | Imported, G | BSD notices/non-endorsement; compatible candidates. |
| pip | 26.2.1 / not observed | MIT plus vendor terms | B; runtime presence not established | Build use alone does not establish app redistribution. Inventory vendors if copied/distributed. |
| pyobjc-core | 12.2.2 / ? | MIT metadata; top-level license file missing locally | Imported/native, G | Obtain exact license text and copyright evidence; OS frameworks independent. |
| pyobjc-framework-Cocoa | 12.2.2 / ? | MIT | Imported, G | MIT notices; OS frameworks referenced, not wholly redistributed. |
| pyobjc-framework-Quartz | 12.2.2 / not observed | MIT | Installed; mapped presence check inconclusive | Determine redistribution before assigning artifact obligations. |
| pyobjc-framework-Security | 12.2.2 / not observed | MIT metadata; top-level license file missing locally | Installed; mapped presence check inconclusive | Obtain exact upstream terms; determine actual copied files. |
| pyobjc-framework-UniformTypeIdentifiers | 12.2.2 / ? | MIT metadata; top-level license file missing locally | Imported, G | Obtain exact upstream terms/notices. |
| pyobjc-framework-WebKit | 12.2.2 / ? | MIT | Imported, G | MIT notices; Apple's OS implementation is separate. |

For these 34 installed distributions, 35 available top-level notice/license
file hashes matched their local wheel `RECORD` in the inspection. This is local
integrity evidence, **not** upstream signature verification, artifact/source
correspondence or proof of a complete redistribution notice set. The four
metadata-only gaps are identified above. No affirmative alternative license
was found except where listed; silence is not proof that an author could not
grant another permission.

No project-written patches to these Python packages were found in the inspected
build flow. Their distributed source is **not proven unmodified**: freezing and
version declarations do not establish that. Dependencies are installed rather
than vendored in original project source. Current builders copy gallery's
package source and license, and require supplied FFmpeg source material; they
do not establish complete source coverage for all frozen GUI/CLI dependencies.
The existing app's copied sources/notices do not prove complete corresponding
source. Upstream homepages and pip installation instructions alone are not a
verified binary source-delivery mechanism.

### Other redistributed and platform components

| Component | Evidence / terms | Unresolved requirement |
| --- | --- | --- |
| FFmpeg and compiled libraries | Separate executable; actual Mac 7.1 GPL copies, §4 | Exact replacement binary, all enabled components, source/build provenance and notices for each target. |
| CPython | Local 3.15.0; bundled framework/extensions; PSF family licenses | Exact artifact build, full license chain and included native components. A Python license is not a license for every extension. |
| Native curl/TLS/libffi, Pillow codecs and Python native libraries | Existing app has 150 native files; includes OpenSSL, JPEG/PNG/WebP/AVIF/TIFF/OpenJPEG, FreeType/HarfBuzz, SQLite, compression and X libraries | Sonames are not exact versions/licenses. Record source provenance, linking and terms per actual file; classify system/general-tool exceptions individually. See native register in DEPENDENCIES. |
| Microsoft WebView2/.NET/interop DLLs | Existing Mac app surprisingly includes multiple Windows/architecture DLLs; no current native Windows artifact inspected | Exact SDK/runtime version, redistribution grant/notice conditions and necessity; wrapper BSD license does not cover SDK. Windows pythonnet/clr-loader versions also not established on this Mac. |
| macOS frameworks / Windows OS components | OS WebKit/AppKit/VideoToolbox and WebView2/Media Foundation integration | Distinguish OS references from copied SDK DLLs; do not assume every copied runtime qualifies as a system library. |
| Offline fonts | 16 families, OFL texts and catalog/hash records in `ui/fonts/` | Preserve OFL/notices and any reserved-name/modification conditions; verify each final packaged file. Root code license does not relicense fonts. |
| NÜVEL brand kit and other artwork | Owner-supplied files; no public license/provenance grant established by possession | Confirm authorship/assignment/permission and intended code-license exclusions; old platform art/history needs review. |
| Frontend JavaScript | Five original modules plus generated font catalog; no tracked npm package/React/Electron project | Confirm original-code provenance, including copied snippets. Embedded EJS/native WebView material is still third-party. |

The frozen gallery CLI imports requests (Apache-2.0), while inspected gallery
terms grant GPLv2 only. ASF/FSF guidance identifies that license pairing as
incompatible for a covered combined work. This is a **HIGH unresolved
compatibility issue**, not proof that every separate executable is unlawful.
No additional permission resolving this exact combination was established.
Review upstream exceptions, provenance and the actual combined-work boundary;
obtain permission or a validated compatible packaging solution before release.
[ASF compatibility guidance](https://apache.org/licenses/GPL-compatibility.html).

Also review the generated `gallery_cli.py` entry in `build_gallery_tool.py`:
it imports gallery inside the CLI and has no explicit per-file license. If it
is copyrightable original code covered by a future GPLv3-only/Apache root
grant, that grant alone is not GPLv2-compatible. Owner-authorized MIT licensing
of that small original shim could address its own terms, **not** the requests
issue. Whether the three-line boilerplate needs a separate grant is a legal
scope question, not a confirmed infringement finding. No shim was changed.

## 3. mutagen resolution

### Verified facts and limits

- Installed and artifact-declared version: **1.48.1**. Local metadata says
  `GPL-2.0-or-later`. The source header expressly permits GPL v2 or any later
  version; the pinned upstream [project metadata](https://raw.githubusercontent.com/quodlibet/mutagen/release-1.48.1/pyproject.toml)
  and [source header](https://raw.githubusercontent.com/quodlibet/mutagen/release-1.48.1/mutagen/__init__.py)
  agree. Local COPYING SHA-256:
  `8177f97513213526df2cf6184d8ff986c675afb514d4e68a404010521b880643`.
- A COPYING containing GPL v2 text does **not** negate a source header's
  later-version grant. No permissive/commercial alternative license was found
  in the inspected package/upstream materials. Later GPL versions are not an
  alternative proprietary license.
- `requirements.txt` requests yt-dlp's `default` extra. Installed yt-dlp
  metadata lists mutagen for that extra. `yt_dlp/dependencies/__init__.py`
  attempts the import; `postprocessor/embedthumbnail.py` imports those
  dependencies and tag/artwork types. yt-dlp's PyInstaller hook explicitly
  includes mutagen. GUI root Python files have no direct mutagen imports.
- Fresh static inspection of the existing GUI PYZ found **48 mutagen modules**
  and version `(1, 48, 1)`; both dependency and thumbnail postprocessor code
  refer to mutagen. This verifies bundling/import paths, not every executed
  runtime path or a pristine upstream copy.
- `media_quality.py` configures extraction/conversion/QuickTime processing,
  without explicitly requesting EmbedThumbnail. This does not prove mutagen
  is unused in every inherited path, or that ignoring it removes redistribution
  obligations. No license conclusion relies on a tagging feature being called.

For planning, treat this in-process Python combination conservatively as a
covered combined program and satisfy a GPLv3 path, using mutagen's later-version
permission. Actual copyright scope across Python imports needs qualified review
where relied upon. GNU guidance permits GPL-compatible, more permissive terms
for individual modules while applying GPL to the covered whole; it is not a
court ruling about this particular application.
[GNU module guidance](https://www.gnu.org/licenses/gpl-faq.en.html#GPLModuleLicense).

### Options (estimates, not commitments)

| Option | Legal implications | Engineering / functionality | Maintenance / uncertainty |
| --- | --- | --- | --- |
| **A — keep, preferred** | GPLv3 compliance path available under the or-later grant. Propose GPL-3.0-only for original owned code; MIT/Apache originals remain possible with properly scoped GPL combined distribution. No third-party relicensing. | No mutagen runtime refactor; about 1–2 engineering days to document its exact source/notices and licensing scope, within a larger source-bundle task. Preserves current capabilities. | Lowest feature/upgrade disruption; source/notice duties recur each version. Requires ownership and combined-work review, plus independent CLI/native clearance. |
| B — replace if a real need is established | A verified permissive replacement could remove this particular GPL integration, but not other copyleft/native duties. | Investigate API/capability parity first, roughly 2–5 days prototype + 3–7 days cross-platform regressions. TinyTag is MIT but reads metadata; it is not a tag/artwork-writing drop-in. FFmpeg tagging is only a candidate after per-format validation and LGPL resolution. | New format/metadata compatibility burden; exact replacement/version/license must be audited. No functionality-neutral substitute has been demonstrated. |
| C1 — remove optional collection | Only removes this issue if no imports, vendored copies or frozen modules remain; does not alter licenses of dependencies retained. | Roughly 1–3 days dependency analysis + 2–4 days two-OS regression. Must control extras and PyInstaller hooks in a clean environment, then inspect final archives. Current lack of explicit EmbedThumbnail is a lead, not proof of safety. | yt-dlp upgrades can reintroduce imports/hooks. Need download, preview, audio/video/image and any tag/artwork coverage; no feature loss accepted without evidence. |
| C2 — isolate in its own tool | Separate program may change scope, but process boundaries alone are not a legal safe harbor; the GPL tool still needs its own source/notices. | Roughly 3–7 days IPC/error/lifecycle work plus native acceptance. May preserve tagging if designed/tested. | Adds a tool/protocol and packaging surface; no clear benefit for this portfolio objective. Review tight coupling and data exchange legally. |

The [TinyTag upstream description/license](https://github.com/tinytag/tinytag)
is evidence of a possible read-only component, not a recommendation to install
it. **No removal, replacement, isolated tool or alternative dependency was
implemented.** Option A meets the owner's function-preservation objective with
the smallest change; it does not guarantee immunity from legal claims.

## 4. FFmpeg LGPL requirements

### Actual current state

The previous audit's GPL finding is corroborated by unchanged exact binary
hashes in the installed Mac app. Version/configuration/license observations
below are from its earlier `-version`/`-L` evidence; this task rehashed the bytes,
not a new codec/startup run.

| Artifact | Version / observed configuration | SHA-256 / disposition |
| --- | --- | --- |
| `NÜVEL Studio.app/Contents/Frameworks/bin/ffmpeg` | 7.1, GPL v2-or-later banner, `--enable-gpl`, libx264/libx265 and other external libraries | `aff8eb0bd7d1c53c1a7f32d0545330dcbee762e893e66a29c58ff683e5b3bcff` — **not LGPL** |
| `Contents/Frameworks/imageio_ffmpeg/binaries/ffmpeg-macos-aarch64-v7.1` | Same version/GPL configuration findings | `48b1be93fb370a60a67e3196d7164e9bf5416eb1f84b7aefe747846a07373ef0` — **not LGPL** |
| Windows current standalone binary | Not available for inspection | **BLOCKED**; historical GPLv3+ report not independently verified here |
| Proposed LGPL replacement, either target | No reviewed candidate/provenance supplied | **BLOCKED**, never labeled compliant |

The current configuration has 19 `--enable-lib...` entries, plus options such
as `--enable-postproc`; review **all** configured code, not just x264/x265.
`--pkg-config-flags=--static` is evidence relevant to internal linking, not
proof of the full linkage/source closure. No `--enable-nonfree` was observed;
its absence does not cure enabled GPL code. Exact linked library versions,
patches, licenses and matching source remain unverified; see the enabled-library
register in [DEPENDENCIES.md](DEPENDENCIES.md).

FFmpeg's base grant is LGPL-2.1-or-later; optional GPL code changes the license
of the resulting FFmpeg work. A future build can be LGPL without making the
GUI LGPL. Upstream's suggested dynamic-linking checklist concerns **linking
against FFmpeg libraries**; it is not evidence that this subprocess application
must be redesigned to dynamically link libav.
[FFmpeg's own legal guidance](https://ffmpeg.org/legal.html).

### Common compliance checklist — both targets

- [ ] Identify exact FFmpeg release/commit, target, compiler/toolchain and every
  configured library. Record chosen license/version for each actual source;
  exclude incompatible code and GPL/nonfree configurations. Do not merely edit
  the manifest or copyright banner of the old executable.
- [ ] Establish provenance: source archives/commits and hashes, patches,
  configure command/environment, build scripts/logs and relevant link maps or
  equivalent closure evidence. Reproduce from those materials on a clean target
  environment; investigate unexplained differences. A manifest proves file
  identity, not which sources produced the binary. Bit-for-bit reproducibility
  is a useful project control, not a universal LGPL condition.
- [ ] Inspect the resulting binary's `-version`, `-buildconf`, `-L`, enabled
  codecs/encoders and native dependencies, alongside the actual build inputs.
  Audit disabled-by-default/autodetected code as well. No GPL or unknown
  non-system library may be accepted under the present project gate.
- [ ] Provide the exact corresponding source and required notices/license
  texts for FFmpeg and applicable linked components, including modifications
  and build/install materials required by their actual licenses. Identify
  legitimate system/general-tool exclusions precisely; permissive libraries
  do not all independently impose source disclosure.
- [ ] Choose and implement a legally sufficient delivery mechanism for the
  applicable LGPL version and distribution method. The present policy embeds
  source/build materials with the package. If using equivalent source download
  access instead, verify the relevant license conditions, matching version,
  availability and recipient access; a generic upstream URL is insufficient.
  Do not invent a written-offer alternative without checking the exact clause.
- [ ] Determine obligations for internally linked library combinations and any
  work linked to LGPL libraries. Supply required relinking/rebuilding materials
  and permissions where applicable; do not impose conflicting modification or
  reverse-engineering restrictions. A separate CLI does not by itself require
  original GUI object files solely because FFmpeg links internally.
- [ ] Include usable license/copyright notices, source-access instructions and
  component boundaries in packages/download documentation; review all language
  versions and other terms for contradictory restrictions.
- [ ] Hash the final redistributed executable/libraries/source bundle and map
  each artifact to its source. Scan the whole package for additional FFmpeg
  copies, including old imageio data. Preserve old app until candidate acceptance.

Applicable obligations depend on the actual work: LGPL-2.1 §4 addresses
library object/executable distribution; §§5–6 address works using/linking the
library and their conditions. Static linking is not categorically prohibited.
LGPLv3 is also an LGPL license, with its own requirements; `--enable-version3`
alone is not a synonym for GPL. Review the exact selected grant before using a
different license path.
[LGPL-2.1 text](https://raw.githubusercontent.com/FFmpeg/FFmpeg/n7.1/COPYING.LGPLv2.1).

### Current project controls — stricter than a universal legal rule

`ffmpeg_distribution.py` currently requires explicit `--disable-gpl`,
`--disable-nonfree`, `--disable-version3`, `--disable-autodetect`, a conservative
LGPL2-compatible library allowlist, hash coverage and source/license/build
roles in a manifest. It rejects x264/x265/fdk-aac and unknown library licenses.
`NUVEL_FFMPEG_BUNDLE` is mandatory; builders exclude imageio's GPL binary.
These checks were inspected in source, not passed by a new real LGPL build.

LGPL2-only policy, disabling autodetection, embedding source, codec choices and
native acceptance are project release controls. Do not describe all of them
as statutory/LGPL mandates. Conversely, passing those controls cannot prove
license grants, source correspondence or freedom from codec patent claims.
No gate is changed or weakened by this plan.

### Windows x64 checklist

- [ ] Produce a native PE x64 CLI and complete DLL/import inventory on Windows;
  record CRT/SDK/toolchain terms and distinguish OS-provided components from
  redistributed DLLs. Verify each copied library's actual version and license.
- [ ] Use a verified compatible source configuration; validate the app's current
  Media Foundation encoder path and supported resolutions/pixel formats,
  AAC audio, libmp3lame/MP3, remuxing, decode/playback and Unicode paths.
- [ ] Run `selected_bundle`/`verify_media`, GUI startup/bridge and real
  download/conversion tests on Windows. Inspect frozen archives for accidental
  GPL FFmpeg copies and unwanted build utilities. Test install/update/shutdown
  and permission/temp cleanup behavior. Do not replace tests with version checks.
- [ ] Ship the exact source/notices/materials with the chosen delivery route;
  hash final signed artifacts and retain evidence. Signing does not certify
  license compliance. No Windows acceptance is claimed from this Mac.

### macOS Apple Silicon checklist

- [ ] Produce ARM64 Mach-O CLI and inspect `otool -L`/load commands, bundled
  dylibs and any undeclared Homebrew/developer absolute paths. Audit SDK/framework
  references separately from redistributed libraries.
- [ ] Validate the configured VideoToolbox H.264 path, required resolutions,
  pixel formats, AAC, MP3 and remux/decode/playback on appropriate hardware.
  Prior `-12908` codec failure is unresolved evidence, not LGPL acceptance or
  an established diagnosis of the app/host.
- [ ] Run source-bearing bundle verification, native LaunchServices startup,
  bridge, downloads and Unicode output/update round trips. Prior LaunchServices
  `-10827` and gallery semaphore failures do not establish their root cause.
- [ ] Inspect the complete signed `.app` for duplicate FFmpeg/native content;
  verify install names, notices, source accessibility and reasonable rebuild/
  replacement/re-signing instructions. Rehash after signing and bind both input
  and final hashes to evidence. Notarization/Gatekeeper checks are separate
  release-distribution controls, not proof of LGPL compliance.

No candidate was downloaded, substituted, built, installed or tested in this
task. Existing artifacts are evidence of the gap, not release candidates.

## 5. Main project license comparison and recommendation

This comparison applies to **original material the owner can license**.
Third-party licenses remain in force. Whether particular components form a
covered combined work must be assessed separately from merely sharing an
installer. References are license texts/licensor guidance, not jurisdictional
legal opinions.

| Candidate | Original code and community | Effect with current graph | Distribution / commercial implications |
| --- | --- | --- | --- |
| MIT | Simple permissive grant; notices retained; contributions can use the same terms. No express contributor patent grant comparable to Apache. | Compatible with a GPLv3 combined-work path for mutagen. Does not permit GPL dependencies/combined covered work to be distributed MIT-only. MIT shim could be GPLv2-compatible; other CLI issues remain. | Original source can be reused in closed/commercial products subject to other components' terms. No source duty from MIT itself; GPL/MPL/LGPL duties still apply where triggered. |
| Apache-2.0 | Permissive with express contributor patent grant/termination and notice/change conditions; suitable for broad contribution/reuse. | Compatible GPLv3 path for mutagen; not a general GPLv2-only combination solution. Original GUI can have Apache terms with a GPL-covered combined release. | Retain license/required notices and mark modifications as applicable; no general source duty from Apache itself. Commercial/closed reuse possible within all relevant terms. |
| **GPL-3.0-only — preferred** | Known version of copyleft terms; incoming contributions should explicitly use that scope. Do not promise Apache-style permissive reuse. | Aligns original GUI grant with conservative mutagen GPLv3 combined-work handling. Does not upgrade gallery v2-only, clear SDKs or replace LGPL source obligations. | Covered conveyance carries GPL source/notice/rights duties; private use is different from conveyance. Commercial sale is allowed. Third-party original notices remain. |
| GPL-3.0-or-later | Same v3 starting point; recipients may elect a future FSF GPL version. More future compatibility flexibility, less fixed-term predictability for owner/contributors. | Also supports mutagen path; does not grant GPLv2 or relicense third-party code. Future-license permission cannot be presumed for other components. | Current GPLv3 distribution duties still need satisfaction. Commercial use allowed; downstream later-version choice cannot simply be recalled for grants already made. |

MIT and Apache are genuine options for original source. The recommendation
for GPL-3.0-only instead rests on the owner's priorities: retain working
dependencies, encourage study/contribution, and communicate a consistent
copyleft distribution strategy without a replacement project. Fixing a known
license version makes review bounded; it is not proof that GPL-only is legally
safer in all circumstances. If the owner instead prioritizes permissive reuse,
Apache-2.0 original code with clearly documented GPL combined distribution is
a viable alternative after the same dependency review.

Mutagen's **or-later** grant permits the GPLv3 route; it does not require
the original project itself to say or-later. Conversely, choosing GPLv3 does
not cure GPLv2-only/Apache combinations. A separate GPLv2-compatible grant for
any copyrightable gallery shim must be scoped explicitly if needed.

Sources: [MIT text](https://opensource.org/license/mit),
[Apache-2.0 text](https://www.apache.org/licenses/LICENSE-2.0),
[GNU GPLv3 text](https://www.gnu.org/licenses/gpl-3.0.html),
[GNU compatibility/module guidance](https://www.gnu.org/licenses/gpl-faq.en.html#GPLModuleLicense).
These licenses all allow commercial use; “free portfolio project” does not
mean a noncommercial license or exemption from third-party obligations.

**No license adoption occurs in this document.** Ownership/assignment and
owner approval must precede a separately authorized LICENSE change. Existing
proprietary grants/history, third-party notices and trademark rights must be
described accurately. A GitHub visibility switch is not an open-source grant.

## 6. Public source readiness — BLOCKED

Before publishing source as an open-source portfolio project:

1. Confirm ownership/permissions for inherited code, contributions, snippets
   and brand assets; document excluded third-party material and any narrowly
   licensed CLI shim. Public access cannot grant rights the owner lacks.
2. Owner selects exact license/version/scope. In a separately authorized change,
   install its complete text and consistent README/contribution terms, retaining
   third-party notices. Root LICENSE remains proprietary today.
3. Review tracked files **and the intended public Git history**, including
   artwork, author identifiers, personal paths, credentials and previously
   distributed files. Prior heuristic secret-scan success is not a fresh or
   exhaustive clearance. Redact/revoke any confirmed secret with an agreed
   history strategy; do not silently rewrite legitimate work.
4. Preserve licenses/provenance of already redistributed source assets/fonts
   and any third-party code. State dependency boundaries and binary blockers;
   do not advertise the repository license as covering the entire installer.
5. Review documentation for unverified compliance/affiliation claims and make
   public contribution/security contact instructions consistent with ownership.

Source redistribution can itself carry third-party notice/license and modified
source obligations; they are not universally binary-only. Merely referring to
an external package in requirements does not mean its binary is redistributed
in the repository. If publishing vendored/copied source or generated tools,
review those actual files and combinations too.

**Not a legal condition for public original source:** a successful Windows
installer build, Mac notarization, hardware codec tests or a replacement FFmpeg
binary that is not being distributed. Such items are additional binary release
gates. Source publication can be authorized independently once the above source
issues are resolved; do not imply it requires completing every binary task.

## 7. Public binary readiness — BLOCKED

Additional to the source issues, distributing a frozen app/installer requires
review of the actual redistributed files and covered works: GUI interpreter,
Python packages, CLI interpreter/components, FFmpeg and its internally linked
libraries, SDK/DLLs, fonts/assets and any JS runtime. Free distribution and
separate executables do not remove these components' conditions.

Required next evidence includes exact version/hash SBOMs for both targets,
license grants/compatibility decisions, complete applicable corresponding
source/build/notice delivery, and final artifact verification. GNU aggregation
guidance distinguishes independent programs from a larger combined program;
sharing an installer alone does not resolve that analysis.
[GNU aggregation guidance](https://www.gnu.org/licenses/gpl-faq.en.html#MereAggregation).

Legal clearance is necessary but separate from internal technical gates:
native startup, bridge/fonts/engines, clean install/update, codecs, Unicode
paths, permissions, cleanup/shutdown and unresolved prior test-environment
errors. Existing test history remains in [AUDIT.md](AUDIT.md); it is not new
acceptance evidence. No release is authorized by a green test run alone.

## 8. Prioritized implementation roadmap

Estimates are engineering person-days, exclude external counsel/permission
waiting time, and may change after evidence is obtained. Severity denotes
release risk, not a claim of established infringement. No CRITICAL licensing
defect is asserted from the available evidence.

| Priority / severity | Evidence and affected files | Recommended action / effort | Dependencies | Acceptance criteria |
| --- | --- | --- | --- | --- |
| P0 HIGH — license/ownership | Proprietary `LICENSE`; inherited source and `assets/branding/` rights not fully attested | Owner records ownership, asset permissions and exact code/license scope; separately authorize GPL-3.0-only adoption, with shim carveout if needed. 0.5–2 days + owner review | None; required for open-source grant | Written decision, full approved text, exclusions and contribution terms agree; no third-party relicensing claim. |
| P0 HIGH — gallery combination | `build_gallery_tool.py`, copied 1.32.19 source, requests LICENSE, frozen C | Verify exact terms/permissions and combined scope with upstream/counsel; select compatible permitted solution without silently removing image support. Review generated shim grant. 1–3 days investigation; implementation estimate after decision | License/provenance evidence; permission/legal review | Documented valid permission/compatibility path for every internal component and original shim; frozen CLI and source/notice package match it. GPLv3 root alone is not acceptance. |
| P0 HIGH — FFmpeg | Existing two GPL Mac copies; `ffmpeg_distribution.py`, both native builders, `legal/FFMPEG-LGPL.md` | Later task: create/procure verified LGPL2-policy bundles using §4 checklists; preserve current app. Approximately 3–7 days per OS, partly parallel, plus provenance acquisition | Chosen library/source inventory and target builders available | Both exact bundles pass unchanged gates and human source/license/provenance review; no GPL/nonfree/unknown copied component; final hashes and delivered sources match. |
| P0 HIGH — public-history/assets | Root source, `ui/fonts/`, branding, intended Git history | Owner/provenance review and repeat scoped secret/privacy scan before public visibility; resolve confirmed issues without unauthorized history rewrite. 1–3 days | Owner decisions for removals/relicensing | Documented reviewed commit range/files, asset grants/OFL notices and disposition of all findings; no unresolved secret or rights blocker. |
| P1 HIGH — complete source/notice delivery | `build_macos.py`, `build_windows.py`, `build_gallery_tool.py`, `THIRD_PARTY_NOTICES.md`, frozen G/C | Capture exact packages/interpreters, source archives/patches/build scripts and license/notice files; design license-specific delivery and recipient instructions. 2–5 days | License scope, gallery decision, native inventory | Clean recipient can obtain matching complete required materials for each final binary without private credentials; documented system/general-tool exclusions and version correspondence. |
| P1 HIGH — native/SDK closure | 150 old-app native files; Windows-only Python/.NET components, curl/Pillow/SSL DLLs, pywebview data | Inventory exact source/version/linkage and terms, including Microsoft redistributables and vendor files; confirm four metadata-only license gaps. 2–5 days/target, external evidence may dominate | Target environments/vendor evidence | Each copied file maps to a grant and duties; unresolved grants block release; OS references distinguished from copied DLLs. |
| P1 MEDIUM — dependency drift | Ranged `requirements.txt`; environment/app yt-dlp, gallery, certifi versions differ | Produce reviewed per-target resolved versions/hashes and source mapping in a later authorized engineering task; retain needed optional features. 1–2 days | Compatibility decisions and native builds | Repeat clean resolution/build yields reviewed inventory; package metadata is checked against actual frozen contents. No stale local pip version advertised as artifact version. |
| P1 MEDIUM — unnecessary collection | Old GUI includes PyInstaller utilities and imageio data; builders now exclude them | Verify the exclusions on new archives, preserving required bootloader/runtime hooks and their scoped notices. 0.5–1 day/target | Real compliant candidate builds | No unwanted utility/imageio FFmpeg modules/data; required runtime files identified and properly licensed. No assumption all PyInstaller files share one exception. |
| P1 MEDIUM — native acceptance | Prior LaunchServices/VT/semaphore failures, missing Tk and loopback bind errors; build/native test scripts and CI | Execute unchanged meaningful gates in appropriate Windows/macOS environments; diagnose failures and preserve original app until accepted. 1–3 days/target initially, fixes unknown | Candidate source/notice bundles and supported environments | Native startup/bridge/fonts/engines/download/conversion/install/update/Unicode/cleanup pass with real receipts; platform skips/errors reported, no disabled test gate. Technical acceptance is distinct from legal review. |
| P2 MEDIUM — media/patent/service review | yt-dlp/EJS, authentication paths, platform names and codecs | Qualified jurisdiction-specific review of anti-circumvention, content permissions, service terms, patents and marks; keep operational safeguards. Engineering preparation 1–2 days; legal effort external | Intended distribution territories/use cases | Written decisions and documented residual risk; no claim disclaimers or LGPL guarantee media legality. |

Release workflow changes, lockfiles, source archives, code patches and LICENSE
adoption are **future work**, not performed by this documentation-only task.
Existing security/compliance/self-test gates must remain enabled. Public source
and public binaries require separate owner authorization; nothing here grants
permission to push, publish or change visibility.

### Validation performed for this resolution

- Read-only local metadata/license/RECORD inspection; pinned mutagen upstream
  cross-check; static PyInstaller archive/version/import inspection.
- SHA-256 recheck of both installed-app FFmpeg copies against prior evidence.
- UTF-8 decoding/local document-link checks and `git diff --check` passed.
  Protected-file hashes are checked against the task-start snapshot, including
  root LICENSE and the installed primary FFmpeg; completion results are reported
  separately. No application
  Python/JavaScript suite, native startup, media test, new FFmpeg acceptance,
  Windows test or remote release inspection was executed in this task.

## 9. Unresolved questions for qualified legal review

1. Combined-work scope for this actual Python import graph and frozen gallery
   program; GPLv2-only/Apache-2.0 permissions/exceptions, and the generated shim.
2. Ownership/assignment of inherited code and brand assets; ability to grant
   the chosen license to all intended original files and accept contributions.
3. Actual native/SDK terms and any applicable system-library exclusions; scope
   of PyInstaller exceptions for each redistributed file, not its name alone.
4. Exact LGPL version, linkage and distribution route obligations, including
   source/relinking materials and any applicable installation-information rights.
   Signing/security should not add restrictions conflicting with granted rights.
5. Codec patent obligations and distribution jurisdictions; LGPL or a platform
   encoder is not a general patent clearance.
6. Platform contractual terms, authorized authentication/content access,
   anti-circumvention treatment of extractor/player-challenge behavior, copyright
   and trademark/brand permissions. Public availability is not a license to copy.

Resolve these with facts and appropriate advice. Neither this recommendation,
public source availability nor a disclaimer guarantees legality or protection
from lawsuits.


## GPL-3.0-only implementation file list

This task modified **107 existing files** and added **2 files**. The list below is exhaustive for this licensing task, distinct from pre-existing dirty-tree changes. Source-file changes are solely the two-line license/copyright notice plus comment formatting; executable bodies are byte-for-byte preserved.

### License, scope and brand

- [LICENSE](../LICENSE)
- [BRAND-NOTICE.md](../BRAND-NOTICE.md)
- [COPYRIGHT](../COPYRIGHT)

### Documentation

- `BUILD-VERIFICATION.md` (removed after the Rust rewrite; see Git history)
- [CONTRIBUTING.md](../CONTRIBUTING.md)
- [README.md](../README.md)
- [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)
- [assets/branding/README.md](../assets/branding/README.md)
- [legal/AUDIT.md](../legal/AUDIT.md)
- [legal/DEPENDENCIES.md](../legal/DEPENDENCIES.md)
- [legal/FFMPEG-LGPL.md](../legal/FFMPEG-LGPL.md)
- [legal/FREEWARE-PERMISSION-DRAFT.md](../legal/FREEWARE-PERMISSION-DRAFT.md)
- [legal/LICENSE-RECOMMENDATION.md](../legal/LICENSE-RECOMMENDATION.md)
- [legal/LICENSE-RESOLUTION.md](../legal/LICENSE-RESOLUTION.md)
- [legal/RELEASING.md](../legal/RELEASING.md)

### Comment-only source headers

- [.github/workflows/release.yml](../.github/workflows/release.yml)
- [.github/workflows/security-audit.yml](../.github/workflows/security-audit.yml)
- [.github/workflows/tests.yml](../.github/workflows/tests.yml)
- [app_uninstall.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/app_uninstall.py)
- [app_updates.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/app_updates.py)
- [app_version.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/app_version.py)
- [artifact_audit.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/artifact_audit.py)
- [branding.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/branding.py)
- [build_brand_icons.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/build_brand_icons.py)
- [build_gallery_tool.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/build_gallery_tool.py)
- [build_macos.command](../build_macos.command)
- [build_macos.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/build_macos.py)
- [build_platform_icons.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/build_platform_icons.py)
- [build_windows.bat](../build_windows.bat)
- [build_windows.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/build_windows.py)
- [check_macos.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/check_macos.py)
- [create_windows_launcher.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/create_windows_launcher.py)
- [dependency_audit.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/dependency_audit.py)
- [desktop_launcher.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/desktop_launcher.py)
- [diagnostics.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/diagnostics.py)
- [download_engine.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/download_engine.py)
- [ffmpeg_distribution.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/ffmpeg_distribution.py)
- [font_assets.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/font_assets.py)
- [glass_app.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/glass_app.py)
- [image_download.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/image_download.py)
- [image_quality.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/image_quality.py)
- [install.bat](../install.bat)
- [install_macos.command](../install_macos.command)
- [legacy_tk.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/legacy_tk.py)
- [macos_distribution.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/macos_distribution.py)
- [media_quality.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/media_quality.py)
- [mp4_compatibility.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/mp4_compatibility.py)
- [native_materials.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/native_materials.py)
- [nuvel_studio.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/nuvel_studio.py)
- [output_names.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/output_names.py)
- [platform_runtime.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/platform_runtime.py)
- [release_client.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/release_client.py)
- [release_tools.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/release_tools.py)
- [repository_audit.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/repository_audit.py)
- [secure_http.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/secure_http.py)
- [start.bat](../start.bat)
- [start_macos.command](../start_macos.command)
- [tests/test_app_uninstall.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_app_uninstall.py)
- [tests/test_app_updates.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_app_updates.py)
- [tests/test_appearance.cjs](../tests/test_appearance.cjs)
- [tests/test_artifact_audit.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_artifact_audit.py)
- [tests/test_brand_packages.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_brand_packages.py)
- [tests/test_build_gallery_tool.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_build_gallery_tool.py)
- [tests/test_dependency_audit.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_dependency_audit.py)
- [tests/test_desktop_launcher.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_desktop_launcher.py)
- [tests/test_diagnostics.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_diagnostics.py)
- [tests/test_download_ui.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_download_ui.py)
- [tests/test_ffmpeg_distribution.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_ffmpeg_distribution.py)
- [tests/test_font_assets.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_font_assets.py)
- [tests/test_fonts.cjs](../tests/test_fonts.cjs)
- [tests/test_glass_app.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_glass_app.py)
- [tests/test_i18n.cjs](../tests/test_i18n.cjs)
- [tests/test_image_download.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_image_download.py)
- [tests/test_macos_distribution.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_macos_distribution.py)
- [tests/test_media_quality.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_media_quality.py)
- [tests/test_mp4_compatibility.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_mp4_compatibility.py)
- [tests/test_native_materials.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_native_materials.py)
- [tests/test_output_names.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_output_names.py)
- [tests/test_platform_directory.cjs](../tests/test_platform_directory.cjs)
- [tests/test_platform_registry.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_platform_registry.py)
- [tests/test_platform_runtime.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_platform_runtime.py)
- [tests/test_release_compliance.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_release_compliance.py)
- [tests/test_repository_audit.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_repository_audit.py)
- [tests/test_secure_http.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_secure_http.py)
- [tests/test_snapshot_polling.cjs](../tests/test_snapshot_polling.cjs)
- [tests/test_studio_metadata.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_studio_metadata.py)
- [tests/test_theme.cjs](../tests/test_theme.cjs)
- [tests/test_ui_preferences.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_ui_preferences.py)
- [tests/test_update_bootstrap.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_update_bootstrap.py)
- [tests/test_update_project.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_update_project.py)
- [tests/test_windows_build.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_windows_build.py)
- [tests/test_windows_distribution.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/tests/test_windows_distribution.py)
- [tests/test_workspace.cjs](../tests/test_workspace.cjs)
- [ui/appearance.js](../ui/appearance.js)
- [ui/fonts.js](../ui/fonts.js)
- [ui/i18n.js](../ui/i18n.js)
- [ui/studio.css](../ui/studio.css)
- [ui/studio.js](../ui/studio.js)
- [ui/theme.js](../ui/theme.js)
- [ui_preferences.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/ui_preferences.py)
- [uninstall.bat](../uninstall.bat)
- [uninstall_macos.command](../uninstall_macos.command)
- [update.bat](../update.bat)
- [update_bootstrap.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/update_bootstrap.py)
- [update_credentials.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/update_credentials.py)
- [update_installer.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/update_installer.py)
- [update_macos.command](../update_macos.command)
- [update_project.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/update_project.py)
- [windows_distribution.py](https://github.com/Lumin0usX/nuvel-studio/blob/00b9ed286d3a6fac55895968f41eadcad3b3442f/windows_distribution.py)
