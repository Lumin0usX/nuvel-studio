# NÜVEL Studio — targeted history remediation plan

> **Current status — local Strategy B execution completed (2026-11-01).**
> The owner separately authorized the real local remediation after the trials.
> Original HEAD `edc6736` is now `58bc46a`; all 26 commits and the approved mapping
> are preserved. Pending tracked work remains unstaged and byte-identical as a
> diff; GitHub has not been pushed/fetched or made public by this operation.
> [Execution, mapping and recovery record](#local-strategy-b-execution--2026-11-01).
> Earlier “planning only / no real rewrite authorized” statements below describe
> prior stages and are superseded for this authorized **local** execution only.
> Remote writes/publication still require separate approval.


Prepared and updated 2026-11-01. **Owner-selected Option B: planning, backup
preparation and isolated rewrite trials only. No original-repository rewrite,
staging, ordinary commit, push, remote Git fetch, visibility change or project-
remote contact is authorized or performed.** Official tooling/asset retrieval
was authorized for the isolated trials; no original Git configuration changed.
This document is the only new/changed file in the original working tree during
this task. The owner's accepted Git identity/email and old development path
are not removal targets. The existing repository and development graph should
be retained as far as feasible; no second GitHub repository is proposed.

**Latest isolated A/B trials: COMPLETED. Strategy B is recommended as the
safer candidate for the current application.** Both trials retain 26 commits
and change all 26 commit IDs; clean output clones contain zero inventoried old
artwork objects/payloads/definitions. Strategy A leaves 19 missing SVG references
in current HEAD; Strategy B preserves all 19. B also produced an identical map
in an independent replay. Application checks still have two independently
reproduced environment errors; native/visual acceptance is not claimed.
See [completed trial results](#completed-isolated-ab-trials--2026-11-01).

Only disposable repositories were rewritten. The original HEAD/refs/config/index,
application source and pending work are preserved; only this plan is edited by
the remediation. A later check observed an append-only `remote set-head` reflog
entry with identical old/new IDs; its writer is not established. See section 8;
the original `.git` is not claimed byte-identical after that observation.
The preceding blocked installations and initial planning sections below are
historical records, superseded by the completed results where stated.
**No original rewrite, ordinary commit, push, fetch or visibility change is approved.**

## Baseline and scope

| Item | Verified local state at task start |
| --- | --- |
| HEAD | `edc6736259a63d25de5fab8e231b642f2c123e6b`, symbolic `refs/heads/main` |
| Commit graph | 26 locally reachable commits, linear, not shallow |
| Local branch | `refs/heads/main` → same HEAD |
| Cached remote branch | `refs/remotes/origin/main` → same HEAD |
| Cached remote HEAD | `refs/remotes/origin/HEAD` → symbolic `refs/remotes/origin/main`, resolving to same HEAD |
| Remote | `origin`, fetch/push URL `https://github.com/Lumin0usX/nuvel-studio.git`; no network access performed |
| Tags | Four refs listed in section D; three annotated, one lightweight |
| Index/staging | Empty staged diff, zero bytes; index included in private raw Git backup |
| Working tree | 95 modified tracked paths, 20 untracked source/documentation paths; 183 tracked/intended nonignored files total before this new report |
| Functional changes | **YES**. Among the 94 header-bearing files, 56 tracked files differ only by licensing headers, 28 also contain prior body changes, and ten are new functional files. Requirements/platform documentation and other prior changes are also pending. Do not stage the whole tree or treat this as licensing-only work. |
| GPL decision | Working-tree LICENSE is complete GPLv3; COPYRIGHT selects GPL-3.0-only for eligible original work. HEAD still has the former license. Neither pending GPL changes nor other uncommitted work was committed. |
| Git objects | 620 total: 501 blobs, 89 trees, 26 commits, four annotated-tag objects. One tag object is unreachable from current refs. |
| Git version | `git version 2.56.0` |

These are local observations, not a current inventory of GitHub. See the prior
[asset/commit scope](LICENSE-RESOLUTION.md#targeted-asset-remediation-and-commit-preparation--2026-11-01).

## A. Target inventory

Targets have unresolved redistribution provenance, **not a finding that each
platform logo infringes rights**. Copyright, trademark, attribution and licensing
are separate questions. The owner confirms historical platform art was sourced
by Codex; that does not supply upstream authorship or permission.

### Platform PNGs and preview — exact paths

There are 50 platform paths / 49 distinct platform PNG blobs, plus one distinct
preview blob: **51 paths / 50 original target blobs** in total. Douyin/TikTok
share one blob. All are absent from current HEAD and the current working source;
all were last present at `ea27c53` and removed at `edc6736`.

| Original path | First introducing commit | Last containing commit | In HEAD? | Path-filter suitability |
| --- | --- | --- | --- | --- |
| `assets/platforms/applepodcasts.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/archive.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/artstation.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/audiomack.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/audius.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/bandcamp.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/behance.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/bilibili.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/bluesky.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/dailymotion.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/deviantart.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/douyin.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/facebook.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/fivehundredpx.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/flickr.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/imgbb.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/imgur.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/instagram.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/kick.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/lensdump.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/linkedin.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/medal.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/mixcloud.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/niconico.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/ninegag.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/odysee.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/peertube.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/pexels.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/pinterest.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/pixiv.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/reddit.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/rednote.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/rumble.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/rutube.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/snapchat.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/soundcloud.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/streamable.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/ted.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/telegram.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/tiktok.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/tumblr.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/twitch.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/twitter.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/unsplash.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/vimeo.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/vk.png` | `5d67359` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/wallhaven.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/weibo.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/wikimediacommons.png` | `c9848ac` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms/youtube.png` | `31c8e9a` | `ea27c53` | No | Yes, but breaks some historical checks; prefer content replacement |
| `assets/platforms-preview.png` | `31c8e9a` | `ea27c53` | No | Yes; exclude this unused preview path |

The preview row above is the exception to the historical-build concern: direct
path exclusion is proposed for `assets/platforms-preview.png`; no runtime/build
consumer was identified in the inspected source. Retain useful documentation
text, clarifying any now-missing screenshot link rather than deleting whole docs.

**Recommended narrow strategy for the 50 platform PNGs:** remove the original
artwork bytes by replacing them with an independently created/documented neutral
placeholder PNG at the same paths **only in trees where the paths already
existed**. Preserve required image dimensions/format and hash the new input.
Do not add these files back to the current HEAD, which already uses text labels.
This removes unresolved artwork while retaining historical file contracts.
It is content replacement, not a claim that these filenames themselves are
unlawful. A verified-license generic icon may be used only after its source and
notice are obtained; no placeholder has been created/adopted in this task.

Pure path deletion is technically possible but is **not the recommended default**:
historical `build_windows.py`, `check_macos.py`, `tests/test_platform_registry.py`,
`tests/test_platform_runtime.py` and `tests/test_windows_build.py` expect these
files to exist. `glass_app.py` and `legacy_tk.py` also reference them. Deleting
the files would impair older checkouts unless additional source/test changes
were separately reviewed. Do not delete/disable those tests to conceal this.

### Embedded platform PNG data — content filtering required

Actual target artwork occurs in **12 unique `ui/index.html` blobs** (25 commit
snapshots), within the JSON `platform-seed` script's `icon` values. Decoding all
actual PNG data URLs in these blobs matched the inventoried platform PNG bytes;
no unmatched actual PNG was found. Current HEAD has zero such platform PNGs.

The table also includes the current thirteenth HTML blob because it still has
the unresolved sprite. First/last columns describe use of that blob, not a new
claim of authorship.

| HTML blob | First commit | Last commit | Embedded platform PNG values | SVG definitions |
| --- | --- | --- | --- | --- |
| `fe44382bb81f` | `31c8e9a` | `31c8e9a` | 11 | 9 |
| `db968175c097` | `5d67359` | `61e86a9` | 30 | 19 |
| `dfdaf8b2f3b4` | `c9848ac` | `80c7713` | 50 | 19 |
| `13d17e12e10f` | `4745c9d` | `4745c9d` | 50 | 19 |
| `6756a2b8e70b` | `ecd5ef0` | `ecd5ef0` | 50 | 19 |
| `a7dd2cbf6de5` | `9133cb5` | `9133cb5` | 50 | 19 |
| `e8c5adce1f6f` | `31a7b24` | `1f171c0` | 50 | 19 |
| `876e41debf61` | `46d1343` | `faedc6c` | 50 | 19 |
| `979e3177e3aa` | `685456e` | `685456e` | 50 | 19 |
| `d3801f2e362a` | `c2e6ea6` | `c2e6ea6` | 50 | 19 |
| `c7bfd82daf74` | `b6b2161` | `b6b2161` | 50 | 19 |
| `d9c7c717bb42` | `ea27c53` | `ea27c53` | 50 | 19 |
| `9300795968ed` | `edc6736` | `edc6736` | 0 | 19 |

Do **not** filter out `ui/index.html`. Match exact reviewed input blob IDs and
decoded target hashes; replace only the matching icon payloads with the same
approved neutral PNG used above. Keep JSON metadata, platform names, URLs,
quality/mode fields, IDs and all unrelated markup/scripts intact. Historical
`ui/studio.js` sets `img.src = platform.icon`, so merely deleting the JSON fields
or leaving invalid/empty data would not preserve the intended fallback UI.
No JS consumer edit is proposed if the replacement retains a valid image value.

Two `tests/test_glass_app.py` blobs contain a deliberately invalid synthetic
`data:image/png;base64,fixture` string. They are **not artwork targets**; retain
the fixtures and tests. No blanket base64 or `data:image` removal is permitted.
No additional exact PNG blob aliases were found outside the inventoried paths.

### SVG symbols — both generations, not only current 19

There are **28 distinct symbol IDs**, comprising nine older IDs and the current
19. Each ID's definition is byte-stable across its observed history. Provenance
remains UNKNOWN. These symbols are present in all 26 commit snapshots; they
cannot be removed by excluding a file without deleting legitimate application
markup. Replace only each reviewed symbol definition's geometry with licensed
equivalents, preserving IDs, consumers, attributes and accessibility.

| Symbol ID in `ui/index.html` | First commit | Last commit | In HEAD? | Strategy |
| --- | --- | --- | --- | --- |
| `arrow` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `play` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `music` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `folder` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `link` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `clock` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `settings` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `check` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `paste-icon` | `31c8e9a` | `31c8e9a` | No | Content replacement only; retain ID/consumer |
| `download-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `overview-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `history-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `settings-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `sidebar-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `link-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `clipboard-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `video-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `audio-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `image-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `folder-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `arrow-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `search-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `close-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `check-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `info-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `retry-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `trash-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |
| `chevron-icon` | `5d67359` | `edc6736` | Yes | Content replacement only; retain ID/consumer |

Candidate: Feather v4.29.2, MIT; its upstream license was inspected in the prior
task. This run makes no network request and has not acquired/validated its SVG
files. Do not label current icons as Feather. The current 19-ID candidate map
is in LICENSE-RESOLUTION.md. Additional older-ID mapping for review:

| Old ID | Candidate SVG stem |
| --- | --- |
| `arrow` | `arrow-right` |
| `play` | `play-circle` |
| `music` | `music` |
| `folder` | `folder` |
| `link` | `link` |
| `clock` | `clock` |
| `settings` | `sliders` |
| `check` | `check` |
| `paste-icon` | `clipboard` |

Before execution, obtain and hash the selected actual sources, record the
upstream revision, inspect the complete MIT grant, retain the Cole Bemis notice
and add its license/attribution in **every rewritten snapshot containing the
replacement**, not only the newest tree. Existing third-party notices remain.
Do not apply GPL to third-party icon geometry or invent an exception. Avoid a
new runtime dependency; inline geometry is sufficient. Review both themes and
older/current icon consumers. No symbol replacement is authorized for this
original working tree by this planning task.

### Historical generator — retain the path and generic source

| `build_platform_icons.py` blob | First commit | Last commit | Lines | Treatment |
| --- | --- | --- | --- | --- |
| `1c3b0eec9a7c` | `31c8e9a` | `31c8e9a` | 113 | Replace only platform-specific paint bodies and related artwork generation |
| `5b166b57ed87` | `5d67359` | `61e86a9` | 200 | Replace only platform-specific paint bodies and related artwork generation |
| `290f7fed1573` | `c9848ac` | `ea27c53` | 364 | Replace only platform-specific paint bodies and related artwork generation |
| `8c98cb6c6487` | `edc6736` | `edc6736` | 25 | KEEP current text-only version |

The three old versions contain platform-named paint functions whose bodies
encode the marks (the corresponding platform PNG stems in the inventory).
Retain generic rendering/catalog code where possible. Replace only the reviewed
platform-specific drawing bodies with an approved neutral renderer, and keep
the generation/JSON refresh path able to produce the same harmless replacement
icons. Generic Pillow helpers and system-font lookup code are not automatically
third-party artwork; do not delete unrelated source merely because it drew a
mark. Preserve callers or adapt them explicitly; no silent missing functions,
blank no-op utility or wholesale copy of today's file over historical source.
This necessarily changes the obsolete artwork-generation output and needs
explicit review. Current text-only blob `8c98cb6c64` must remain byte-identical.

### Excluded from removal

- 03-Fluid: **AI-generated artwork created using OpenAI ChatGPT Image Generation
  at the direction of the project owner.** Preserve all 18 current brand files,
  documented conversions and existing artwork terms. No copyright/exclusivity
  guarantee or trademark registration is asserted.
- All 16 font families / 22 TTFs, their OFL notices/catalog and generated font glue.
- Other source, tests, legitimate third-party licenses/notices, commit messages,
  accepted identity/email and local paths. Preserve author/committer/tagger names,
  email and timestamps; do not run a privacy mapping or broad text replacement.
- Pending GPL headers, LICENSE/COPYRIGHT and other current uncommitted work.

## B. Backup and recovery

### Actual private backup location

`$HOME/Library/Application Support/NUVEL-Private-History-Backups/20261101T060418Z-1e1f6c09/`

The backup is outside the Git checkout, in a local owner-only directory with
mode **0700**, files created under umask **077**. It is not a public/shared-web
folder. No existing backup was overwritten or deleted. Treat the archives as
sensitive: the working-tree archive includes ignored environments, old app/build
output, logs and any local configuration present. Do not commit/upload them.
This is an independent local copy on the same physical machine, not an off-device
disaster-recovery copy. The owner may later copy it to private offline storage.

| Backup / evidence | Coverage and actual verification |
| --- | --- |
| `history.bundle` | Self-contained `git bundle create --all`; verified complete history and cloned locally. Advertises seven refs plus HEAD. 49,557,637 bytes. |
| `git-directory.tar` | Entire original `.git`, including raw refs, reflogs, config, index and all object data; 772 directory/file entries. 54,687,744 bytes. Archive member contents compared with source hashes; restored object inventory/config/dirty state checked. |
| `working-tree.tar` | Entire working directory except root `.git`, **including ignored files**, symlinks and uncommitted changes; 140,740 entries / 124,301 regular files. 19,471,302,144 archive bytes; 19,289,110,889 regular source bytes. Every regular archive member's bytes checked against SHA-256 manifest; symlinks/modes checked. |
| `baseline.json` | Original HEAD/refs, symbolic HEAD, dirty/staged status, config hash and all-object inventory; private metadata, not publication content. |
| `git-directory-manifest.json`, `working-tree-manifest.json` | Per-entry hashes/type/mode/mtime and symlink targets. Original source was re-read and compared after backup; unchanged. |
| `SHA256SUMS` | Six primary backup/evidence hashes, verified with `shasum -a 256 -c SHA256SUMS`: all six OK. |
| `backup-verification.json` | Archive coverage/content verification outcome; original unchanged at backup completion. |
| `isolated-baseline.git/`, `isolated-validation.json` | Independent bundle clone, ref/object integrity and recovery-test evidence; no rewritten result. |
| `recovery-check/` | Actual test restore of `.git` and 183 tracked/intended source files, including pending GPL/functional changes. This is not a full second unpacking of the 19 GB ignored-file archive. |
| `target-inventory.json` | Exact path/blob/commit, embedded image, sprite and generator-version evidence. |

A standard bundle does **not** preserve dirty files, reflogs/config/index or
unreachable objects. The bundle clone has 619 objects; the raw `.git` backup and
test restore have all **620**. The extra unreachable object is annotated tag
`8249834806a3fba809c6014355c327c23eaed8fb`, labelled `v1.1.2`, targeting
`31a7b24`. It is preserved, not pruned. No other unreachable object was reported
by the original `git fsck --full --no-reflogs` inspection.

Archives preserve source bytes, POSIX modes/mtimes and symlinks. The archive
creation disabled AppleDouble copying (`COPYFILE_DISABLE=1`); ACLs/resource-fork/
extended-attribute fidelity was not certified. This is Git/source recovery,
not a claim of a bootable or fully signed macOS-system backup. Installed apps
were not altered; copied ignored app output is not a newly validated release.

### Recovery procedure — future authorized use only

1. Stop edits/builds; preserve the currently failing state separately. Verify
   `SHA256SUMS` before using the backup. Never extract onto the current repository
   or overwrite another backup as a shortcut.
2. Create a **new empty private directory outside the original checkout**.
   Extract `git-directory.tar` there to recover `.git`, then `working-tree.tar`
   there to recover original files/ignored data. These are reviewed local
   archives; inspect member paths before any restore if their provenance changes.
3. In that restored directory, with optional Git locks disabled, verify `git
   fsck --full --no-reflogs`, refs/object IDs against `baseline.json`, config/index
   hashes and dirty/staged state. The known dangling tag is expected, not corruption.
   A bundle-only clone is insufficient for the full recovery described here.
4. Compare all source/archive hashes and symlink targets. Do **not** run `reset
   --hard`, `clean` or checkout commands over recovered uncommitted work. This
   restores GPL and functional work in its original uncommitted state.
5. Decide separately whether to switch working directories. Local restoration
   does not restore remote history; any later remote rollback needs its own
   coordination/approval. The planning document was created after the baseline
   archive; preserve its separate final copy with the private evidence.

## C. Initial isolated recovery and blocked trial — historical record

### Actually executed

1. Created and fully hash-verified private archives/bundle using the local source.
2. `git clone --mirror --no-hardlinks <local history.bundle> isolated-baseline.git`:
   **PASSED**; no network, no object alternates and no hardlinked object files.
3. `git bundle verify <history.bundle>` in the isolated mirror: **PASSED**,
   self-contained full history. All seven ref values match the baseline.
4. `git fsck --full --no-reflogs` in the isolated mirror: **PASSED**, no output.
5. Restored `.git` and 183 current intended files in `recovery-check/`: **PASSED**.
   Exact all-object inventory, config, symbolic HEAD, refs and dirty/staged state
   match the original baseline. Restored `fsck` reports only the known dangling tag.
6. Read-only inventory over 26 commit trees and reachable blobs: 51 target paths,
   12 actual HTML-embedded artwork blobs, 13 HTML/sprite-containing blob versions,
   28 unique symbol IDs and three graphic-generating source versions. Two synthetic
   fixture blobs were excluded after context review; no assets were skipped.

The bundle mirror preserves cached remote-HEAD **value**, but represents
`refs/remotes/origin/HEAD` as a direct ref rather than the original symbolic ref.
The raw `.git` recovery preserves the original representation. This normal
bundle-clone distinction must be handled/checked explicitly in a future migration;
do not claim the mirror is a byte-identical `.git` restore.

### Not executed / blocked

`git filter-repo --version` in the isolated mirror failed: tool unavailable.
Following the user's stop rule, no filtering was run, no refs were rewritten
even in that mirror, and no replacement artwork/source callback was executed.
The isolated input still contains all original target artwork. **Target absence,
rewritten integrity, exact new hashes and application behavior after filtering
are NOT VALIDATED.** Backup/recovery success must not be presented as a successful
rewrite. No installer or native build was run.

## D. Commit and reference impact

| Impact | Measured now | Projection for the proposed complete cleanup |
| --- | --- | --- |
| Original commits changed | **0** | No real rewrite authorized yet |
| Isolated commits rewritten | **0** | Filtering blocked, no commit map generated |
| Original snapshots containing target content | **26** | Root has PNGs/SVGs; all descendants contain sprite/other target content |
| Expected new commit IDs | **Not measured** | All 26 are expected to change if root content is transformed and all commits/parents are retained |
| Commit count/topology | 26, linear | Intend to retain all 26 and parent relationships; disable accidental empty-commit pruning in the reviewed tool setup |
| Branch | `main` unchanged | Retarget to rewritten tip after separate approval |
| Cached remote refs | Both unchanged | Map their values in the isolated output; never infer live GitHub state from them |
| Signatures | No signed commits in 26 inputs; no signatures in any of four local annotated-tag objects | No observed signature invalidation. Recheck actual future input; rewriting signed content would invalidate signatures and require an explicit re-signing plan. |

All 26 input commits, oldest first (old IDs only; no fabricated new mapping):

`31c8e9a` `5d67359` `965b01a` `eb38d65` `61e86a9` `c9848ac`
`ff073c3` `fd419fe` `80c7713` `4745c9d` `ecd5ef0` `9133cb5`
`31a7b24` `5547f83` `6de289c` `72d69cc` `1f171c0` `46d1343`
`b64a7d1` `5e8fe5e` `faedc6c` `685456e` `c2e6ea6` `b6b2161`
`ea27c53` `edc6736`

| Tag ref | Current ref object | Current target commit | Future impact |
| --- | --- | --- | --- |
| `refs/tags/v1.1.0` | `4745c9d1d9131018a3cd6047c2885d57dd875ba9` | `4745c9d1d9131018a3cd6047c2885d57dd875ba9` | Lightweight; retarget commit |
| `refs/tags/v1.1.2` | `ddad57e3db6c79b4d8f5e19fbf62e535a52e358a` | `31a7b24a3f9bb1f031b849ff67369f77cf906da5` | Annotated; recreate target pointer, preserve legitimate metadata/message |
| `refs/tags/v1.1.3` | `fb7ecb41c722e5ae27f83a592b123eaa9309da3f` | `5547f83f78c1ecd119c2aa0b4a0ceb6afe7031b3` | Annotated; recreate target pointer, preserve legitimate metadata/message |
| `refs/tags/v1.1.4` | `2345560063cd97c65e65a1f0a9255d5f41e225c1` | `6de289c87c1a6d203358ea18b01b934ff4262b3f` | Annotated; recreate target pointer, preserve legitimate metadata/message |

Annotated tag object IDs must change when their target changes, even if tagger
metadata/message remain. Preserve legitimate identities/timestamps; do not silently
strip a newly encountered signature. The unreferenced old tag remains only in
private recovery evidence, not a new publication ref.

No live PR/release inventory was inspected. Existing commit links, PR base/head
references, review discussions, tag URLs, source archives, releases and updater
references to old IDs could be affected. The same repository name can remain,
but keeping all original commit hashes is incompatible with altering root history.
Do not introduce `refs/original`, replace refs, backup branches or notes that
make unfiltered history reachable from the intended public ref set.

## E. Application integrity and future validation gates

### Expected source impact

- Preserve every original path except the obsolete preview, unless an additional
  exact exception is separately approved. Keep historical platform PNG paths
  with clean content rather than breaking their build/test consumers.
- For the newest committed tree, platform PNGs already do not exist and the
  current generator is text-only: preserve that state. Only the sprite geometry
  and necessary new icon source/license/attribution should differ there.
- Preserve all 18 03-Fluid assets, fonts/OFL notices/catalog, generated font
  glue, unrelated JS/Python/build bodies and legitimate notices byte-for-byte.
- Preserve existing license texts; a rewrite is not retroactive relicensing.
  Pending GPL changes must still be reviewed/recorded in a later normal commit.
  GPL remains version 3 only for eligible original work.

**Important dirty-work migration:** never restore the entire old working-tree
archive on top of rewritten source as a migration shortcut: that would restore
the old sprite/other cleared content. Keep the original checkout private and
untouched. In a fresh rewritten working checkout, apply only the reviewed
pre-existing tracked diff hunks plus the 20 baseline untracked source/doc files;
resolve conflicts explicitly and re-scan. The current `ui/index.html` was not a
pending edit, so copying all 183 old files would be unnecessary and harmful.
Revalidate pending GPL/body records after migration and update stale legal status
only when the actual cleanup has been validated. Do not stash/reset the dirty
original repository or commit its GPL work automatically.

### Required checks before accepting a later isolated rewrite

- Compare old/new commits through a private commit/ref map: all 26 retained,
  expected parent graph, author/committer/message/timestamps preserved apart from
  any specifically approved content change; tags/ref names and symbolic aliases reviewed.
- Scan **every intended rewritten ref/tree and reachable blob**: original 50
  target blob OIDs/decoded PNG hashes, old SVG definition fingerprints and old
  platform paint bodies absent. Filenames alone are not a sufficient test.
- Verify neutral replacement PNGs/HTML data are valid and mutually consistent,
  original payloads are gone, platform JSON fields and symbol references remain
  intact, and two synthetic test fixtures remain unchanged.
- Verify all unrelated tree entries/blob IDs/modes, especially LICENSE and
  third-party/font/brand files. Permit only preview removal, approved neutral
  PNG substitutions, narrow HTML/generator edits and required icon notices/source.
- Run `git fsck --full` and inspect all retained refs; ensure no unfiltered backup
  refs/replace refs/alternate object stores accidentally enter the public output.
- Run appropriate historical generator/build-preflight/UI tests and current
  application/security/license suites after merging pending work. Do not weaken
  path/Unicode/security tests or packaging compliance gates to get a pass.
- Native Windows/macOS builds are **NOT EXECUTED** here. There is no filtered
  result to build; this task cannot confirm resulting build/startup compatibility.
  Existing binary release blockers remain on their independent track.

## F. Remote implications — no remote action performed

- Updating existing `main` after a complete root rewrite is a non-fast-forward
  change. An explicitly approved forced branch update would be needed; existing
  tag refs also need separately reviewed replacement. Branch/tag protections or
  rules may reject these operations; settings are unknown and must not be
  weakened automatically.
- Before any future write, separately authorize a fresh read of actual hosted
  refs and compare with the expected-old IDs. Use explicit reviewed refs and
  race protection appropriate to the chosen tool. **Do not mirror-push the private
  backup or use the cached local origin refs as proof of current server state.**
- Remote-only branches/tags or PR refs can keep old history reachable. Local
  cleanup does not inspect/remove them. Coordinate collaborators' clones and
  stale branches so old history is not inadvertently merged/pushed back.
- Existing GitHub PR references, cached commit/raw views, forks, downloaded
  archives, CI artifacts/logs, release files and other copies may persist. A
  local rewrite or force-push does **not** guarantee complete removal from GitHub
  or third-party copies. Availability of any particular GitHub cleanup process
  was not verified; no GitHub endpoint was contacted in this task.
- If a real sensitive credential is later discovered, revoke/rotate it first;
  ask GitHub Support about any necessary cached/PR-reference handling. This
  artwork issue is not a confirmed credential incident, and Support removal or
  legal clearance must not be assumed. Owner/private backups intentionally keep
  originals and must remain private.
- Review hosted old release binaries and source archives before changing visibility.
  Repointing tags does not replace existing binaries or prove their licensing.
  Do not alter releases/update manifests, push, or change visibility as part of
  this planning operation. Preserve the same GitHub repository URL/workflow.

## G. Initial risks and limitations — historical record

1. **BLOCKED:** no `git-filter-repo`; actual filtering and output validation have
   not occurred. There are no measured rewritten hashes or clean result to publish.
2. Replacement PNG/SVG bytes, source provenance and complete license/attribution
   inputs still need acquisition/review. The candidate mappings are not validated
   replacements. Source callbacks must match exact inventoried inputs and fail
   closed on unexpected blobs; no broad regex, directory purge or catch-all is approved.
3. Historical visual output necessarily changes. Retaining paths/valid image
   contracts minimizes breakage but does not prove all old builds remain runnable;
   historical dependencies/platform environments also vary.
4. Local same-machine backups protect against rewrite mistakes, not disk loss;
   extended-attribute fidelity and full ignored-app reinstallation were not tested.
5. Remote-only content, PR/caches/forks and released artifacts remain uninspected.
   The report itself names old commits; those IDs may still resolve on a host
   retaining old objects. No remote eradication guarantee is made.
6. Ongoing edits would make this baseline stale. Stop/re-snapshot before any future
   real operation; never discard new work to fit this plan. No application/code,
   asset, ref/config or pending-license change was applied in the original checkout.

Public source is **not ready on the strength of this plan**. Both Windows and
macOS public binaries remain independently **BLOCKED**, unchanged by this task.

## H. Owner approval checklist

Option B is already selected; the following approvals concern exact execution,
not re-asking about email/path disclosure:

- [x] Tooling and independent isolated trials completed in the follow-up below.
  This does not authorize applying their results to the original repository.
- [ ] Approve same-path neutral replacements for the 50 historical PNG paths
  and exclusion of `assets/platforms-preview.png`; approve actual replacement
  bytes/license/provenance. If paths must instead disappear, review and authorize
  the extra historical build/test impact explicitly rather than silently breaking it.
- [ ] Approve replacement of target icon payloads in the 12 historical HTML blobs,
  retaining JSON/markup and synthetic fixtures, with exact hash matching.
- [ ] Approve both SVG generations (28 IDs), their concrete licensed replacements,
  required notices in all applicable snapshots and visual/reference validation.
- [ ] Approve narrow edits to the three old generator blobs, including the changed
  historical artwork output; preserve generic code and current text-only blob.
- [ ] Review the completed isolated commit/ref map and whitelist diff; require all
  targeted original bytes absent and all unrelated source/assets/licenses intact.
- [ ] Approve a separate application of that verified transformation to the intended
  real history, only after a fresh baseline/backup and clean migration strategy.
  Preserve the untouched original/private backup; no reset of dirty work.
- [ ] Approve migration/review of pending GPL and functional changes and their
  separate ordinary commits. No automatic commit or wholesale archive overlay.
- [ ] Separately authorize remote inspection, collaborator coordination and any
  explicitly enumerated forced branch/tag updates with current-state protection.
- [ ] Separately approve hosted artifact/exposure treatment and eventual visibility
  change. No release publication or binary clearance follows from this plan.

### Validation record

Actual backup, clone and recovery outcomes are recorded in B/C. Final original
tree/ref/config preservation and planning-document checks are recorded below
after execution. No application suite was run because original code was unchanged.

| Actual command / check | Result |
| --- | --- |
| `python3 -B /tmp/nuvel_history_backup.py` | **PASSED** archive-member hash/mode/symlink coverage; entire original tree and `.git` rechecked unchanged after backup. |
| `shasum -a 256 -c SHA256SUMS` in the private backup directory | **PASSED**, all six primary files OK. |
| `python3 -B /tmp/nuvel_history_inventory.py` | **PASSED** final contextual inventory: 26 commits; 51 target paths; 12 embedded-art HTML blobs; 28 SVG IDs; three historical graphic generator blobs. The initial parser stopped on the deliberately invalid fixture before context handling was added; both synthetic fixture versions are now explicitly excluded, not treated as images. |
| `python3 -B /tmp/nuvel_history_verify_backup.py` | **PASSED** local bundle clone, full-history verification, no object hardlinks/alternates, seven ref values, 619 bundle objects, raw `.git` restore of all 620 objects, and exact recovery of 183 source files/dirty status/config. |
| `python3 -B /tmp/nuvel_history_final_validation.py` | **PASSED** original `.git` 772 entries and original working tree plus the new report (140,741 entries) verified; hashes/modes/symlink targets and unrelated mtimes unchanged. Only the expected parent `legal/` directory mtime differs because a new report was added. HEAD/refs/index/config and pending GPL preserved. |
| Same validator: document/inventory checks | **PASSED** A–H sections, local links/anchors, whitespace, target/fixture counts and isolated-input integrity. Original target objects remain reachable in the unfiltered isolated input, as expected. |
| `git diff --check` plus explicit new-report whitespace checks | **PASSED**. Original status changes only by the newly untracked planning document; no original tracked file changed during this task. |
| `git filter-repo --version` in isolated input | **FAILED: unavailable tool.** Actual filtering trial **BLOCKED / NOT EXECUTED**; no tool substitution, new hash map, artwork-removal result or build success is claimed. |

The original HEAD remains `edc6736`; original branch/tag/ref and configuration
bytes are preserved. A final copy of this report and hashes of the private
analysis evidence are stored separately alongside the primary backup. The
existing backup archives/checksum file were not overwritten. A later approved
execution must refresh this evidence if the source changes.

## Isolated A/B comparison attempt — 2026-11-01

This follow-up was explicitly authorized to install tooling and rewrite only
disposable repositories. The installation failed, triggering the user's stated
stop condition. The original repository was not rewritten. Earlier A–H records
describe the prior plan/backup; their projected counts are not new trial results.

### Tooling and installation evidence

- `git-filter-repo` was not found on PATH at the start.
- Created a new owner-only, isolated Python 3.15 environment under
  `$HOME/Library/Application Support/NUVEL-Private-History-DryRuns/20261101T062821Z-bb1cc3e6/tooling/`.
  This is outside the original repository and separate from all existing backups.
- Consulted the package's PyPI metadata at `https://pypi.org/pypi/git-filter-repo/json`.
  No GitHub fetch/request was made. Metadata access is not evidence of an
  installed distribution or validated filter executable.
- Installation command, with the private run directory represented by `$run_dir`:

```sh
"$run_dir/tooling/bin/python" -m pip --isolated install \
  --index-url https://pypi.org/simple --only-binary=:all: \
  --no-deps --no-cache-dir --disable-pip-version-check \
  --retries 0 --timeout 20 \
  --report "$run_dir/tooling-install.json" git-filter-repo
```

Actual result: **exit 1**, with:

```text
ERROR: Could not find a version that satisfies the requirement git-filter-repo (from versions: none)
ERROR: No matching distribution found for git-filter-repo
```

The wheel-only flag was an extra constraint in the selected command, not a
requirement from the owner or proof that the package has no usable release.
The output does not distinguish artifact-format, environment/index-access or
other resolution causes. No network/DNS cause is asserted. Installed version:
**NOT AVAILABLE**. No installation success or downloaded-artifact hash is claimed.
No retry, source-distribution fallback, alternative tool or homemade rewriter
was used after failure, in accordance with the stop instruction.

### Strategy results — actual comparison status

| Criterion | Strategy A — Remove | Strategy B — Replace |
| --- | --- | --- |
| Filtering execution | **NOT EXECUTED** | **NOT EXECUTED** |
| New disposable strategy clone | Not created after tooling failure | Not created after tooling failure |
| Affected commits / changed hashes | Not measured; no rewritten map | Not measured; no rewritten map |
| Branch/tag transformation | Not executed | Not executed |
| Remaining target occurrences | No filtered result to inspect | No filtered result to inspect |
| Unexpected source changes | No filtered result to compare | No filtered result to compare |
| Rewritten HEAD integrity | Not tested | Not tested |
| Replacement licensing/attribution | Not applicable until a removal trial | No replacement downloaded/adopted or validated |
| Application functionality | Not tested on a rewritten result | Not tested on a rewritten result |
| Complexity/reliability | Not empirically compared | Not empirically compared |

The intended independent methods remain: A excludes only inventoried asset
paths/payloads/geometry without deleting whole source files; B uses documented,
redistribution-safe PNG/SVG replacements while retaining useful filenames/IDs
and license notices. The historical generator requires narrow treatment under
both methods. Those are proposed methods, not executed commands or success claims.
The original repository's changed commit hashes/ref values remain **zero**.

### Validation, recommendation and next authorization boundary

A fresh private baseline recorded HEAD, refs including symbolic targets,
status/index, all 184 tracked/intended source/document files and all 538 regular
files in `.git`. The post-attempt checks verify that only this planning document
changed; original Git files, other source files, refs/config/index and existing
dirty changes remain intact. This run did not repeat the earlier full ignored-file
archive hash check or application suites. Existing backups were not overwritten.

**Recommendation based on actual results: no A/B winner can be selected yet.**
The earlier preference for preserving historical PNG paths is still a provisional
engineering proposal, not an empirically validated safer/simpler strategy.

After the owner resumes this stopped task, resolve tooling through a trusted
installation method (for example, review the standard PyPI source-distribution
route rather than assuming a wheel exists), verify the installed version and
artifact, then run the already-authorized independent isolated trials. Do not
substitute a real-repository rewrite for the blocked comparison.

Explicit separate approval is still required before applying a chosen verified
rewrite to the original history, updating original refs, migrating/committing
pending work, any remote write/forced update, or a visibility/publication change.
No such approval is inferred from permission to install tooling or run isolated
tests. Stop here; no successful cleanup or release readiness is asserted.

## Completed isolated A/B trials — 2026-11-01

This is the current execution record. It supersedes the earlier tool-installation
block and unmeasured A/B comparison, while preserving their evidence. Initial
audit **Option B** (remediation planning) is distinct from trial **Strategy B**
(replacement). Neither authorizes rewriting the original history.

### 1. Tooling resolved without changing system Python or TLS policy

- Inspected Python **3.15.0**, pip **26.2.1** and Git **2.56.0**. PATH/common
  Homebrew/user/pipx/project-environment locations had no existing filter-repo
  executable. Pip configuration inspection found no active relevant index,
  proxy, trusted-host or binary-constraint overrides; no credentials were printed.
- Created a fresh isolated environment outside the source and existing backups:
  `$HOME/Library/Application Support/NUVEL-Private-History-DryRuns/20261101T063308Z-1689ba16/tooling/`.
- Retried standard PyPI installation **without** `--only-binary`. It still failed.
  Verbose index inspection established the concrete CLI limitation:
  `Failed to resolve IP address for 'pypi.org' ([Errno 8] ...)`. Default-TLS urllib
  probes of PyPI and the official upstream raw-script host also failed name
  resolution. This diagnoses these command processes, not the whole computer's
  network or earlier application startup failures. No GitHub `git fetch` was run.
- Safari could download the official PyPI wheel over HTTPS. Its bytes matched
  the SHA-256 published on the
  [PyPI 2.47.0 release page](https://pypi.org/project/git-filter-repo/2.47.0/#files):
  `2cd04929b9024e83e65db571cbe36aec65ead0cb5f9ec5abe42158654af5ad83`.
  Installed that verified local wheel offline, with no system-Python changes:

```sh
"$run/tooling/bin/python" -m pip --isolated install --no-index --no-deps   --disable-pip-version-check --report "$run/tooling-install.json"   "$run/git_filter_repo-2.47.0-py3-none-any.whl"
"$run/tooling/bin/git-filter-repo" --version
```

Actual installed distribution: **git-filter-repo 2.47.0**; executable fingerprint
**`a40bce548d2c`**. No TLS bypass, trusted-host override, custom history rewriter
or network security setting change was used.

### 2. Verified replacement materials

Strategy B uses selected **Feather 4.29.2** geometry, with its full MIT license
and **Copyright (c) 2013-2023 Cole Bemis** notice retained. Source is the pinned
npm registry archive, not assumed authorship of the old sprite:
`https://registry.npmjs.org/feather-icons/-/feather-icons-4.29.2.tgz`.

The archive was downloaded over HTTPS using Safari. Safari decompressed it to
`.tar`; deterministic gzip reconstruction (level 9, mtime 0, OS byte 255) matched
the **exact registry-published SHA-512 integrity**:
`sha512-0TaCFTnBTVCz6U+baY2UJNKne5ifGh7sMG4ZC2LoBWCZdIyPa+y6UiR4lEYGws1JOFWdee8KAsAIvu0VcXqiqA==`.
Reconstructed archive SHA-256:
`28b6cad56600feee25c53051d65326621f2675d30d6f3d9bd3175f6117f84476`.
Package metadata confirms 4.29.2/MIT; the license text inside was inspected.
Registry signatures/attestations were not independently verified.

Nineteen selected original SVG files support the existing 28-ID mapping (nine
older IDs, 19 current IDs). The neutral 28×28 RGBA PNG and replacement paint
bodies adapt Feather's `image.svg` through the existing generic raster renderer;
they are not platform marks. Placeholder SHA-256:
`173d2df53cb81a086b74d511178c95d9e4eab9082bc109b58e0d1270386e8f24`.
All three legacy renderer versions reproduce these exact neutral PNG bytes.
Every B snapshot includes the selected original SVG sources, full MIT text,
mapping/source hashes, adaptation explanation, PNG and paint recipe under
`third_party/feather/` (**23 added files**). Other asset licenses are unchanged.

### 3. Actual commands and scoped transformation method

Reverified the existing private bundle against its saved SHA-256:
`ef1157d2f7eec65f8d3822d0bed43bfbc7be408763eb1439fa2bc9e25d066e50`.
Created independent mirrors from that local file, with no hardlinks/alternates:

```sh
git clone --mirror --no-hardlinks "$backup/history.bundle" "$run/A-v2.git"
git clone --mirror --no-hardlinks "$backup/history.bundle" "$run/B-v2.git"
"$PY" -B /tmp/nuvel_dryrun_engine.py A
"$PY" -B /tmp/nuvel_dryrun_engine.py B
```

`$PY` is the existing Python/Pillow environment, importing the separately
installed filter-repo module. The driver uses official `FilteringOptions` /
`RepoFilter` APIs with blob, filename and root-commit callbacks. Effective options:

```text
--no-fetch --preserve-commit-hashes --preserve-commit-encoding
--prune-empty never --prune-degenerate never --replace-refs delete-no-add
--refs <all seven inventoried branch, cached-remote and tag refs>
```

This performs **real rewrites only inside disposable mirrors**, rather than
filter-repo's `--dry-run` stream-only mode, so actual new hashes can be measured.
The original checkout is never a filter source/target. Preserving commit-hash
references here means leaving message text unchanged, not preserving object IDs.

| Target | A — Remove | B — Replace |
| --- | --- | --- |
| 50 platform PNG paths | Exclude exact inventoried paths | Replace only their original blob contents with the neutral PNG; preserve paths only where they already existed |
| Preview | Exclude exact preview path | Same exclusion |
| 12 embedded-art HTML blobs | Clear only the matching PNG data-URL values; retain JSON fields/other markup | Substitute the hash-verified neutral PNG data URL |
| SVG sprite, both generations | Remove only the 28 inventoried symbol elements | Replace geometry with mapped MIT sources; retain original IDs/attributes and style inheritance |
| Three old generator blobs | Replace only named platform paint bodies with an explicit RuntimeError; generic code/callers retained, artwork generation deliberately unavailable | Replace only those bodies with the neutral adaptation; generic renderer/catalog refresh retained |
| Current text-only generator | Byte-identical | Byte-identical |

Callbacks are bound to the inventoried blob IDs/path set. Tests independently
compare metadata, JSON fields, non-target HTML bytes and ASTs outside paint
bodies, rather than accepting a successful filter exit as proof of correctness.
The two synthetic fixture versions remain untouched. No entire HTML/Python
source file, unrelated artwork, font or legitimate notice was removed.

Because selecting `--refs` implies a partial rewrite, the first trial mirrors
can retain **unreachable original objects**. They remain private evidence, not
publication candidates. Created separate reachable-only output mirrors:

```sh
git clone --mirror --no-local "$run/A-v2.git" "$run/A-v2-clean.git"
git clone --mirror --no-local "$run/B-v2.git" "$run/B-v2-clean.git"
"$PY" -B /tmp/nuvel_dryrun_validate.py A
"$PY" -B /tmp/nuvel_dryrun_validate.py B
```

Validation scans all intended refs/trees and all blobs in these clean stores.
Never upload this whole private run directory or the unfiltered backup/input
mirrors. No GC/pruning/deletion was run on the original or existing backups.

The first preparation attempt had a float line-width error; an initial A callback
also used the wrong library metadata-argument signature. Both aborted attempts
were retained and excluded from the results. Corrected drivers started from new
`A-v2` / `B-v2` mirrors; no original security gate was changed to bypass an error.

### 4. Measured comparison and reference impact

| Criterion | A — Remove | B — Replace |
| --- | --- | --- |
| Commits retained / content affected | 26 / 26 | 26 / 26 |
| Changed commit IDs | **26** | **26** |
| Branch/cached-ref impact | `main` + two cached remote ref values | Same |
| Tag impact | All four tag refs change; three annotated tag objects rewritten | Same |
| Ref names / parent graph / identities / messages | Preserved | Preserved |
| Original 50 PNG/preview blob objects in clean store | **0** | **0** |
| Original embedded PNG payloads / symbol elements / paint bodies | **0 / 0 / 0** | **0 / 0 / 0** |
| Synthetic fixture blob versions | Two retained | Two retained |
| Unexpected source/path/mode changes | **0** | **0** |
| Current HEAD application files changed | Only `ui/index.html` | Only `ui/index.html`; 23 separate material/license files added |
| Current SVG definitions / missing references | **0 / 19 — FAIL** | **19 / 0 — PASS** |
| Current platform PNGs reintroduced | No | No |
| Original fonts, 03-Fluid, license/notices, backend/JS/CSS | Preserved | Preserved |
| Legacy neutral rendering | Artwork utility explicitly stops; not a claim all old builds work | Three versions reproduce identical neutral PNG |
| Git fsck | Passed | Passed |
| Filtering time, excluding prep/validation | About 0.70 s | About 0.67 s |
| Independent replay | Not required to establish observed UI failure | Identical 26-entry commit map and all seven ref values; fsck passed |

Measured trial tips, **not original HEAD**:

- A: `5861b61fb48a94faf4e443db4552b4cf00de22f5`
- B: `58bc46a2113d3c6e2340a4240df0c1e2ea2382a5`

Tag ref object IDs after each trial (annotated entries are tag objects, not
their peeled commit IDs; the lightweight entry is its commit ID):

| Ref | A object | B object |
| --- | --- | --- |
| `refs/tags/v1.1.0` | `8f5724474dd26502a1e6ff1b3e5f554b18880757` | `54d3b117a50ede9a95ba8bbdabab4290d675b77a` |
| `refs/tags/v1.1.2` | `d858daed511225e2a53fe58ae5092d6a92f16bdb` | `771fa3d5e6160d4923604e67289b930d1cb509cb` |
| `refs/tags/v1.1.3` | `c6d925f0ea9b29430e20c2164d46ecf27d778cf1` | `1f9604697e062fbf4093452951610254a59b55de` |
| `refs/tags/v1.1.4` | `fa310160ec75b3deee442b2ab2e684b0dc064bd0` | `86dd6a6affca21552764615706de196693001bf6` |

The bundle-derived trial mirrors represent cached `origin/HEAD` as a direct
ref; its original symbolic alias to `refs/remotes/origin/main` remains intact
in the original checkout. Ref-name/value checks do not claim that the clone
preserved that symbolic representation. Handle it explicitly during any later
approved working-checkout migration; cached remote refs are not push targets.

The exact 26-entry old→new maps and ref maps are private under each trial's
`filter-repo/` directory. Original branch/tag refs remain unchanged. No signed
input commit or tag was found; recheck before a future execution if input changes.

### 5. Application checks, including pending work

Created additional normal working clones from each clean result. Applied the
original tracked binary diff using `git apply --check` then `git apply`, and
copied only baseline untracked source/document files. **No pending work was
committed.** All 183 original intended files other than the deliberately changed
`ui/index.html` hash-match the fresh 184-file baseline. This includes the pending
GPL LICENSE/COPYRIGHT/headers and functional/security changes. An unfiltered
control clone was prepared the same way; its HTML also matches the original.

Do not use a wholesale backup overlay: that would undo sprite remediation.
The exact patch/untracked approach tested here preserves B's replacement HTML.

Commands were run from those isolated evaluation trees, using `python -B` to
avoid writing bytecode into the original interpreter environment:

```sh
"$PY" -B -m unittest discover -s tests -p test_font_assets.py
"$PY" -B -m unittest discover -s tests -p test_platform_registry.py
"$PY" -B -m unittest discover -s tests -p test_download_ui.py
"$PY" -B -m unittest discover -s tests -p test_glass_app.py
"$PY" -B branding.py
"$NODE" tests/test_theme.cjs
"$NODE" tests/test_appearance.cjs
"$NODE" tests/test_fonts.cjs
"$NODE" tests/test_i18n.cjs
"$NODE" tests/test_platform_directory.cjs
"$NODE" tests/test_snapshot_polling.cjs
"$NODE" tests/test_workspace.cjs
```

`$NODE` was the existing bundled Node **v24.22.1** runtime, not a new dependency.
Actual results are the same for A/B except the dedicated SVG integrity gate:

| Check | A | B |
| --- | --- | --- |
| Font tests | 3 passed | 3 passed |
| Platform registry | 7 passed | 7 passed |
| Glass API tests | 9 passed, 1 error | 9 passed, 1 error |
| Legacy download UI module | Import error; its three methods not executed | Same |
| Branding resource check | Passed | Passed |
| JavaScript | All 7 suites passed | All 7 suites passed |
| Dedicated current SVG-reference check | **Failed: 19 missing** | **Passed** |

Python errors are **not silently skipped**: `_tkinter` is unavailable under this
Python runtime; the audio test's `127.0.0.1` server bind raises `PermissionError:
[Errno 1] Operation not permitted`. Both were reproduced in the unfiltered
control clone. This supports their being pre-existing execution-environment
limitations, not regressions caused by either asset transform. It does not
diagnose the previously unresolved native startup failures. No binding to all
interfaces, disabled test or additional Tk runtime was introduced.

The existing JS suites do not detect A's broken symbol references; their passing
does not override the explicit SVG integrity failure. Full app suites, Windows/
macOS packaging, actual native startup/bridge acceptance and real online media
downloads were **NOT EXECUTED**. An optional Safari static-preview attempt did
not complete the local-file confirmation and was canceled; no visual acceptance
is claimed. The temporary task tab was closed afterward.

### 6. Licensing and original-repository integrity

Original historical LICENSE and existing third-party notices stay byte-identical
in every paired snapshot. No retrospective relicensing is performed. B's full
MIT text, selected source and attribution materials are present in all 26
rewritten snapshots. Fonts/OFL and 03-Fluid assets are protected by full tree/blob
comparisons. NÜVEL software licensing does not absorb the MIT art or brand rights.

In the evaluation copies, pending root LICENSE remains the complete 35,151-byte
GPLv3 text with SHA-256
`e79e9c8a0c85d735ff98185918ec94ed7d175efc377012787aebcf3b80f0d90b`;
COPYRIGHT continues GPL-3.0-only / Copyright © 2026 Lumin0usX. These changes are
still uncommitted in the original and were not added to rewritten historical
commits. Binary notice delivery/engine compliance remains a separate blocked track.

Only this planning document is edited in the original source. Fresh checks cover
all 184 intended files (183 unchanged), all 538 regular `.git` files, HEAD, ref
values/symbolic targets, config/index and dirty/staged state. The first full
checkpoint matched all Git files; a later check found one append-only remote-HEAD
reflog change, detailed below. It did not change the ref value; no metadata
restoration was attempted. Earlier private
backup archives were only read; none was overwritten/deleted. All trial clones,
logs and replacement materials are outside the original checkout, under the
owner-only private run directory. Final preservation evidence is saved there.

### 7. Recommendation, limitations and exact approval boundary

**Recommend Strategy B** for any later owner-approved implementation. A has a
smaller filter and no new icon licensing payload, but its actual result removes
the current sprite and leaves 19 unresolved UI references. It is therefore not
an acceptable current-application result. This decision does **not** depend on
requiring every old commit to build. B preserves current icon IDs, passes the
structural guard, retains meaningful history/metadata, preserves pending work
in the integration test, and reproduces the same commit/ref map on replay.

B is more complex: licensed inputs, 23 material/notice files, deterministic raster
adaptation and three paint-body transformations must remain tied to the approved
hashes. The empirical filter times are similar on this small history; they are
not a general performance guarantee. Do not substitute an unreviewed icon set,
modify styles/mappings, drop refs or prune commits without a new trial/map review.

The following still require explicit owner approval **before actual execution**:

1. Accept **this exact B candidate**, its 28-ID/19-source mapping, neutral raster
   and paint adaptation, added MIT files, and intended visual changes. Review
   visual/native behavior in an appropriate environment; current automated checks
   do not establish that every GUI/download path is accepted.
2. Review the private old→new commit/ref maps and approve the real history/ref
   replacement against a freshly verified unchanged input baseline. Preserve
   the original dirty checkout and private backups; do not blindly run this
   filter over it. If new work exists, update the inventory and trial first.
3. Approve migration of pending tracked/untracked work to the reviewed clean
   history, resolve/update stale documentation and separately authorize ordinary
   GPL/functional commits. No blanket archive overlay or reset is authorized.
4. Separately authorize hosted-ref/exposure inspection, collaborator coordination
   and any explicitly enumerated non-fast-forward branch/tag updates to the
   **same GitHub repository**. Do not mirror-push the private run/backups or treat
   local cached origin refs as proof of server state.
5. Separately approve any visibility/publication/release action. Local clean
   output does not remove GitHub caches, PR refs, old release assets, forks or
   other copies. Existing binary release blockers remain; no release is approved.

The isolated comparison is complete; **stop here awaiting owner approval**.
No real rewrite, ordinary commit, push, remote Git fetch or visibility change
was performed. This is a measured remediation candidate, not a guarantee of
legal immunity or full public-release readiness.

### 8. Final preservation evidence and artifacts

`python3 -B /tmp/nuvel_dryrun_final_preservation.py` completed successfully:

| Original-repository check | Actual result |
| --- | --- |
| Intended source/document inventory | 184 files; only this report differs; other **183 hashes unchanged** |
| Raw `.git` regular files | Initial full checkpoint: all **538 hashes unchanged**. Later check: **537 unchanged**, one remote-HEAD reflog gained an entry with identical old/new IDs; actor not established. |
| HEAD, refs and symbolic targets, config/index, staged/dirty status | **UNCHANGED**, original HEAD `edc6736`; no staging/ordinary commit |
| Entire original working tree, including ignored content | **140,741 entries verified** against the earlier complete manifest, with only this report and the expected earlier parent-directory mtime exception allowed |
| Root GPL license | Exact original GPL text/hash **PRESERVED** |
| Git diff integrity, report whitespace, local links/anchors | **PASSED** |

The changed metadata file is `.git/logs/refs/remotes/origin/HEAD`. Comparison
against the fresh task baseline shows one appended `remote set-head` entry;
both object IDs are `edc6736`. The exact prior prefix hash still matches. The
drivers issue no fetch or remote-set-head command against the original, but
the writing process cannot be established from this log alone; no attribution
to a particular application is asserted. All ref values/symbolic targets,
config/index and tracked/untracked state remain unchanged. The log was left
intact to preserve concurrent activity, not overwritten with backup data.
Before any future real rewrite, coordinate repository/background tools and
take a fresh baseline to avoid racing external updates. Private evidence is in
`fresh-reflog-delta.json`; no personal reflog identity is reproduced here.

Private artifacts are under
`$HOME/Library/Application Support/NUVEL-Private-History-DryRuns/20261101T063308Z-1689ba16/`:
`A-validation.json`, `B-validation.json`, `B-replay-validation.json`,
`A-tests.json`, `B-tests.json`, `control-tests.json`, their per-command logs,
`final-original-preservation.json`, the selected verified materials and official
wheel/archive, drivers, commit/ref maps, and clean output mirrors. A completed
report copy and `EVIDENCE-SHA256SUMS` are saved there. Original backups and their
checksum files were not overwritten. Keep the entire run private; it contains
unfiltered inputs/aborted trials and pending source as well as clean candidates.

## Local Strategy B execution — 2026-11-01

The owner explicitly authorized execution of the validated Strategy B locally,
without a push/fetch, ordinary commit, visibility change or release. Execution
record timestamp: **2026-11-01 07:55:32 UTC**. This is the completed local action; the earlier
sections remain a historical audit trail, not a current denial of authorization.

### 1. Preconditions and recoverable backups

All mandatory preconditions passed **before changing original references**:

- HEAD and all seven named refs/symbolic targets matched the approved trial
  baseline. All 620 original object records matched the original backup: no new
  commit/tag objects, branches, tags, stash or other published ref appeared.
- Original index had no staged diff, unmerged entries, assume-unchanged or
  skip-worktree flags. It contained 163 ordinary cached entries. No active
  merge/rebase/cherry-pick state, alternate object store, linked worktree, sparse
  checkout or custom absolute worktree configuration was present.
- Working status was **95 modified tracked paths / 21 untracked paths**. All
  184 intended source/document files matched the completed trial state; only
  the previously authorized plan update differed from the trial's initial
  baseline and matched its final saved copy exactly.
- Original backup `20261101T060418Z-1e1f6c09`: all six primary SHA-256 checks
  passed. Trial `EVIDENCE-SHA256SUMS` passed for the frozen drivers, commit/ref
  maps, official wheel/archive, selected SVGs, PNG and notices.
- The installed filter-repo implementation was byte-compared with its verified
  PyPI wheel, in addition to the 2.47.0 / `a40bce548d2c` version evidence.
- Created a new **complete** private backup without overwriting earlier backups:
  `$HOME/Library/Application Support/NUVEL-Private-History-Backups/20261101T072440Z-3d4df95b/`.
  Its working-tree archive includes ignored environments/apps/dist/logs and all
  uncommitted work: 140,741 entries / 124,302 regular files. Archive-member
  content hashes, modes and symlink targets passed verification; original files
  were rechecked unchanged after backup. Raw `.git` was separately archived.
- Tested recovery into a separate directory: all **620 objects**, all seven
  ref values, original config/index, 184 intended files and exact dirty state
  recovered. `git fsck` reported only the previously known dangling tag. Bundle
  recovery alone contains 619 objects; raw Git backup preserves the extra tag.

GitHub Desktop was normally quit via its application menu and verified stopped
to reduce concurrent refresh risk. No preferences or Git configuration were
changed and no Fetch/Push button was used. It remains closed after completion.
The previous same-ID reflog append was retained in the fresh/original metadata,
not attributed to a particular process or silently rolled back.

### 2. Exact procedure and operational preservation

Used the **same frozen Strategy B driver and replacement inputs**, in a fresh
execution area. A new isolated rewrite and reachable-only clean clone produced
the exact approved 26-entry commit map and all seven ref values, including tip
`58bc46a2113d3c6e2340a4240df0c1e2ea2382a5`. There was no filtering deviation.

Prepared a normal working clone of that clean result. Applied the original
pending binary patch with `git apply --check` / `git apply`, copied baseline
untracked files, and verified all protected source hashes/status before use.
No uncommitted change was staged or committed. Copied the original config,
description, hooks, info/exclude and last commit-message file to preserve local
workflow settings. Remote config is byte-identical; repository path/name and
`main` tracking configuration remain the same.

The local activation used a journal and owned Git write-lock files. After a
final unchanged-input check while locks were held, installed only:

- `ui/index.html` from the exact validated B candidate, replacing only the
  approved sprite; this file had no user-uncommitted edit before remediation.
- The 23 approved `third_party/feather/` material/source/license files, already
  recorded in the rewritten history. No application backend, JS or CSS body was
  overwritten by this operation.

Moved the complete original `.git` outside the repository, then activated the
prepared clean `.git`. Ignored files and other working files remained in place;
there was no worktree reset, clean, stash, wholesale archive overlay or platform
build. Verified refs, pending diff/status, source hashes and fsck before releasing
only the transaction's own locks in the active Git directory. No active lock
files remain.

Private complete original metadata is retained at
`$HOME/Library/Application Support/NUVEL-Private-History-Executions/20261101T072137Z-cae7e32c/original-git-metadata-retained/`.
It includes original reflogs, FETCH_HEAD and the unreachable tag. This frozen
directory also contains the transaction's old-side lock markers; use the
**lock-free fresh Git archive** for a normal restore, or inspect a copy before
removing only those markers. Do not run a blind restore over current work.

Metadata handling is explicit:

- `HEAD` remains symbolic to `refs/heads/main`; cached `origin/HEAD` remains
  symbolic to `refs/remotes/origin/main` rather than the bare trial's direct ref.
- Existing `ORIG_HEAD` was remapped through the **already approved commit map**:
  `faedc6c345f0a82d1cb47faaf03ea3fce6691b6b` →
  `e0d77923d49ec17d6335c841f0573b49aa81cf9d`.
- Old FETCH_HEAD/reflogs were retained privately, not imported as active records
  referring to the old object store or pretending the rewritten history was
  fetched from GitHub. No named remote-tracking ref was removed.
- Both cached remote-tracking values were mapped locally. They are **not a
  current observation of GitHub** and must not be used as the server's expected
  old lease values. Original remote settings remain unchanged.

### 3. Original and rewritten HEAD; complete commit mapping

- Original: `edc6736259a63d25de5fab8e231b642f2c123e6b`.
- Rewritten active local HEAD: `58bc46a2113d3c6e2340a4240df0c1e2ea2382a5`.
- Exactly **26 commits retained / 26 commit IDs changed**, with original parent
  relationships, messages, author/committer/tagger identities and timestamps
  preserved by the approved transform. No ordinary new commit was made.

| Original commit | Rewritten commit |
| --- | --- |
| `31c8e9afa6c09b1106aabb839620e2ddeab62d6d` | `6d7c7d7593a120ebe1fc454df1b3e097222bcf57` |
| `5d6735989f3bdd63b4e8c9d50954c84cec73de47` | `3f4e535348f883982e20ccbcfafd4d66653f1ed2` |
| `965b01a12ab19739e3a55f0715f5609d700cf8ad` | `349fc2f20501ef9ac60cff618b8ff055e2a11769` |
| `eb38d659348d38418eeb8913bf0e3c73a0b1e613` | `bab58c0bd3cafd6a0e3c9c6d84022a5fb14d84e5` |
| `61e86a9a5a9469720e10ca365515027b1c7487e0` | `b9ae8ab2b86df8fa49592af226f2965203871414` |
| `c9848ac371c982cb92f88eb35db514242c29ac10` | `6768635a324caa31229e2465f07ae902a5380525` |
| `ff073c3caf595b14c8847f756d32e464906cc8c3` | `66fd24798701dc8914c9a814f34164e6c78053ba` |
| `fd419fe016432ed3df76c3a9026efe35000597ab` | `ff020be19fb63073eb81907d2b8840c1fa4dc1c1` |
| `80c771381cc132fbe45de36780ff051dcb71055e` | `284739ae2ed28df1cf7fcdc82dc55ed93b88aa4c` |
| `4745c9d1d9131018a3cd6047c2885d57dd875ba9` | `54d3b117a50ede9a95ba8bbdabab4290d675b77a` |
| `ecd5ef0d85c59c0b05b47aac5d9096f4dbea28b6` | `eb150abe52cf34bfbe553f62178da7b8dfd354b8` |
| `9133cb5966d25ab6473fb64ef076d8b9237e2725` | `458ffc0ea8b9f69d39910498e3c2d6d4100102ba` |
| `31a7b24a3f9bb1f031b849ff67369f77cf906da5` | `3023ab0d81d6ee9757f368272159cde62ab95de2` |
| `5547f83f78c1ecd119c2aa0b4a0ceb6afe7031b3` | `29c5e431d6558bc06d481f7738a6232de440c22a` |
| `6de289c87c1a6d203358ea18b01b934ff4262b3f` | `fa85ed7e8c3c73a3a023d09edd81078baeae5c95` |
| `72d69ccc40734859dcb96e2da8a0f9ed2e515c41` | `cdb318d17e9286289a10d3e25ba1217de4e21dbc` |
| `1f171c05d6511937c49b81447e380ab90d2b82ea` | `b1a4c945bf7f151ec7db5ec4f9592722c540f3fb` |
| `46d134336d127c01e410b0a8a84cac0b1503ea39` | `66f103056b01b0cf721a104accb29f501193fb9a` |
| `b64a7d1c429ea2b2f6e5bf4c08ba55021f4460cb` | `f2634ee506e24a270bef812e6742d02f98a1cda2` |
| `5e8fe5e5f51e1db75690fe4cacf73ee99dcb5d33` | `d6d069ce82c30746590acc2a51d9b901c9e91a70` |
| `faedc6c345f0a82d1cb47faaf03ea3fce6691b6b` | `e0d77923d49ec17d6335c841f0573b49aa81cf9d` |
| `685456e98d16eca43c934400299bdc2b2a3dc100` | `e40a939395592f43e133694164ec96c4be9cbb6d` |
| `c2e6ea6050cb092a5163c1cea9411b1522247216` | `3c30248cf0a788628872d13e0d56ddb197438b66` |
| `b6b2161520131e43c33999d88498853f57c3a67a` | `94fbe94ef253dbccec1dfbaf07bedf5c3e73256a` |
| `ea27c53791b08c7b5cb52a0abd07392691fb897e` | `07809231a97f8eb394edc50980a9e6138667ff96` |
| `edc6736259a63d25de5fab8e231b642f2c123e6b` | `58bc46a2113d3c6e2340a4240df0c1e2ea2382a5` |

### 4. Reference mapping

Ref object IDs below distinguish the three annotated tag objects from the
lightweight v1.1.0 commit target. Names are preserved; only their approved object
values change. No original signature was present to invalidate or silently strip.

| Ref | Original object | Rewritten local object |
| --- | --- | --- |
| `refs/heads/main` | `edc6736259a63d25de5fab8e231b642f2c123e6b` | `58bc46a2113d3c6e2340a4240df0c1e2ea2382a5` |
| `refs/remotes/origin/HEAD` | `edc6736259a63d25de5fab8e231b642f2c123e6b` | `58bc46a2113d3c6e2340a4240df0c1e2ea2382a5` |
| `refs/remotes/origin/main` | `edc6736259a63d25de5fab8e231b642f2c123e6b` | `58bc46a2113d3c6e2340a4240df0c1e2ea2382a5` |
| `refs/tags/v1.1.0` | `4745c9d1d9131018a3cd6047c2885d57dd875ba9` | `54d3b117a50ede9a95ba8bbdabab4290d675b77a` |
| `refs/tags/v1.1.2` | `ddad57e3db6c79b4d8f5e19fbf62e535a52e358a` | `771fa3d5e6160d4923604e67289b930d1cb509cb` |
| `refs/tags/v1.1.3` | `fb7ecb41c722e5ae27f83a592b123eaa9309da3f` | `1f9604697e062fbf4093452951610254a59b55de` |
| `refs/tags/v1.1.4` | `2345560063cd97c65e65a1f0a9255d5f41e225c1` | `86dd6a6affca21552764615706de196693001bf6` |

`origin/HEAD` keeps the symbolic relationship described above; the table shows
its resolved object. These are local values only. No branch/tag on GitHub was
updated, and no hosted release/source archive/cache was inspected or removed.

### 5. Preserved work, asset removal and licensing

Immediate post-activation checks on the real repository passed:

- **Tracked pending binary diff exactly byte-identical** to before remediation.
  Status remains 95 modified / 21 untracked; staged diff remains empty. All
  pre-existing files except the approved HTML hash-match their originals at
  activation. This report is then updated as the execution record; other pending
  files are retained exactly. No user work is discarded.
- All seven refs match the approved map; all reachable commits are exactly the
  26 approved new commits. No refs/original or replace refs expose old history.
- All original 50 PNG/preview blob objects are absent even from the **active
  object store**, not merely absent from HEAD. All-ref/blob searches found zero
  original embedded PNG payloads, old SVG elements or old paint bodies. Two
  synthetic fixture versions remain unchanged.
- Current HTML has **19 identifiers / zero missing references**. It exactly
  matches the approved replacement HTML. The current text-only platform list
  remains; historical placeholder PNG paths were not reintroduced into HEAD.
- Full Feather MIT text/attribution is present in all 26 rewritten snapshots;
  23 installed material files match approved hashes. Historical first-party
  LICENSE and legitimate notices remain as in the approved history. Fonts/OFL
  and 03-Fluid were not modified or relicensed.
- Working-tree root LICENSE remains the complete 35,151-byte GPLv3 text,
  SHA-256 `e79e9c8a0c85d735ff98185918ec94ed7d175efc377012787aebcf3b80f0d90b`.
  COPYRIGHT still selects **GPL-3.0-only / Copyright © 2026 Lumin0usX**.
  These pending GPL changes remain **uncommitted**, as requested. The historical
  root license text was not retroactively rewritten.
- `git fsck --full` passes. Active transaction locks: zero.

Old target data intentionally remains in private backups and ignored old build
output, not in the active rewritten Git history. This is not filesystem-wide
erasure or a claim that data was removed from GitHub/other devices.

### 6. Actual post-execution tests

Ran on `/Users/<owner>/ytdl-studio` after activation with the same existing
Python/Pillow environment and Node v24.22.1, writing logs outside the source:

```sh
python -B -m unittest discover -s tests -p test_font_assets.py
python -B -m unittest discover -s tests -p test_platform_registry.py
python -B -m unittest discover -s tests -p test_download_ui.py
python -B -m unittest discover -s tests -p test_glass_app.py
python -B branding.py
node tests/test_theme.cjs
node tests/test_appearance.cjs
node tests/test_fonts.cjs
node tests/test_i18n.cjs
node tests/test_platform_directory.cjs
node tests/test_snapshot_polling.cjs
node tests/test_workspace.cjs
```

| Actual result | Outcome |
| --- | --- |
| Fonts | 3 passed |
| Platform registry | 7 passed |
| Glass API | 9 passed, 1 localhost-bind error |
| Legacy download UI | Module import error for `_tkinter`; its three methods not executed |
| JavaScript | All 7 suites passed |
| Branding resource check | Passed |
| History/assets/GPL/reference validation | Passed |

Thus selected Python checks report **19 passed and two errors**, including the
module-import error. Both errors match the approved trial and unfiltered control:
unsupported `_tkinter` module and `PermissionError: [Errno 1] Operation not
permitted` when binding `127.0.0.1`. No test was deleted, disabled, mocked into
passing or changed to bind all interfaces. No new regression was identified in
these checks; this is not a claim all application tests pass. Full suites,
visual/native startup/bridge, real online downloads and platform packaging were
not run. Existing Windows/macOS binary release blockers remain independent.

### 7. Deviations and next steps before updating GitHub

**No deviation in filtering rules, replacement bytes, commit map or named-ref
mapping.** Operational differences from the disposable trial were necessary
for a real dirty checkout: a fresh complete backup/recovery test, temporary
Git-client pause, preserved original config/hooks/local excludes, journaled Git
directory replacement, original symbolic aliases and ORIG_HEAD handling. All
original Git data is retained privately. No unrelated application code changed.

This local task is complete. The following require a later separate approval:

1. Review the preserved pending GPL/functional work and update now-stale source
   publication wording (e.g. old “Feather not yet included” / unknown-sprite
   statements). Then authorize the appropriate ordinary commits. This task did
   not commit those changes or change other existing documentation files.
2. Coordinate devices/collaborators and authorize a fresh remote inspection.
   GitHub still has its prior history unless changed independently; no live
   remote state was verified here. Review remote-only refs, release artifacts,
   PR/caches and exposure separately.
3. Only after that, approve explicit guarded non-fast-forward updates for main
   and the four reviewed tags using actual server expected-old values. Do not
   mirror-push the backup/execution folders or use locally remapped origin refs
   as proof of the server state. No push is authorized by this completed task.
   A targeted read of the four mapped local tag trees found a tag-push trigger
   and publish code in each `.github/workflows/release.yml`. Hosted Actions
   settings were not inspected. Review/approve a way to prevent unintended
   release automation before updating those tags; pending manual-only workflow
   edits in today's working tree do not alter the older tag-tree copies.
4. Plan migration of other old-history clones while preserving their local
   work. Do not instruct clients to reset/clean away changes. Avoid automatic
   Fetch/Pull/source-updater operations in this rewritten checkout before the
   remote cutover: an old server history can reintroduce old cached refs/objects.
   GitHub Desktop remains closed; no configuration was changed to disable it.
5. Visibility changes, public source publication and binary releases need their
   own approval/readiness checks. No installer/build/release/upload occurred.

### 8. Execution evidence

Private execution area:
`$HOME/Library/Application Support/NUVEL-Private-History-Executions/20261101T072137Z-cae7e32c/`.
It contains the pre-execution snapshot, exact pending patch, fresh rewrite/maps,
prepared validation, activation journal/result, retained original Git metadata,
post-activation asset validation and post-test logs/results. Fresh complete
backup/recovery evidence is at the location in section 1. The old and fresh
backups were not overwritten or deleted.

Final whole-working-tree/ignored-file preservation checks are recorded after
execution below. Keep these areas private: they include old history, ignored
artifacts and uncommitted source. None is a publication/upload directory.

### 9. Final post-execution preservation result

`python3 -B /tmp/nuvel_history_execution_final.py` **PASSED** after the real
activation and targeted tests:

| Check | Actual result |
| --- | --- |
| Entire working tree outside active `.git`, including ignored files | **140,767 entries verified**: 140,741 original entries preserved, plus 23 approved material files and three directories |
| Existing-file changes | Only approved `ui/index.html` and this updated report; other **182 intended source/document files byte-identical** |
| Ignored files, modes and symlink targets | **Preserved**; no venv/dist/app migration or cleanup |
| Original Git file data | All original Git file bytes preserved in retained metadata and the fresh recoverable archive |
| Pending tracked work | Complete pre-execution binary diff remains **byte-identical** |
| Status / staging | **95 modified / 21 untracked**, same as before; staged diff empty |
| Main/tags/cached refs and symbolic aliases | Exact approved mapping and original alias relationships |
| Remote/config | Exact original bytes and URL; no remote write/fetch |
| Git fsck, diff integrity, report links/whitespace | **Passed** |
| Root GPL text/hash | **Preserved**, still pending/uncommitted |

Evidence is in `final-preservation.json`, `post-activation-validation.json`,
`post-tests.json`, `local-tag-workflow-observation.json` and the activation
journal under the private execution area. A completed report copy, copies of
the execution drivers and an evidence checksum list are retained there. No
earlier backup or evidence file was overwritten or deleted. Local remediation
is complete; stop before any commit, push, visibility or release action.
