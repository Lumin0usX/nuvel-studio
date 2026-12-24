# Third-party notices

The GPL-3.0-only grant in `COPYRIGHT`, with the full text in `LICENSE`, covers
only original project work the owner has authority to license. It does not replace
or restrict licenses granted by third parties for their own materials.

Copyright © 2026 Lumin0usX. This notice is not distribution clearance for a whole
executable. Public Windows and macOS binary releases remain **BLOCKED**.

## Rust libraries

The application statically links the crates pinned in `Cargo.lock`. Each keeps
its own copyright and license, stated in its package. List the exact versions
and licenses compiled into a desktop build with:

```sh
cargo tree --locked --features desktop -e normal --prefix none --format "{p} {l}"
```

Most crates offer MIT, Apache-2.0 or both. These carry other terms:

- `option-ext`: MPL-2.0. Unmodified source: https://crates.io/crates/option-ext
- `webpki-roots` (Mozilla's certificate list): CDLA-Permissive-2.0
- `matchit`, `subtle`: BSD-3-Clause, for `matchit` together with MIT
- `rustls-webpki`, `untrusted`: ISC
- `zlib-rs`: Zlib
- The ICU4X crates (`icu_*`, `zerovec`, `yoke`, `litemap`, `writeable` and
  related): Unicode-3.0

The desktop window uses `tao` and `wry` from the Tauri project
(https://github.com/tauri-apps). On Windows it displays through the installed
Microsoft Edge WebView2 Runtime, on macOS through WebKit and on Linux through
WebKitGTK. Those runtimes are not part of this repository or its packages.

Packages do not yet include the full license text of every linked crate. Add
those texts before distributing a binary to others.

## Media engines

The application starts yt-dlp, gallery-dl and FFmpeg as separate programs and
contains none of their code. A normal local build uses the copies installed on
the computer. `install.bat` can install them through winget from their own
publishers. An engine bundle is included only when the person building sets
`NUVEL_ENGINE_DIR`.

- yt-dlp (Unlicense; standalone builds include components under other
  licenses): https://github.com/yt-dlp/yt-dlp
- gallery-dl (GPL-2.0-only): https://github.com/mikf/gallery-dl
- FFmpeg (LGPL or GPL, depending on the build): https://ffmpeg.org/legal.html

Distributing a package that contains these programs brings their own source and
notice obligations. The earlier review also found an unresolved license question
in frozen gallery-dl builds that combine GPL-2.0-only code with Apache-2.0
libraries. Neither starting them as separate programs nor this project's
GPL-3.0-only license settles those points. The dated review of the former
Python packages is kept in `legal/AUDIT.md`, `legal/DEPENDENCIES.md` and
`legal/FFMPEG-LGPL.md`; it does not describe the current Rust packages.

## Bundled fonts

UI font families are original, unmodified files from the Google Fonts repository:
Inter, Roboto, Open Sans, Montserrat, Lato, Noto Sans Thai, Sarabun, Kanit, Prompt,
IBM Plex Sans Thai, Noto Sans JP, Noto Serif JP, M PLUS 1p, Noto Sans SC,
Noto Serif SC, and ZCOOL XiaoWei.

Each font retains its SIL Open Font License and copyright notices under
`ui/fonts/*-OFL.txt`. Source links, file sizes, actual weight ranges and SHA-256
hashes are in `ui/fonts/catalog.json`. Font files are not covered by the app's
new GPL grant. Their internal font names, outlines and glyph sets are
unchanged; CSS aliases scope their use to this application.

Upstream: https://github.com/google/fonts

## Platform marks

YouTube, TikTok, Facebook, Instagram, X/Twitter, Reddit, Vimeo, Dailymotion,
Twitch, Bilibili, Pinterest, Bluesky, SoundCloud, Bandcamp, Mixcloud, Audiomack,
Flickr, Imgur, Tumblr, Pixiv, DeviantArt, Unsplash, VK, RuTube, Rumble,
Streamable, Internet Archive, Niconico, Douyin, Snapchat, LinkedIn, Telegram,
Weibo, Xiaohongshu / RED, Kick, Odysee, PeerTube, TED, 9GAG, Medal.tv,
Apple Podcasts, Audius, ArtStation, Behance, Pexels, 500px, Wallhaven,
ImgBB, Lensdump, and Wikimedia Commons names and marks identify their respective
platforms. They belong to their respective owners. Their inclusion does not
imply endorsement, sponsorship, or affiliation.

The current application uses plain platform names, without platform artwork.
The owner confirms the former platform artwork was sourced by Codex; that alone
is not an upstream license or third-party clearance. Local Strategy B history
remediation replaced the inventoried artwork with Feather-derived neutral assets
and replaced the historical SVG symbol definitions. This does not establish
removal from GitHub, caches, other clones or previously distributed packages.

The owner confirms the supplied 03-Fluid kit is **AI-generated artwork created
using OpenAI ChatGPT Image Generation at the direction of the project owner.**
Brand artwork is excluded from the new software grant; existing artwork terms
remain unchanged. No automatic copyright protection, exclusivity or trademark
registration is asserted. See [BRAND-NOTICE.md](BRAND-NOTICE.md) and [COPYRIGHT](COPYRIGHT).

## Feather icons and remediation placeholders

The current inline SVG symbol sprite in `ui/index.html` uses adapted Feather
4.29.2 icons, Copyright (c) 2013-2023 Cole Bemis, under MIT. The selected original
SVGs, neutral PNG and generator paint adaptations, source archive URL, archive
hash and per-icon hashes are recorded in
[third_party/feather/PROVENANCE.md](third_party/feather/PROVENANCE.md).
Retain the complete [MIT license and copyright notice](third_party/feather/LICENSE)
with copies or substantial portions. This license does not relicense NÜVEL
branding or the original application template. No file-wide GPL header is applied
to the mixed HTML file. Font OFL texts and all other third-party license texts
remain unchanged.
