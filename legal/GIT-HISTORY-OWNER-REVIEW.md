# NÜVEL Studio — Git History Owner Review

Inspection date: 2026-11-01. Local HEAD: `edc6736259a63d25de5fab8e231b642f2c123e6b`.
Purpose: a practical, read-only owner inventory before a possible Private → Public
visibility change. This is not a publication decision or another full dependency/
binary compliance audit. The owner chooses what to keep or remediate.

During that read-only inspection only this report was created. No existing file, asset, Git object/ref, commit,
configuration, remote or visibility was changed; no fetch, push or publication
was performed. Pre-existing working-tree changes were preserved.

## Owner follow-up — targeted asset remediation, 2026-11-01

This addendum records decisions after the read-only inspection below; no Git
history/ref was changed. The earlier inspection scope/results remain evidence.

- **G01/G02 — KEEP, accepted.** The owner accepts public disclosure of the
  existing Git author/committer email, historical Windows development path and
  Lumin0usX identity. No further approval or rewrite is needed for these findings.
- **G04 — origin confirmed.** The 03-Fluid kit is **AI-generated artwork created
  using OpenAI ChatGPT Image Generation at the direction of the project owner.**
  Existing artwork terms are unchanged. No automatic copyright, exclusivity,
  third-party clearance or trademark registration is claimed.
- **G03 — sourcing agent confirmed, upstream rights still UNKNOWN.** Historical
  platform artwork was sourced by Codex. This is not a license. Options A keep
  with established rights/use basis, B separately approved targeted history
  remediation, C keep private are in
  [RELEASING.md](RELEASING.md#source-publication-remediation-plan--approval-required).
- **G05 — UNKNOWN.** No source/creator grant for the 19 SVG symbols was found.
  See the proposed verified-license replacement/mapping and scoped GPL commit
  plan in [LICENSE-RESOLUTION.md](LICENSE-RESOLUTION.md#targeted-asset-remediation-and-commit-preparation--2026-11-01).

The remaining material asset review groups are G03/G05. G06 remains an ordinary
pending commit/publication workflow step. Keeping the same repository/history
is the default; no visibility decision is made for the owner.

## 1. Git history overview and evidence of prior pushes

| Item | Local evidence |
| --- | --- |
| Commits inspected | 26, from `31c8e9a` (2026-10-17) to `edc6736` (2026-10-31); linear history, no merge commits. |
| Local branches | `main` at `edc6736`, tracking `origin/main`. |
| Remote-tracking refs | `origin/main` and symbolic `origin/HEAD`, both resolving to `edc6736`. These are local caches, not fresh server observations. |
| Current tag refs | Four; details below. |
| Local object database | 620 objects: 501 blobs, 89 trees, 26 commits, four annotated-tag objects. 619 appear in the refs/reflog object traversal; one additional unreferenced tag object was inspected. |
| Scope completeness | All locally available commit trees, file/path aliases and blobs were inspected; no blob skipped for size. Repository is not shallow. Content/tree inspection found no local LFS pointer, gitlink or promisor pack; no remote completeness claim. |
| Configured fetch remote | `origin` → `https://github.com/Lumin0usX/nuvel-studio.git`. |
| Configured push remote | Same `origin` URL. No embedded userinfo/password was present in the inspected URL. |
| Prior push evidence | The local `origin/main` reflog explicitly records `update by push` at `edc6736`, `ea27c53`, `b6b2161` and earlier commits. This is strong local evidence of previous pushes, not verification of the repository's current state on GitHub. |

No remote was contacted. GitHub may contain other refs, release assets, logs,
attachments or cached objects absent from this checkout. Their existence,
visibility and contents have **not** been inspected in this task.

### Current tags

| Tag | Ref type | Tag object, if annotated | Target commit |
| --- | --- | --- | --- |
| `v1.1.0` | Lightweight | — | `4745c9d` |
| `v1.1.2` | Annotated | `ddad57e3db6c` | `31a7b24` |
| `v1.1.3` | Annotated | `fb7ecb41c722` | `5547f83` |
| `v1.1.4` | Annotated | `2345560063cd` | `6de289c` |

The additional local tag object `8249834806a3` says `v1.1.2` and targets
`31a7b24`, but is not the current tag ref. It is an ordinary unreferenced Git
object; see G10.

## 2. Grouped owner-review inventory

The following counts/ratings describe the original inspection's **grouped
review entries**, not repeated hits. Read their current disposition in the
owner follow-up above; G04's unknown-origin question has since been answered.

| Severity | Count |
| --- | --- |
| CRITICAL | 0 |
| HIGH | 0 |
| MEDIUM | 3 |
| LOW | 3 |
| INFORMATIONAL | 4 |

No confirmed active credential, private key, highly sensitive personal record or
clearly unauthorized material was identified. Uncertain rights are classified
MEDIUM, not treated as proven infringement. Ordinary Git identity/path exposure
is LOW unless the owner has a stronger privacy requirement. These ratings do
did not assume consent; G01/G02 disclosure has since been expressly accepted.

**HEAD means the committed tree at `edc6736`, not the modified working copy.**

| ID | Severity | Category | File / Git Object | Commit | Finding | Why It Matters | Recommended Action |
|----|----------|----------|-------------------|--------|---------|----------------|--------------------|
| G01 | LOW | Git identity / optional privacy | Author/committer fields in all 26 commit objects; tagger fields in the three referenced annotated tags and the unreferenced tag. Present in HEAD metadata: **YES**. | `31c8e9a`–`edc6736`; tag targets `31a7b24`, `5547f83`, `6de289c` | One identity: public alias **Lumin0usX**, email **`***@gmail.com`**. No additional real-name identity was found in these metadata fields. | Public Git history ordinarily exposes names, emails and timestamps. A personal-looking contact address can attract spam or link identities, but is neither a credential nor automatically a high-risk leak. | **KEEP — OWNER ACCEPTED.** No metadata rewrite is required for this contact/attribution. |
| G02 | LOW | Local development path / optional privacy | `BUILD-VERIFICATION.md`; HEAD blob `c4e8005a5e68`, line 170. Present in HEAD: **YES**; working-copy text was already redacted before this inspection. | First occurrence `46d1343`; latest `edc6736`; five blob versions listed below | A Windows user-profile/project path, shown only as `C:\Users\<redacted>\Desktop\NÜVEL Studio` here. | Reveals a local username and directory organization, not filesystem access, a password, phone number or street address. This is normal development-path exposure with an optional privacy cost. | **KEEP — OWNER ACCEPTED.** Current neutral wording may remain; no historical path rewrite is required. |
| G03 | MEDIUM | Historical platform artwork / provenance | `assets/platforms/*.png` (50 paths), `assets/platforms-preview.png`, old graphics in `build_platform_icons.py` and PNG data URLs in `ui/index.html`. PNG/preview in HEAD: **NO**. Generator/HTML paths in HEAD: **YES**, with the old graphics removed. | Added `31c8e9a`, `5d67359`, `c9848ac`; removed/replaced `edc6736` | Recognizable platform marks remain in older commits. Scripted drawing/source and system-font rendering are visible; a platform-specific redistribution grant is not established. Rights status: **UNKNOWN**. | Copyright, trademark, attribution and applicable permission are different questions. Drawing a mark locally does not settle them; a support-list use is not automatically infringement. Deleting today's PNGs does not erase their old copies, HTML embeddings or generator coordinates. | **OWNER DECISION**: verify the applicable rights/basis and retain necessary attribution. KEEP history if that basis is satisfactory. Only if needed, review targeted REMOVE/REPLACE options covering all representations; no blanket rewrite or deletion is recommended by default. |
| G04 | MEDIUM | NÜVEL brand artwork / provenance | All 15 files under `ui/brand/` and three native icon files under `assets/branding/`. Present in HEAD: **YES**. | First added `31a7b24`; no subsequent asset-byte revision found | Selected 03-Fluid exports and documented conversions. Fifteen HEAD files exactly match the supplied kit; owner has since confirmed ChatGPT Image Generation at their direction. Existing artwork terms are unchanged; no new license or statutory rights guarantee is made. | Origin matching is useful evidence but does not prove ownership or grant rights. The separate software license does not automatically license artwork or trademark use. No registration is asserted. | **KEEP.** Owner-confirmed AI provenance is documented in BRAND-NOTICE.md. No new artwork license, human authorship or guaranteed rights is inferred. |
| G05 | MEDIUM | Inline SVG symbol provenance | `ui/index.html` symbol definitions. Present in HEAD: **YES**, 19 symbols. | Nine symbols already in `31c8e9a`; 19-symbol sprite first in `5d67359` | No identified upstream icon library/license or creator grant was found for the shapes. Origin/rights: **UNKNOWN**; no copied-code violation is established. | Could be original or adapted geometry. Generic shapes and absence of attribution alone do not prove infringement or originality. A file-wide GPL assumption would not establish ownership. | **OWNER DECISION**: confirm whether these are owner-created or identify any source/license. KEEP if rights are established; consider a properly documented replacement only if needed and separately approved. |
| G06 | LOW | Committed version versus intended license | `LICENSE` in HEAD: **YES**, Proprietary. Current working-copy GPL text and new `COPYRIGHT`/`BRAND-NOTICE.md` are not recorded in HEAD; the latter two are working-copy-only files. | `LICENSE` first added `31c8e9a`, still unchanged in `edc6736`; no commit for pending GPL adoption | The owner's selected GPL-3.0-only implementation is in the dirty working tree, while the cached pushed tip predates it. | A visibility change does not publish uncommitted edits. Historical license texts are ordinary development records and need not be rewritten merely because the project changes its current license. | **OWNER DECISION**: review and record the already-selected GPL/source changes in an ordinary forward commit/push in a separately authorized task. **KEEP** historical notices; no new license decision or history rewrite is proposed here. |
| G07 | INFORMATIONAL | Fonts / required attribution | `ui/fonts/*.ttf`, 16 `*-OFL.txt` notices and `ui/fonts/catalog.json`. Present in HEAD: **YES**. | First added `ecd5ef0` | 16 families / 22 font files with local source/hash records, OFL notices and matching embedded OFL metadata. Licensor contact addresses appear in notices/name tables. | These are normal third-party assets with documented terms, not the owner's private credentials. Copyright/license contacts are part of attribution; removing them indiscriminately can be harmful. | **KEEP** fonts with their applicable copyright/license notices. Preserve source/hash records and OFL conditions; this inventory is not another full font licensing audit. |
| G08 | INFORMATIONAL | Synthetic test data / detector false positives | `tests/test_update_project.py`, `tests/test_repository_audit.py`, `tests/test_app_updates.py`, `tests/test_glass_app.py`, `tests/test_ui_preferences.py`; SSH URL examples in `update_bootstrap.py`, detector definitions in `repository_audit.py`. Present in HEAD: **YES**. | Examples begin `31c8e9a`, `5d67359`, `eb38d65`, `4745c9d`, `faedc6c`, `edc6736` as applicable | Reserved-domain test identities, mocked authorization/cookie preferences, deliberately constructed scanner fixtures and SSH URL syntax. No genuine account credential was confirmed in them. | A token-shaped fixture, a cookie-mode string or SSH URL is not automatically a leaked credential. Context matters; counts are inflated by old versions of the same tests. | **KEEP** legitimate tests/examples. Continue using synthetic inputs; do not delete tests or weaken detectors to reduce matches. |
| G09 | INFORMATIONAL | Development records / ordinary dependency references | `BUILD-VERIFICATION.md`, `legal/AUDIT.md`, `legal/FREEWARE-PERMISSION-DRAFT.md`, `requirements.txt`, native build scripts. Present in HEAD: **YES**. | Representative introductions `31c8e9a`, `80c7713`, `31a7b24`, `edc6736` | Technical test/build outcomes, historical proposals, public project/platform references, local log filenames and dependencies. No separate sensitive business note, internal production endpoint or real debug dump was confirmed. The path field is handled separately in G02. | Public readers can see development limitations and past design/license intentions. These are ordinary portfolio records, not inherently secret. Referencing FFmpeg/yt-dlp/gallery-dl is not proof their binaries are committed. | **KEEP** useful provenance and engineering records. Optional forward editorial clarification is reasonable; historical drafts should be read as dated records, not silently erased or treated as active grants. |
| G10 | INFORMATIONAL | Unreferenced local tag object | Tag object `8249834806a3`, labelled `v1.1.2`; not the current `refs/tags/v1.1.2`. In HEAD tree: **NO**; current ref: **NO**. | Target `31a7b24` | A previous tag object remains locally; current `v1.1.2` uses `ddad57e3db6c`. | Unreferenced objects are normal Git storage artifacts. A ref-oriented push does not select this object as a current tag; this inspection cannot establish whether GitHub already stores or serves it. Its tagger contact is included in G01. | **KEEP** the repository unchanged. No pruning/ref deletion is needed for this finding alone. Treat private backups/object stores appropriately if the owner later chooses comprehensive identity remediation. |

## 3. Exact historical asset inventory

First-appearance dates/commits below describe this Git history, not independently
verified creation dates or copyright authorship.

### Platform PNGs: first appearance and removal

Every filename in the following groups is under `assets/platforms/`.
All 50 are absent from HEAD and were removed in `edc6736`.
These are filename inventories for G03, not 50 separate violations.

First added in `31c8e9a` (11 paths):

```text
bilibili.png
dailymotion.png
facebook.png
instagram.png
pinterest.png
reddit.png
tiktok.png
twitch.png
twitter.png
vimeo.png
youtube.png
```

First added in `5d67359` (19 paths):

```text
archive.png
audiomack.png
bandcamp.png
bluesky.png
deviantart.png
douyin.png
flickr.png
imgur.png
mixcloud.png
niconico.png
pixiv.png
rumble.png
rutube.png
snapchat.png
soundcloud.png
streamable.png
tumblr.png
unsplash.png
vk.png
```

First added in `c9848ac` (20 paths):

```text
applepodcasts.png
artstation.png
audius.png
behance.png
fivehundredpx.png
imgbb.png
kick.png
lensdump.png
linkedin.png
medal.png
ninegag.png
odysee.png
peertube.png
pexels.png
rednote.png
ted.png
telegram.png
wallhaven.png
weibo.png
wikimediacommons.png
```

There are 49 distinct PNG blobs because `douyin.png` and `tiktok.png` share
identical content. The preview `assets/platforms-preview.png` was first added
in `31c8e9a`, last present at `ea27c53`, and removed in `edc6736`.
No separate preview author/license evidence was identified.

Relevant representations, all part of G03:

| Representation | First / changes | HEAD state | Provenance/rights evidence |
| --- | --- | --- | --- |
| PNG exports | 11 in `31c8e9a`, +19 in `5d67359`, +20 in `c9848ac` | Removed in `edc6736` | Historical generator draws marks; no blanket platform rights grant established. |
| PNG data URLs in `ui/index.html` | 11 → 30 → 50 in those same commits; later HTML revisions retain 50 | Zero platform PNG data URLs at `edc6736` | Embedding is another copy of artwork; deleting external PNG paths alone would not address these historical copies. |
| Graphic-generating `build_platform_icons.py` | Introduced `31c8e9a`, expanded `5d67359`/`c9848ac` | Replaced with text-only catalog refresh at `edc6736`; path remains | Coordinates/drawing and available system-font rendering are visible. Whether a particular mark/use needs permission is not decided here. |
| Preview PNG | `31c8e9a` | Removed in `edc6736` | Separate creator/permission evidence UNKNOWN. |

A rights clarification or appropriate permission may allow preserving these
historical records. If the owner instead chooses removal, the scope must
consider the old HTML/generator/preview as well as PNG files. Removing a tag
alone would not hide commits that remain ancestors of main. Historical image
removal may impair old checkouts; preserve today's working application and
review any proposed changes separately.

### 03-Fluid exports and native icons

All files below first appeared in `31a7b24` (2026-10-23), still exist in HEAD,
and have no subsequent asset-byte change in the inspected commit history:

```text
ui/brand/apple-touch-icon.png
ui/brand/favicon-16.png
ui/brand/favicon-32.png
ui/brand/favicon-48.png
ui/brand/favicon.ico
ui/brand/favicon.svg
ui/brand/icon-192.png
ui/brand/icon-512.png
ui/brand/nuvel-primary-black.svg
ui/brand/nuvel-primary-white.svg
ui/brand/nuvel-small-black.svg
ui/brand/nuvel-small-white.png
ui/brand/nuvel-small-white.svg
ui/brand/nuvel-wordmark-black.svg
ui/brand/nuvel-wordmark-white.svg
assets/branding/app-icon-1024.png
assets/branding/app-icon.ico
assets/branding/app-icon.icns
```

The 15 `ui/brand/` HEAD files byte-match selected exports in the supplied
`NUVEL-Studio-Brand-Kit-v1/03-Fluid` collection. The three native icons have a
documented rendering/export path through the favicon/PNG master and
`build_brand_icons.py`; they were not regenerated. The usage guide identifies
no separate artwork license. The owner has since confirmed ChatGPT Image
Generation at their direction. This establishes declared provenance, not
automatic copyright, exclusivity or third-party clearance; terms are unchanged.

The full external kit, its other design direction, master/preview/PDF collection
and the owner's desktop directory are not automatically included in this Git
repository. No trademark registration is inferred from the name or files.

### SVG symbols, fonts and other binaries

- SVG symbols already exist in `ui/index.html` at `31c8e9a` (nine); the
  19-symbol sprite appears at `5d67359` and remains in HEAD. An external icon
  library/source grant was not established. Record creator/source confirmation
  if available; absence of a notice is not proof of copying or original authorship.
- Fonts, notices and the catalog all originate in `ecd5ef0` (2026-10-21) in
  this local history and remain in HEAD. Their exact filenames/source URLs/
  notice mapping are in `ui/fonts/catalog.json`; normal licensor attribution
  should remain. No separate image/illustration collection or copied third-party
  source library was identified beyond the asset/source representations described
  here; no exhaustive originality claim is made.
- No PE/ELF/Mach-O/ZIP payload header was found in the inspected historical blobs,
  and no installer/executable/private-key/HAR/log payload appeared by reviewed
  historical filename suffix. Font/image/icon binaries are intentional assets,
  not runnable engines. FFmpeg, bundled Python, gallery CLI binaries and native
  libraries in ignored local builds were not re-audited and are not shown by
  this evidence to be committed Git payloads. GitHub release assets are a
  different store and were not inspected.

## 4. Git identity and personal-path detail

| Metadata role | Distinct name/email identities | Names observed | Email domains | Redacted address |
| --- | --- | --- | --- | --- |
| Author | 1 across 26 commits | Lumin0usX | `gmail.com` | `***@gmail.com` |
| Committer | 1 across 26 commits | Lumin0usX | `gmail.com` | `***@gmail.com` |
| Tagger | 1 across four local tag objects, including the unreferenced one | Lumin0usX | `gmail.com` | `***@gmail.com` |

There is **one distinct name/email identity across all roles**. No second personal
Git identity, owner's legal name beyond the public alias, personal telephone/
residential address or real personal test record was confirmed in the inspected
contexts. Font licensors' names are legitimate attribution, not treated as the
owner's private identity. This is a scoped negative finding, not proof that
arbitrary encoded text or image pixels cannot contain information.

The alias is already the project's intended public attribution. The Gmail
address looks like a personal contact rather than a GitHub no-reply address;
whether it is intentionally public is the owner's choice. It does not grant
account access. Setting a new email or adding a mailmap later can change future
or displayed attribution without erasing the original commit fields.

G02's five historical documentation blobs:

| Blob | Containing commits | Location in that blob | HEAD? |
| --- | --- | --- | --- |
| `451d2abd3c81` | `46d1343`, `b64a7d1`, `5e8fe5e`, `faedc6c` | `BUILD-VERIFICATION.md:61` | No |
| `0cc89bf9da2b` | `685456e` | `BUILD-VERIFICATION.md:61` | No |
| `3966fca81772` | `c2e6ea6` | `BUILD-VERIFICATION.md:97` | No |
| `56f5a34b2e5e` | `b6b2161`, `ea27c53` | `BUILD-VERIFICATION.md:119` | No |
| `c4e8005a5e68` | `edc6736` | `BUILD-VERIFICATION.md:170` | Yes |

These line numbers refer to committed blob contents, not the expanded current
working-copy document. The report intentionally omits the actual local username
and full email local part.

## 5. Inspection methods and limits

Read-only Git plumbing enumerated all local refs, objects and each commit tree:
`git rev-list`, `git for-each-ref`, `git ls-tree -rz`, `git cat-file`,
local `git show` and remote-tracking reflog inspection. `git remote get-url`
read configuration only; it did not contact a server. Optional Git locking was
disabled for these checks. Python used `-B` to avoid creating bytecode files.

Supplementary inspection was done in memory without creating audit dumps:

- Reused the repository scanner's patterns/entropy logic on all local historical
  blobs/commit/tag records. **Zero credential-class candidates** were returned.
  The 104 raw matches comprised 56 owner metadata-email occurrences, 30 SSH URL
  syntax matches, ten synthetic test identities, two font-notice contact matches,
  five development-path occurrences and one scanner-pattern-definition match.
  These are repeated occurrences, not 104 distinct security findings.
  Earlier scans also included the working tree; their totals are not the same
  scope as this Git-object-only count. No data was removed to reduce the count.
- Parsed all **199 historical Python source blobs**, with zero syntax failures.
  Bounded literal/concatenation/repetition and credential-field inspection found
  17 candidate occurrences, all in test contexts. Context review distinguished
  mocked preferences/authorization and intentionally constructed detector
  fixtures from actual account credentials. Historical modules were not executed.
- Decoded metadata/EXIF for **58 historical PNG blobs**; no identifying finding
  was returned in those fields. Decoded name tables in **22 font blobs**, including
  UTF-16: eight additional email occurrences were in copyright/license fields,
  retained as normal upstream attribution.
- Reviewed metadata and source contexts for private keys/certificates, cookie
  records, environment credentials, internal endpoints, logs and personal data.
  No confirmed real credential, private-key body, sensitive production endpoint
  or private business record was identified. Public service URLs, loopback
  addresses and synthetic fixtures are ordinary development content.

Gitleaks, TruffleHog and detect-secrets are unavailable here and were **not run**.
No credential was tested against a provider. This does not certify absence of
obfuscated/custom-format credentials, embedded payloads or image steganography.
There was no network access in this task, no GitHub inspection, and no new
licensing/binary certification. Existing wider audit findings are neither
automatically confirmed dangerous nor waived by this inventory.

Inspection-integrity validation confirmed that all 182 pre-existing intended
source files retained their original SHA-256 values, HEAD/refs stayed unchanged,
and only this report was added. The ten inventory rows, severity totals, Markdown
structure and redaction of the actual owner email/home-path values were checked.

## 6. Public exposure assessment — owner choices

1. **What would become visible?** If GitHub currently has the locally observed
   refs, their committed files, past versions, deleted assets/docs and
   author/committer/tagger metadata would be available to public readers.
   Uncommitted working-copy edits, external desktop folders, ignored build output
   and local configuration/credential stores do not become committed files merely
   because visibility changes. Inspect hosted releases, issues/attachments,
   wiki and Actions content separately; their contents/exposure were not checked.
2. **What genuinely needs attention?** Resolve or knowingly assess G03/G05's
   asset provenance/permission questions. UNKNOWN is not a finding of infringement.
   Ensure the revision being published reflects the owner's already-selected
   GPL terms (G06) through a later authorized normal commit/push. No urgent
   credential rotation is indicated by a confirmed credential in this inspection.
3. **What is optional privacy improvement?** G01/G02 were optional privacy
   choices; the owner has now accepted both disclosures. No privacy rewrite or
   further approval for those fields is required. The old proposal is superseded.
4. **What can stay?** Public project/author aliases, normal dependencies,
   applicable font notices/contact attribution, synthetic tests, technical records
   and ordinary refs. Preserve legitimate notices even when they resemble
   personal identifiers.
5. **Is keeping history reasonable?** Yes, as a practical default given the
   absence of confirmed critical/high findings, provided the owner resolves
   the remaining sprite/historical-art questions. Identity/path exposure is accepted.
   No second repository is necessary on this evidence alone.
6. **Would rewriting help?** It could remove the old email/path from reachable
   objects, or retire specific historical artwork if the owner establishes that
   this is needed. It does not establish ownership, create a license or guarantee
   removal from other clones/GitHub caches. It changes commit/tag IDs, links and
   clone/update expectations. Do not rewrite by default; a narrowly scoped,
   separately approved plan is appropriate only if the owner chooses that benefit.
7. **What exact content would need attention if chosen?** All 26 author/committer
   records and three referenced annotated taggers for email privacy; the five
   documentation blobs above for path privacy; and the PNGs, preview, old HTML
   data URLs and graphic-generating source in G03 for historical artwork treatment.
   The sprite needs origin/terms evidence or a reviewed replacement, with its
   historical exposure considered too. Brand origin is now owner-confirmed AI. No removal,
   replacement, tag deletion or rewrite was performed here.

## 7. Smallest reasonable next step

Resolve the two remaining sprite/historical-art groups (G05/G03), using the
options in RELEASING.md. G01/G02 are accepted and G04 has confirmed AI provenance.
Review the scoped GPL/source commit plan for a later authorized forward update.
Preserve the same repository/history unless the owner separately chooses targeted
asset remediation; no privacy rewrite is needed for accepted information.

This report makes no visibility/publication decision for the owner and supplies
no automatic authorization to commit, push, remove assets or rewrite history.
