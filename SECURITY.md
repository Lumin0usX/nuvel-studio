# Security policy

No current binary is certified by this audit for public distribution. The
unreleased 2.0 source and old local packages must be assessed separately. See
[release blockers](legal/AUDIT.md); there is no implied support or response SLA
for historical portfolio builds.

Do not put credentials or sensitive account/media data in public issues. Use
GitHub private vulnerability reporting **if enabled**; otherwise ask the
maintainer through their GitHub profile for a private reporting channel before
sending sensitive material. Do not assume a security advisory channel has been
configured. No report has been sent automatically by these tools.

Include affected version/platform, minimal reproduction with synthetic data,
impact and redacted logs. Never include real cookies, tokens, private keys,
signed media URLs or browser databases. The diagnostic redactor is defense in
depth and cannot guarantee removal of every upstream format.

If a real secret is exposed, revoke/rotate it first. Removing a working-tree
file alone does not remove Git history, caches, forks or release assets. Plan
history rewriting with the owner; do not force-push or rewrite contributor
history automatically. Preserve required attribution emails in third-party
licenses rather than treating every email as a credential.

The browser fallback uses a random session capability, strict Host/token
checks, a small API allowlist and loopback only. Do not share its URL fragment
or run it on `0.0.0.0`. Local processes with the user's privileges are not a
separate security boundary. Engine cookies are opt-in; use a dedicated browser
profile or a source-specific cookie file with the least account access needed.
Source-specific filtering is verified for direct-image requests. The broader
yt-dlp/gallery-dl account/extractor behavior still requires review; authentication
does not establish permission to download.

Keep the OS, Python trust store and audited dependencies current. Never turn off
TLS verification, native startup checks, hash checks, archive validation or the
LGPL build gate to make a package succeed. Dependency tools do not replace
native library/SDK review. This repository's workflows do not upload or publish
binaries automatically.
