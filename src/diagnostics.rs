// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

/// Classify bounded engine output without returning upstream text, URLs,
/// cookie records, credentials, or filesystem paths to the interface.
pub fn hint(output: &[u8]) -> &'static str {
    let text = String::from_utf8_lossy(output).to_ascii_lowercase();
    if text.contains("netscape") {
        "Invalid Netscape cookies file. Cookie contents omitted."
    } else if text.contains("cookies database") || text.contains("operation not permitted") {
        "Could not read browser cookies. Check browser permissions; Safari requires Full Disk Access."
    } else if text.contains("decrypt") || text.contains("dpapi") || text.contains("cookie file") {
        "Could not read cookies. Try Firefox or a valid cookies.txt file."
    } else if text.contains("requested format is not available") {
        "The selected quality is unavailable. Choose a higher ceiling or original quality."
    } else if text.contains("drm") {
        "This media uses DRM and cannot be downloaded by NÜVEL Studio."
    } else if [
        "login",
        "sign in",
        "logged-in",
        "authentication",
        "private",
        "403",
    ]
    .iter()
    .any(|word| text.contains(word))
    {
        "This media may require login. Select cookies from an account that can open the link."
    } else if text.contains("unsupported url") {
        "This link is unsupported. Try a direct post link or update the media engine."
    } else {
        "The media engine could not complete this download. Check the link, engine version and cookie settings."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn login_and_quality_failures_are_actionable_without_echoing_credentials() {
        let text = hint(b"Login required https://example.invalid/?token=synthetic-secret Authorization: Bearer synthetic-secret");
        assert!(text.contains("login"));
        assert!(!text.contains("synthetic-secret"));
        assert!(!text.contains("example.invalid"));
        assert!(hint(b"Requested format is not available").contains("quality"));
        assert!(hint(b"invalid Netscape cookie record synthetic-secret").contains("omitted"));
    }
}
