// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use regex::Regex;
use std::sync::LazyLock;

const MAX_DETAIL: usize = 300;

/// Explain a failed engine: a fixed, translatable hint and, when the engine
/// named a cause, its redacted error line.
pub fn explain(output: &[u8]) -> String {
    let text = String::from_utf8_lossy(output);
    let cause = error_line(&text);
    let hint = hint(cause.unwrap_or(&text));
    match cause.map(redact).filter(|detail| !detail.is_empty()) {
        Some(detail) => format!("{hint}\n\nรายละเอียด: {detail}"),
        None => hint.into(),
    }
}

/// Only lines the engines mark as errors are considered. Warnings and debug
/// output can carry headers, account data or unrelated advice.
fn error_line(text: &str) -> Option<&str> {
    static ERROR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?m)^(?:\x1b\[[0-9;]*m)*(?:ERROR:|\[[^\]\r\n]*\]\[error\])[^\r\n]*").unwrap()
    });
    ERROR.find_iter(text).last().map(|line| line.as_str())
}

/// Defense in depth, not a guarantee for every upstream error format.
fn redact(line: &str) -> String {
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            (r"\x1b\[[0-9;]*m", ""),
            (r"; please report this issue on .*", ""),
            (r"(?i)^.*netscape.*$", ""),
            // Keep the host: paths and queries can hold signed media tokens.
            (r#"(?i)\b(https?://)(?:[^\s/@<>"']*@)?([^\s/?#<>"']+)[^\s<>"']*"#, "$1$2"),
            (r"(?i)\b(?:proxy-)?authorization\s*[:=].*", "[redacted]"),
            (r"(?i)\b(?:set-)?cookie\s*[:=].*", "[redacted]"),
            (
                r"(?i)\b(?:password|session(?:id)?|(?:access|refresh|auth|csrf)?[_-]?token|api[_-]?key|(?:client[_-]?)?secret)\s*[=:]\s*[^\s,;]+",
                "[redacted]",
            ),
            (r"\b(?:gh[pousr]_|github_pat_)[A-Za-z0-9_]{20,}", "[redacted]"),
            (r"\beyJ[\w-]+\.[\w-]+\.[\w-]+", "[redacted]"),
            (r"\S+(?:\t|\\t)(?:TRUE|FALSE)(?:\t|\\t).*", "[redacted]"),
        ]
        .map(|(rule, replacement)| (Regex::new(rule).unwrap(), replacement))
        .into()
    });
    let mut text = line.to_owned();
    for (rule, replacement) in RULES.iter() {
        text = rule.replace_all(&text, *replacement).into_owned();
    }
    if let Some(home) = dirs::home_dir() {
        text = text.replace(&*home.to_string_lossy(), "~");
    }
    let text = text.trim();
    match text.char_indices().nth(MAX_DETAIL) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text.into(),
    }
}

fn hint(text: &str) -> &'static str {
    let text = text.to_ascii_lowercase();
    let mentions = |words: &[&str]| words.iter().any(|word| text.contains(word));
    if mentions(&["netscape"]) {
        "Invalid Netscape cookies file. Cookie contents omitted."
    } else if mentions(&["cookies database", "operation not permitted"]) {
        "Could not read cookies from the selected browser. Make sure it is installed and signed in (Safari needs Full Disk Access for this app in System Settings)"
    } else if mentions(&["decrypt", "dpapi", "load cookies", "cookie file"]) {
        "Could not read cookies. Close the browser or use cookies.txt / Firefox."
    } else if mentions(&["requested format is not available"]) {
        "No source format matches this resolution limit. Raise the limit or choose best available."
    } else if mentions(&["drm"]) {
        "This media uses DRM and cannot be downloaded by this app"
    } else if mentions(&[
        "login",
        "sign in",
        "logged-in",
        "logged in",
        "authentication",
        "private",
        "403",
        "empty media response",
        "not granting access",
    ]) {
        "This media may require sign-in. Choose cookies from an account with access."
    } else if mentions(&["unsupported url"]) {
        "This link is unsupported. Try a direct post link or update the media engine."
    } else {
        "The media engine could not complete this download. Check the link, engine version and cookie settings."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causes_are_shown_without_credentials_or_addresses() {
        let text = explain(
            concat!(
                "WARNING: private-warning\n",
                "\x1b[0;31mERROR:\x1b[0m [site] id: Login required at https://user:pw@media.example.invalid/a/b?sig=synthetic-1 ",
                "password=synthetic-2 csrf_token: synthetic-3; please report this issue on https://example.invalid/issues\n",
                "private-trailer\n"
            )
            .as_bytes(),
        );
        let (hint, detail) = text.split_once("\n\nรายละเอียด: ").unwrap();
        assert!(hint.contains("sign-in"), "{text}");
        assert_eq!(
            detail,
            "ERROR: [site] id: Login required at https://media.example.invalid [redacted] [redacted]"
        );
        let header = explain(b"[instagram][error] HttpError: Cookie: sessionid=synthetic");
        assert!(header.ends_with("[instagram][error] HttpError: [redacted]"));
    }

    #[test]
    fn output_without_a_marked_error_is_only_classified() {
        for (output, expected) in [
            ("unmarked-secret", "could not complete"),
            ("Requested format is not available", "resolution limit"),
            ("ERROR: invalid Netscape record synthetic-secret", "omitted"),
        ] {
            let text = explain(output.as_bytes());
            assert!(text.contains(expected), "{text}");
            assert!(!text.contains("secret") && !text.contains('\n'), "{text}");
        }
    }

    #[test]
    fn long_causes_are_shortened_on_a_character_boundary() {
        let text = explain(format!("ERROR: {}", "ไทย".repeat(400)).as_bytes());
        let detail = text.split_once("รายละเอียด: ").unwrap().1;
        assert_eq!(detail.chars().count(), MAX_DETAIL + 1);
    }
}
