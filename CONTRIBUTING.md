# Contributing

Original project-owned code is licensed under **GPL-3.0-only**; see
[LICENSE](LICENSE) and [COPYRIGHT](COPYRIGHT). By intentionally submitting an
original code/documentation contribution for inclusion, you submit it under
the applicable GPL-3.0-only project terms. Contribute only work you have the
authority to license. You retain copyright in your contribution; no Contributor
License Agreement or copyright assignment is introduced.

Keep existing legitimate copyright/license notices. Add your own attribution
where appropriate; do not attribute somebody else's work to Lumin0usX. Identify
any third-party portions, their provenance and original terms explicitly;
submission does not automatically relicense them. Incompatible or uncertain
material needs review before acceptance. Brand artwork is outside the new
software grant: propose any asset changes with their actual permissions and
see [BRAND-NOTICE.md](BRAND-NOTICE.md).

Source publication remains a separate owner decision; public Windows and
macOS binary releases remain **BLOCKED**. Contribution acceptance or the GPL
decision does not clear those gates. See [third-party notices](THIRD_PARTY_NOTICES.md)
and [license decision](legal/LICENSE-RECOMMENDATION.md).

Keep changes focused. The application uses Rust with a local HTML, CSS
and JavaScript interface. Preserve the desktop experience and test Windows x64,
macOS ARM64 and Linux behavior separately. Document dependency licenses and
redistribution requirements. Test with media you are authorized to download.

Use the current stable Rust toolchain, Node 22 and the native prerequisites
in the platform READMEs.

See [ARCHITECTURE.md](ARCHITECTURE.md) for module ownership and stable entry
points. Keep download orchestration separate from transport, subprocesses and
conversion, and installation layout separate from archives and maintenance.

Interface translations are JSON data in `ui/locales/{en,th,ja,zh-CN}.json`.
Keep message keys stable and preserve placeholders such as `{count}` in every
locale. Rust validates all keys and placeholders at startup, asset checks and
package verification. The UI requests one catalog through `translations` and
only formats/displays messages; do not embed catalogs back into JavaScript.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- --check-assets
for suite in tests/*.cjs; do node "$suite" || exit; done
cargo run --locked --release -- --audit-repository . --strict --output dist/audit/history.json
cargo audit
```

Report passed, failed, skipped and unexecuted checks separately. Local integration
tests use the loopback interface. Native Windows and macOS results require runs on
their target systems. Dependency advisories and a failed advisory database fetch
need separate reporting. The Git audit reports redacted local findings only.

Before submitting, inspect `git diff --check` and the staged diff. Never include
cookies, tokens, browser profiles, media, generated apps or raw diagnostic dumps.
Use only media you are authorized to test. Public source publication and binary
publication are separate decisions. Current binary releases are not approved.
