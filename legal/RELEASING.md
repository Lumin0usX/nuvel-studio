# Release preparation and explicit publication

**Public source: BLOCKED. Public Windows/macOS binaries: BLOCKED.**
GPL-3.0-only is adopted for covered original code; [COPYRIGHT](../COPYRIGHT)
and the [brand notice](../BRAND-NOTICE.md) define scope and remaining provenance
questions. The [audit](AUDIT.md) is the
current decision record. A build, commit, push, artifact upload, GitHub release
and repository visibility change are separate actions. None is implied by the
others. There is no automatic publication workflow.

## Public source

- Owner license decision is implemented: GPL-3.0-only, with the complete GPLv3
  text in LICENSE. Confirm remaining source/icon/artwork provenance and public
  redistribution permissions before changing visibility; brand rights remain
  separate. Do not present every repository file or binary as GPL-cleared.
- Review current files **and full history** for credentials, private identifiers,
  copied code/artwork and required attributions. Coordinate any history rewrite;
  do not perform it or change visibility automatically.
- Run source tests and online vulnerability checks on Windows x64 and macOS
  ARM64. Review native/engine findings and any failures or platform skips.
- Check remote-only refs, LFS and GitHub release/Actions artifacts separately;
  the local scan does not retrieve them.

### Source publication remediation plan — approval required

**Owner decisions updated 2026-11-01.** The owner accepts disclosure of the
existing Git author/committer email, historical Windows development path and
Lumin0usX identity. The earlier proposed email/path rewrite is superseded: keep
these historical records, with no further approval needed for those findings.
No history rewrite is required solely for them. Current documentation's neutral
path wording can remain. Required third-party attribution must remain intact.

The owner also confirms the 03-Fluid kit is **AI-generated artwork created
using OpenAI ChatGPT Image Generation at the direction of the project owner.**
Its origin is no longer unknown. Existing artwork terms are unchanged; neither
GPL coverage nor guaranteed copyright/exclusive rights is inferred. See
[BRAND-NOTICE.md](../BRAND-NOTICE.md).

This is a source-only plan in the **same repository**, preserving its existing
26-commit history by default. It authorizes no rewrite, commit, push, publication
or visibility change. Remaining work:

1. **Resolve the inline sprite evidence.** The 19 symbols in `ui/index.html`
   have no established creator/upstream grant in local history. Check any
   available creation records. If this remains unknown, review the concrete
   Feather v4.29.2 MIT replacement/mapping in
   [LICENSE-RESOLUTION.md](LICENSE-RESOLUTION.md#targeted-asset-remediation-and-commit-preparation--2026-11-01).
   Preserve IDs, layout and accessibility; carry the upstream license if adopted.
   No sprite replacement or invented attribution has been performed here.
2. **Choose a defensible historical-artwork route.** The owner confirms Codex
   sourced these assets, which does not establish their upstream licenses.
   The exact 50-PNG inventory is in
   [the owner review](GIT-HISTORY-OWNER-REVIEW.md#3-exact-historical-asset-inventory).
   Preview, old HTML PNG data URLs and graphic-generating source also matter.
   None is required by today's text-only platform list. Options:
   - **A — Keep existing history** if sufficient rights or an applicable use
     basis can be established for the material and notices are retained.
   - **B — Separately approve targeted history remediation** if that basis
     cannot be established and the owner chooses removal. Define exact content,
     preserve a private recoverable backup, work in an isolated clone, review
     effects on old checkouts/tags/links and existing clones, and validate an
     old-to-new ref map before any separately authorized push. Removing only
     PNG paths would leave old HTML and drawing representations. No rewrite,
     branch/tag deletion or force-push is authorized or performed now.
   - **C — Keep the repository private** until this issue is resolved.
   These are choices, not a finding that every platform logo is unlawful.
   Copyright, trademark, attribution and licensing questions are distinct.
3. **Review and record the intended source tree later.** GPL adoption and
   notices are pending working-tree edits; HEAD still has the former license.
   Review the scoped commit plan in LICENSE-RESOLUTION.md. Separate licensing
   hunks from pre-existing functional/security/build changes; do not stage the
   whole tree indiscriminately. A commit, push and visibility change each need
   their own authorization. Do not include ignored local apps, logs or audit dumps.
4. **Check hosted exposure before changing visibility.** Local evidence covers
   one branch, cached origin refs and four tags, not current GitHub contents.
   Separately inspect remote-only refs, hosted releases/assets, Actions logs,
   issues/PR attachments, wiki and any LFS stores. Making source public must not
   inadvertently expose uncleared old binaries or sensitive logs. This is an
   exposure check, not a new binary compliance/build requirement; no hosted
   artifact was retrieved in this task.
5. **Validate only the chosen changes.** Recheck license/scope, asset integrity,
   symbol references, notices, documentation links and diff scope. Test runtime
   behavior if a later sprite or code change needs it. A history rewrite, if
   separately approved for assets, requires its own all-ref/object validation;
   accepted email/path fields are not a failure condition. No known credential
   was confirmed in earlier local scans; no rotation is currently prescribed.

**Acceptance:** resolve current sprite rights and the historical-artwork route;
review/record the selected source changes; check hosted source-only exposure;
and obtain separate publication authorization. Accepted privacy findings and
unbuilt Windows/macOS packages do not block original-source publication.
No second repository or automatic history rewrite is recommended.

## Binary candidates

Use the native platform README, `legal/FFMPEG-LGPL.md` and the dependency inventory.
Each target needs its own reviewed LGPL FFmpeg bundle with exact source,
dependency sources, build instructions/logs, licenses, hashes and provenance.
Neither a source URL nor a passing manifest check certifies compliance.
Supply it with `NUVEL_FFMPEG_BUNDLE`; keep it outside tracked source.

Before a future binary release, include the new `COPYRIGHT` scope/version notice
and `BRAND-NOTICE.md` in recipient materials, alongside the complete LICENSE and
applicable third-party notices. The source-licensing task changed only comments
in builders, not their notice-copy configuration; that packaging work and its
native/uninstall/signature validation remain outstanding. Do not treat an old
installed package as relicensed or cleared by changing source documents.

**The gallery distribution hold must be resolved first.** Current builders,
`release_tools.collect` and `release_tools.publish` deliberately stop on the
unverified CLI license combination; upgrading metadata or setting an environment
flag cannot waive it. No compatible release/permission has been implemented.
See LICENSE-RESOLUTION.md. The commands below are not currently a successful
end-to-end build recipe.

```bash
python ffmpeg_distribution.py /path/to/bundle --target macos-arm64 --verify-media
python dependency_audit.py --output dist/audit/dependencies --ffmpeg /path/to/bundle/ffmpeg
python -m unittest discover -s tests
python build_macos.py
```

On Windows use target `windows-x64`, `ffmpeg.exe`, PowerShell
`$env:NUVEL_FFMPEG_BUNDLE = 'C:\path\to\bundle'` and `python build_windows.py`.
The source entry points prepare environments; they do not supply the missing
reviewed LGPL bundle. Do not copy a Windows environment/build to a Mac or vice versa.

Both builders require real codec checks and native startup/UI/bridge/font/engine
receipts before replacing the installed app. Preserve old apps on failure. Verify
the final package, not just input binaries: signatures, Unicode paths, source/
notice closure, PYZ/native inventories, clean installation, highest source modes,
authorized downloads, conversions, cancellation, shutdown, output permissions,
cleanup, updater rollback and uninstall preservation. Check JS runtime availability
for affected yt-dlp extractors. No release is permitted while these remain blocked.

Resolve **all** bundled GPL/MPL/LGPL and native-library obligations, including
mutagen and the complete gallery CLI/Python/runtime dependency closure. A GPL
license choice for the project does not supply corresponding source by itself.
Review platform terms, challenge handling, rights-metadata loss and codec patents
with appropriate expertise. Signing/notarization and Windows trust behavior are
separate from license compliance.

## Native materials gate

Both builders now require `NUVEL_NATIVE_MATERIALS`, an external directory
containing `manifest.json` plus every referenced source/notice/review file.
This is evidence delivery and coverage enforcement, **not automated legal
approval**. Do not put a fabricated approval or placeholder source into it.

The JSON schema is `1`, with target `macos-arm64` or `windows-x64`:

- `files`: relative POSIX path → SHA-256 for **every** material file other than
  the manifest. Missing, changed, empty, escaping, symlinked or unlisted files
  block staging. Use safe ordinary files, never credentials.
- `components`: each entry needs exact `name`, `version`, `license`,
  `provenance`, `redistribution_basis`, and paths `notice`, `build_instructions`,
  `review` to hashed files. The review must cite the actual terms/source/version
  evidence and explain any exception or proprietary SDK redistribution basis.
- `source_obligation`: `required` or `not-required`, with the reason in the
  review. Required sources use a hashed `source` file (normally an exact source
  archive with patches/dependency sources). GPL/LGPL/MPL/CDDL declarations may
  not use `not-required`. Wrapper metadata never substitutes for embedded
  library terms. Notice-only/proprietary SDK grants do not inherently require
  unavailable source; their actual terms still require qualified review.
- `artifacts`: candidate-relative POSIX path → exact **pre-sign** SHA-256 for
  files assigned to that component. The combined map must equal the complete
  native/frozen-container inventory, with no duplicate or unassigned paths.
  Frozen containers need their own expanded Python/vendor component inventory
  and sources/notices in the review materials; a container hash alone is not
  evidence of the terms of its contents.

Use `python native_materials.py /path/to/isolated/candidate --output
dist/native-review.json` to inspect bytes without executing them. It reads PE
and Mach-O headers, hashes native files (including suffixless engines) and
frozen containers, and rejects escaping bundle symlinks. It does not expand
every vendor/CLI archive or infer package versions/licenses from sonames.
The existing Mac PYZ/linkage auditor is complementary, not an alternative.

After reviewing a reproducible candidate, use the exact material bundle when
rebuilding. Unexpected candidate bytes must fail; investigate provenance/build
variation and repeat review rather than silently accepting updated hashes.
Materials are included under `third-party/native` before sealing. Mac checks
pre-sign coverage, then writes `native-final.json` **outside** the bundle after
both signing passes. Embedding final executable hashes in its sealed resources
would create a circular signature dependency. Final hashes need independent
review before any public upload. Windows writes `native-final.json` at the
candidate gate (no signing step currently exists there). Native startup/media
checks remain separate mandatory gates.

No real complete native material bundle has passed this gate on either target.
Provisioning and exact source/native provenance remain BLOCKED; a schema-valid
file or passing fixture test is never a legal clearance.

## CI and publication

`tests.yml` runs source tests and `pip-audit --strict` on native Windows/macOS
runners; `security-audit.yml` scans local checkout history. A network/database
failure is a failed check, not a clean audit. The manual `release.yml` validates
native candidates only. It has read-only contents permission, no tag trigger,
binary upload or publish job. Provisioning reviewed LGPL inputs remains BLOCKED.
These edited workflows have not been executed remotely in this audit.

After every blocker is resolved, the owner must separately authorize any commit,
push, visibility change, binary upload and release. The existing manual
`release_tools.py publish` command is a publisher: do not run it as a validation
step. Generate/check versioned hashes and the updater manifest from the actual
accepted archives, review the exact assets/source/notices, and only then carry
out an explicitly authorized publication. No existing release asset is withdrawn
or overwritten by this audit.
