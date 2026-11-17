# Dependency and licensing inventory

Snapshot collected 2026-10-31–2026-11-01, baseline `edc6736`. **Not a distribution clearance.**

Owner decision update (2026-11-01): original project-owned code is now
**GPL-3.0-only**, Copyright © 2026 Lumin0usX; see [COPYRIGHT](../COPYRIGHT).
No dependency grant/version, font notice, SDK term or source obligation changes.
Mutagen remains GPL-2.0-or-later; the frozen gallery/requests combination,
generated shim and FFmpeg/native source/notice blockers remain active. The JSON
inventory is historical evidence, not an assertion that this decision relicenses
its packages. The subsequent source-publication review is **BLOCKED** by the
remaining rights/history decisions; both binary targets remain **BLOCKED**.

Implementation follow-up (2026-11-01): no dependencies were upgraded, removed
or relicensed. Current gallery/requests LICENSE and NOTICE hashes are recorded
in `dist/licensing-remediation-20261101/gallery-licenses.json`. The unresolved
frozen combination now blocks building/collecting/publishing; it is not cleared.
Fresh static native/container inventory found 153 files in the existing Mac
app (different scope from the 150-native-file scan below). All remain unverified
for source/license provenance; counts do not certify compliance. Five actual
FFmpeg probes, architecture, deployment load commands and dylib references are
recorded in `existing-ffmpeg.json` in the same ignored directory. No Windows
artifact or LGPL candidate was retrieved. See [implementation results](AUDIT.md#implementation-follow-up--2026-11-01).

Versions below come from the local Python 3.15 build environment. Bundled version evidence is either copied package metadata or a statically inspected declared constant in PYZ (no module execution). Module presence alone proves redistribution, not version; neither declaration proves unmodified source/provenance. Windows has no current standalone artifact here; its native/transitive versions are BLOCKED. No dependency was silently replaced.

| Dependency | Environment version | Declared license | Observed in existing Mac artifact | Bundled version evidence |
| --- | --- | --- | --- | --- |
| altgraph | 0.17.5 | MIT | GUI PYZ | UNVERIFIED |
| bottle | 0.13.4 | MIT | GUI PYZ | 0.13.4 (declared PYZ constant; not provenance attestation) |
| brotli | 1.2.0 | MIT | GUI PYZ; gallery CLI PYZ | UNVERIFIED |
| certifi | 2026.10.18 | MPL-2.0 | GUI PYZ; gallery CLI PYZ | 2026.10.19 |
| cffi | 2.1.1 | MIT-0 | GUI PYZ; gallery CLI PYZ | 2.1.1 (declared PYZ constant; not provenance attestation) |
| charset-normalizer | 3.5.2 | MIT | GUI PYZ; gallery CLI PYZ | 3.5.2 (declared PYZ constant; not provenance attestation) |
| curl_cffi | 0.16.3 | MIT | GUI PYZ | 0.16.3 |
| gallery_dl | 1.32.17 | GPL-2.0-only | gallery CLI PYZ | 1.32.19 (declared PYZ constant; not provenance attestation) |
| idna | 3.20 | BSD-3-Clause | GUI PYZ; gallery CLI PYZ | 3.20 (declared PYZ constant; not provenance attestation) |
| imageio-ffmpeg | 0.6.0 | BSD-2-Clause | GUI PYZ; GPL FFmpeg data also present in old app; excluded from future GUI builds | UNVERIFIED |
| macholib | 1.16.4 | MIT | GUI PYZ | UNVERIFIED |
| mutagen | 1.48.1 | GPL-2.0-or-later | GUI PYZ | 1.48.1 (declared PYZ constant; not provenance attestation) |
| packaging | 26.3 | Apache-2.0 OR BSD-2-Clause | GUI PYZ; gallery CLI PYZ | UNVERIFIED |
| pillow | 13.0.0 | MIT-CMU | GUI PYZ | 13.0.0 |
| pip | 26.2.1 | MIT | Not observed by mapped PYZ/module metadata check; not proof of absence | UNVERIFIED |
| proxy_tools | 0.1.0 | MIT | GUI PYZ | UNVERIFIED |
| pycparser | 3.11 | BSD-3-Clause | GUI PYZ; gallery CLI PYZ | UNVERIFIED |
| pycryptodomex | 3.24.1 | BSD-2-Clause and Public Domain, per-file | GUI PYZ; gallery CLI PYZ | UNVERIFIED |
| pyinstaller | 6.22.3 | GPL-2.0-or-later with bootloader exception; review per-file scope; Apache-2.0 runtime hooks/fake-modules; isolated submodule additionally MIT | GUI PYZ; build-utility modules unexpectedly present in old GUI; excluded from future GUI builds | 6.22.3 (declared PYZ constant; not provenance attestation) |
| pyinstaller-hooks-contrib | 2026.8 | GPL-2.0-or-later build hooks; Apache-2.0 runtime hooks | runtime-hook provenance requires review | UNVERIFIED |
| pyobjc-core | 12.2.2 | MIT | GUI PYZ | UNVERIFIED |
| pyobjc-framework-Cocoa | 12.2.2 | MIT | GUI PYZ | UNVERIFIED |
| pyobjc-framework-Quartz | 12.2.2 | MIT | Not observed by mapped PYZ/module metadata check; not proof of absence | UNVERIFIED |
| pyobjc-framework-Security | 12.2.2 | MIT | Not observed by mapped PYZ/module metadata check; not proof of absence | UNVERIFIED |
| pyobjc-framework-UniformTypeIdentifiers | 12.2.2 | MIT | GUI PYZ | UNVERIFIED |
| pyobjc-framework-WebKit | 12.2.2 | MIT | GUI PYZ | UNVERIFIED |
| pywebview | 6.2.1 | BSD-3-Clause (wrapper; not every native DLL) | GUI PYZ | 6.2.1 |
| requests | 2.34.2 | Apache-2.0 | GUI PYZ; gallery CLI PYZ | 2.34.2 (declared PYZ constant; not provenance attestation) |
| setuptools | 79.0.1 | MIT; vendored components have separate licenses | GUI PYZ; gallery CLI PYZ | UNVERIFIED |
| typing_extensions | 4.16.0 | PSF-2.0 | GUI PYZ; gallery CLI PYZ | UNVERIFIED |
| urllib3 | 2.8.0 | MIT | GUI PYZ; gallery CLI PYZ | UNVERIFIED |
| websockets | 17.2 | BSD-3-Clause | GUI PYZ | 17.2 |
| yt-dlp | 2026.8.19 | Unlicense | GUI PYZ | 2026.10.26 |
| yt-dlp-ejs | 0.8.0 | Unlicense AND MIT AND ISC | GUI PYZ | 0.8.0 |

## Integration and obligations

- yt-dlp and its default optional dependencies run inside the GUI Python interpreter. `mutagen` 1.48.1 is GPL-2.0-or-later: installed metadata and its explicit v2-or-later source header agree with pinned upstream. Fresh static inspection found 48 mutagen modules and declared version 1.48.1 in the existing GUI PYZ, including import references from yt-dlp dependencies/thumbnail processing. No direct root application Python import was found. `media_quality.py` does not explicitly configure EmbedThumbnail; that is not proof all inherited paths are unused, and does not eliminate redistribution obligations. The Unlicense of yt-dlp does not replace mutagen's license.
- Mutagen's later-version grant permits a GPLv3 compliance path for a covered combination. **It does not categorically bar MIT or Apache-2.0 licensing of independently owned original code.** The original permissive grant and GPL-covered combined distribution must be scoped separately; neither allows relicensing mutagen permissively. Actual combined-work scope needs legal review. See [LICENSE-RESOLUTION.md](LICENSE-RESOLUTION.md).
- gallery-dl is a separate frozen CLI. The GUI excludes its module; CLI PYZ confirms gallery, requests, urllib3, certifi, Cryptodome and other components. Copied gallery Python source alone is not the complete corresponding source of this executable. GPLv2-only/Apache-2.0 combination questions require review; subprocess separation does not settle internal CLI compatibility.
- PyInstaller bootloader exception must be read in scope. The old GUI also contains the actual `PyInstaller` build-utility package. Both GUI builders now exclude it and the yt-dlp build-support package; that change has not yet been verified in a new binary. Runtime hooks and loader files still need their own notices.
- Apply each actual grant: MIT/BSD/Apache/ISC components have applicable notice conditions, while cffi's default MIT-0 and Unlicense do not impose the same attribution condition (per-file exceptions still matter). MPL obligations attach to covered files; do not automatically apply MPL to the entire GUI. GPL components require applicable matching source/build materials and distribution permissions; source redistribution can also carry conditions. Check every component rather than applying the wrapper license to the whole package.
- imageio-ffmpeg remains a source-development dependency only for future builds. Its wrapper is BSD-2-Clause, but its inspected FFmpeg executables are GPL. No replacement LGPL bundle is present.
- `pip-audit==2.10.1` is new CI/audit tooling (Apache-2.0), not an app runtime addition; it has not been installed/run here because shell DNS fails. Its own dependencies are outside this pre-install inventory.
- Current source requires certifi >=2026.10.19 for trust-store compatibility. The unchanged local environment has 2026.10.18 (the upstream security-fix version), while the existing app has 2026.10.19. Do not report the environment as refreshed.

The machine-readable [inventory](dependency-inventory.json) is the earlier snapshot of integration, observed redistribution and generic obligation/compatibility fields; it has not been revised in this documentation-only follow-up. The qualifications below and in LICENSE-RESOLUTION.md govern the current assessment, including MIT-0/per-file distinctions. Full environment evidence and 99 copied notice files are in the ignored audit directory. They are not automatically a complete app SBOM.

### License verification limits (2026-11-01 follow-up)

Thirty-five available top-level notice/license file hashes for the 34 local
distributions were checked against their wheel RECORD and matched. This verifies local
consistency, not upstream authenticity, exact frozen versions or source/build
provenance. `proxy_tools`, `pyobjc-core`, `pyobjc-framework-Security` and
`pyobjc-framework-UniformTypeIdentifiers` declare MIT in metadata but lack a
top-level license file in this installation; exact upstream notice evidence is
still needed. Packaging's inspected LICENSE expressly offers Apache-2.0 **or**
BSD-2-Clause. EJS's AND expression is cumulative, not a choice.

No project-written dependency patches were found in the inspected build flow;
unmodified artifact provenance has not been attested. Current builders copy
gallery package source and require supplied FFmpeg sources, not the complete
source of every frozen GUI/CLI component. The ignored notice/source collection
is not automatically delivered to recipients. Detailed per-component obligations,
compatibility qualifications and source-delivery gaps are in
[LICENSE-RESOLUTION.md](LICENSE-RESOLUTION.md#2-verified-dependency-matrix).

The generated gallery CLI entry has no explicit per-file grant. If copyrightable,
review its compatibility with GPLv2-only gallery when selecting a future root
license; an owner-approved compatible shim grant would not fix requests' separate
Apache-2.0 issue. No dependency or generated entry was changed in this follow-up.

## Native executables, runtimes and libraries

| Component | Evidence / integration | License and release status |
| --- | --- | --- |
| FFmpeg | Separate subprocess; env 7.1 and two old-app copies inspected with -version/-L/SHA-256. No linking of FFmpeg libraries into GUI found. FFmpeg itself links libraries internally. | GPL-2.0-or-later banner and --enable-gpl, x264/x265 in both app copies. LGPL replacement/source/provenance BLOCKED on both OS. See [migration](FFMPEG-LGPL.md). |
| CPython | Local 3.15.0, packaged framework/native extension files. Complete exact packaged runtime build/source not independently attested. | PSF license plus bundled libraries; runtime/native source and notices need separate inventory. |
| OpenSSL | Local Python reports OpenSSL 4.0.3; app includes libssl.4/libcrypto.4. Soname alone is not exact packaged-version proof. | Exact packaged build/license/materials require review; do not infer from Python license. |
| pywebview Win32/.NET bridge | Existing Mac package includes WebBrowserInterop x64/x86, WebView2 Core/WinForms and 3 WebView2Loader DLL architectures. Windows native app not present. | Exact SDK versions, licenses and redistribution terms BLOCKED; BSD wrapper license is not sufficient evidence for each DLL. |
| macOS WebKit/AppKit/Security / VideoToolbox | Uses OS frameworks via PyObjC/FFmpeg. System frameworks are referenced rather than copied wholesale. | System SDK terms and any framework redistribution exceptions still require review. VideoToolbox acceptance failed -12908 here. |
| Windows Edge WebView2, .NET, Media Foundation | Required by source/build configuration; Windows native validation not executed on this Mac. | OS/SDK terms and exact copied DLLs need review; do not assume a system-library exemption for redistributed DLLs. |
| yt-dlp EJS / JS runtimes | Bundles EJS scripts; yt-dlp defaults to external Deno. No deno/node/bun/qjs in this shell PATH and no runtime packaging was found. | EJS Unlicense AND MIT AND ISC. Runtime supply/versions and affected YouTube paths need native acceptance; no runtime silently added. |
| Git / GitHub CLI | External developer/source-update or manual release tools, not application media engines. | No evidence they are copied by current builders. Source updater/manual publisher remains subject to operator authorization. |

The existing app has 150 native files and 27 notice-named files in this scan. Counts are evidence, not proof of completeness. Exact relative paths, SHA-256 and `otool -L` results are in `dist/public-audit-20261031/local-app.json`.

Native dylib filenames observed (sonames, not certified upstream versions):

```text
libXau.6.dylib
libavif.16.4.2.dylib
libbrotlicommon.1.2.0.dylib
libbrotlidec.1.2.0.dylib
libcrypto.4.dylib
libfreetype.6.dylib
libharfbuzz.0.dylib
libjpeg.62.4.0.dylib
liblcms2.2.dylib
liblzma.5.dylib
libmpdec.4.dylib
libopenjp2.2.5.4.dylib
libpng16.16.dylib
libsharpyuv.0.dylib
libsqlite3.dylib
libssl.4.dylib
libtiff.6.dylib
libwebp.7.dylib
libwebpdemux.2.dylib
libwebpmux.3.dylib
libxcb.1.1.0.dylib
libz.1.3.1.zlib-ng.dylib
libzstd.1.dylib
```

The FFmpeg configuration additionally enables external libraries such as x264/x265, libvmaf, libopus, libmp3lame, libvpx, libwebp, libass, freetype/fontconfig, theora/vorbis, aom, vidstab, zimg, svtav1, harfbuzz and kvazaar. Their exact linked versions/source/build provenance are not supplied. A configuration flag or a similarly named system library is not sufficient attestation.

## Frontend and assets

The frontend has five project JavaScript modules plus the generated font catalog, plain HTML/CSS, no React/Electron, and no package.json/npm lock/node_modules in tracked source. Node is a test runner, not an app UI framework. Embedded EJS and WebView2/native content remain third-party components.

Sixteen offline font families (EN 5 / TH 5 / JP 3 / CN 3) retain their OFL texts and upstream/hash records in `ui/fonts/catalog.json`. NÜVEL branding is owner-confirmed ChatGPT Image Generation artwork; existing asset terms are unchanged (see the public-source asset register below). Platform names are plain text in current source; old artwork remains in history/artifacts.

## References

- [yt-dlp dependencies and licensing](https://github.com/yt-dlp/yt-dlp#dependencies)
- [mutagen 1.48.1 license declaration](https://raw.githubusercontent.com/quodlibet/mutagen/release-1.48.1/pyproject.toml)
- [mutagen 1.48.1 source header](https://raw.githubusercontent.com/quodlibet/mutagen/release-1.48.1/mutagen/__init__.py)
- [gallery-dl](https://github.com/mikf/gallery-dl)
- [PyInstaller license and exception](https://github.com/pyinstaller/pyinstaller/blob/develop/COPYING.txt)
- [FFmpeg legal](https://ffmpeg.org/legal.html)
- [Python licenses](https://docs.python.org/3/license.html)
- [certifi advisory](https://github.com/certifi/python-certifi/security/advisories/GHSA-6q48-6c7w-9gw2)

## Enabled FFmpeg external-library register

Every entry below was observed in the inspected configuration. Its exact linked version, license, source provenance and compatible redistribution materials are **UNVERIFIED/BLOCKED**; no wrapper license is assigned to these libraries. See the JSON inventory for each entry.

| Configured library | Exact version / license / source |
| --- | --- |
| libvmaf | BLOCKED — exact linked build unverified |
| libopenjpeg | BLOCKED — exact linked build unverified |
| libopus | BLOCKED — exact linked build unverified |
| libmp3lame | BLOCKED — exact linked build unverified |
| libx264 | BLOCKED — exact linked build unverified |
| libx265 | BLOCKED — exact linked build unverified |
| libvpx | BLOCKED — exact linked build unverified |
| libwebp | BLOCKED — exact linked build unverified |
| libass | BLOCKED — exact linked build unverified |
| libfreetype | BLOCKED — exact linked build unverified |
| libtheora | BLOCKED — exact linked build unverified |
| libvorbis | BLOCKED — exact linked build unverified |
| libsnappy | BLOCKED — exact linked build unverified |
| libaom | BLOCKED — exact linked build unverified |
| libvidstab | BLOCKED — exact linked build unverified |
| libzimg | BLOCKED — exact linked build unverified |
| libsvtav1 | BLOCKED — exact linked build unverified |
| libharfbuzz | BLOCKED — exact linked build unverified |
| libkvazaar | BLOCKED — exact linked build unverified |

Static PYZ version inspection requires the matching Python bytecode version; mismatched bytecode is reported as blocked rather than disassembled as trusted evidence. The observed gallery CLI and copied source are 1.32.19, while the source-development environment remains 1.32.17. Per-file PyInstaller license/exception scope still requires review; exclusions reduce unnecessary redistribution without assuming the exception is invalid.


## Public-source asset register — 2026-11-01

Source-publication review only; no native library/FFmpeg package was rebuilt or
re-audited. No vendored engine package, frozen CLI, SDK/runtime executable, installer, archive,
additional standalone screenshot/illustration outside the brand/font assets
was found in the reviewed current tracked/intended source tree. Test media are local synthetic fixtures,
not an imported media collection. Old platform illustrations remain in Git
history and are assessed separately below.

### Current brand assets — owner-confirmed AI provenance

These 18 files remain required by `branding.py`/the existing UI/native icon
configuration and were not removed or changed. The owner confirms:
**AI-generated artwork created using OpenAI ChatGPT Image Generation at the direction of the project owner.**
This is an owner statement, not a generation-transcript inspection. No human
creator/assignment is invented. GPL does not automatically cover these assets;
existing artwork permissions remain unchanged. No automatic copyright,
exclusivity, third-party clearance or trademark registration is asserted.
See [BRAND-NOTICE.md](../BRAND-NOTICE.md).

Fifteen files byte-match the supplied 03-Fluid kit. Three native icons have a
documented conversion path. The owner directs continued inclusion in source
preparation. The kit guide has no separate artwork license; none is invented
or silently changed. The earlier unknown-origin finding is superseded by this
specific confirmation, not by a general instruction to proceed.

| Repository asset | Origin evidence within supplied 03-Fluid kit |
| --- | --- |
| `assets/branding/app-icon-1024.png` | Documented rendering of `ui/brand/favicon.svg`; no byte-identical kit file, not rerendered in this review |
| `assets/branding/app-icon.icns` | Documented export from PNG master by `build_brand_icons.py`; no byte-identical kit file, not regenerated here |
| `assets/branding/app-icon.ico` | Documented export from PNG master by `build_brand_icons.py`; no byte-identical kit file, not regenerated here |
| `ui/brand/apple-touch-icon.png` | Exact byte match: `favicon/apple-touch-icon.png` |
| `ui/brand/favicon-16.png` | Exact byte match: `favicon/favicon-16.png` |
| `ui/brand/favicon-32.png` | Exact byte match: `favicon/favicon-32.png` |
| `ui/brand/favicon-48.png` | Exact byte match: `favicon/favicon-48.png` |
| `ui/brand/favicon.ico` | Exact byte match: `favicon/favicon.ico` |
| `ui/brand/favicon.svg` | Exact byte match: `favicon/favicon.svg` |
| `ui/brand/icon-192.png` | Exact byte match: `favicon/icon-192.png` |
| `ui/brand/icon-512.png` | Exact byte match: `favicon/icon-512.png` |
| `ui/brand/nuvel-primary-black.svg` | Exact byte match: `SVG/NUVEL-Fluid-primary-black.svg`, `MASTER/NUVEL-Fluid-MASTER.svg` |
| `ui/brand/nuvel-primary-white.svg` | Exact byte match: `SVG/NUVEL-Fluid-primary-white.svg` |
| `ui/brand/nuvel-small-black.svg` | Exact byte match: `SVG/NUVEL-Fluid-small-black.svg` |
| `ui/brand/nuvel-small-white.png` | Exact byte match: `PNG/white-transparent/NUVEL-Fluid-small-160.png` |
| `ui/brand/nuvel-small-white.svg` | Exact byte match: `SVG/NUVEL-Fluid-small-white.svg` |
| `ui/brand/nuvel-wordmark-black.svg` | Exact byte match: `SVG/NUVEL-Fluid-wordmark-black.svg` |
| `ui/brand/nuvel-wordmark-white.svg` | Exact byte match: `SVG/NUVEL-Fluid-wordmark-white.svg` |

### Offline fonts — OFL-1.1 permissions retained

All 16 families / 22 font files match their catalog SHA-256, have included OFL
texts/copyright statements and embedded font license metadata indicating OFL.
The catalog provides per-file upstream Google Fonts source URLs. No font bytes,
internal names or notices changed. Redistribution with the included copyright/
license is permitted; modification remains subject to the OFL, including any
Reserved Font Names. Attribution and OFL terms must accompany distribution;
these are not GPL fonts. Original licensor contact details in OFL notices were
retained, not mistaken for owner-private credentials.
[Official OFL terms](https://openfontlicense.org/open-font-license-official-text/).

This verifies local licensing/hash/metadata consistency, not a fresh authenticated
upstream download. Exact source URLs and file hashes remain in
`ui/fonts/catalog.json`; complete copyright/Reserved Font Name terms are in each
listed notice, which controls over this short table.

| Family / actual files | Copyright holder named in notice | Notice |
| --- | --- | --- |
| Inter — `inter-variable.ttf` | Copyright 2020 The Inter Project Authors | `ui/fonts/inter-OFL.txt` |
| Roboto — `roboto-variable.ttf` | Copyright 2011 The Roboto Project Authors | `ui/fonts/roboto-OFL.txt` |
| Open Sans — `opensans-variable.ttf` | Copyright 2020 The Open Sans Project Authors | `ui/fonts/opensans-OFL.txt` |
| Montserrat — `montserrat-variable.ttf` | Copyright 2024 The Montserrat.Git Project Authors | `ui/fonts/montserrat-OFL.txt` |
| Lato — `lato-400.ttf`, `lato-600.ttf` | Copyright  2010-2014 by tyPoland Lukasz Dziedzic  with Reserved Font Name "Lato" | `ui/fonts/lato-OFL.txt` |
| Noto Sans Thai — `notosansthai-variable.ttf` | Copyright 2022 The Noto Project Authors | `ui/fonts/notosansthai-OFL.txt` |
| Sarabun — `sarabun-400.ttf`, `sarabun-600.ttf` | Copyright 2018 The Sarabun Project Authors | `ui/fonts/sarabun-OFL.txt` |
| Kanit — `kanit-400.ttf`, `kanit-600.ttf` | Copyright 2020 The Kanit Project Authors | `ui/fonts/kanit-OFL.txt` |
| Prompt — `prompt-400.ttf`, `prompt-600.ttf` | Copyright  2015, Cadson Demak | `ui/fonts/prompt-OFL.txt` |
| IBM Plex Sans Thai — `ibmplexsansthai-400.ttf`, `ibmplexsansthai-600.ttf` | Copyright © 2017 IBM Corp. with Reserved Font Name "Plex" | `ui/fonts/ibmplexsansthai-OFL.txt` |
| Noto Sans JP — `notosansjp-variable.ttf` | Copyright 2014-2021 Adobe , with Reserved Font Name 'Source' | `ui/fonts/notosansjp-OFL.txt` |
| Noto Serif JP — `notoserifjp-variable.ttf` | Copyright 2012 Google Inc. All Rights Reserved. | `ui/fonts/notoserifjp-OFL.txt` |
| M PLUS 1p — `mplus1p-400.ttf`, `mplus1p-700.ttf` | Copyright 2016 The M+ Project Authors.; Copyright 2016 The Rounded M+ Project Authors. | `ui/fonts/mplus1p-OFL.txt` |
| Noto Sans SC — `notosanssc-variable.ttf` | Copyright 2014-2021 Adobe , with Reserved Font Name 'Source' | `ui/fonts/notosanssc-OFL.txt` |
| Noto Serif SC — `notoserifsc-variable.ttf` | Copyright 2012 Google Inc. All Rights Reserved. | `ui/fonts/notoserifsc-OFL.txt` |
| ZCOOL XiaoWei — `zcoolxiaowei-400.ttf` | Copyright 2018 The ZCOOL XiaoWei Project Authors | `ui/fonts/zcoolxiaowei-OFL.txt` |

### Inline and historical graphics

- `ui/index.html` contains **19 SVG symbols**. Their first-party history is
  identifiable, but creator/upstream license evidence is not recorded. Original
  template code and the uncertain sprite are distinguished in COPYRIGHT; no
  invented icon license or whole-file relicense is applied. **REQUIRES OWNER
  REVIEW**. The owner's platform-artwork statement does not identify the sprite's
  creator. The verified-license Feather candidate/mapping is documented in
  [LICENSE-RESOLUTION.md](LICENSE-RESOLUTION.md#targeted-asset-remediation-and-commit-preparation--2026-11-01); it is not yet included or claimed as the current source.
- The owner confirms historical platform artwork was **sourced by Codex**.
  This does not identify its upstream authors/licenses or establish permission.
  Historical `assets/platforms/` contains **50 PNG paths / 49 distinct blobs**;
  `assets/platforms-preview.png` is also historical. The generator draws marks
  and uses available system fonts, but does not supply platform artwork/public
  redistribution permissions. Generation alone does not settle third-party
  rights. These unnecessary current-source files were already removed from HEAD;
  no history was rewritten. Preserve history by default while reviewing the
  explicit A (keep with rights/use basis), B (separately approved targeted
  remediation), C (keep private) options in RELEASING.md. Review historical graphic-generating source too; removing
  PNGs alone does not settle its rights or preserve old checkout buildability.
  Do not declare every platform mark inherently unlawful.
- The full supplied kit previews/PDF/master alternatives, local apps, logs and
  audit dumps are outside intended current source publication. Do not copy the
  whole desktop kit into the repository. The reviewed current Git trees contain
  no .exe/.dll/.zip/.dmg/.pyz/key/HAR/log artifacts by suffix, and no Git LFS
  pointers/gitlinks were found in locally reviewed history.

Native/engine binary compliance remains a **separate blocked release track**.
Referring to external pip packages in requirements is not a claim that their
source/binaries are vendored in this repository. The existing frozen gallery
compatibility and LGPL packaging holds remain; this asset review does not waive
or re-audit them. Source-publication status is **BLOCKED** by the outstanding
sprite/historical-art rights and hosted exposure review in RELEASING.md.
The owner accepts existing email/path disclosure; no privacy rewrite is required.
