// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

//! In-memory Netscape cookies for direct transfers. Never persist a user jar.
use std::io::{self, Read};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_COOKIE_BYTES: u64 = 4 * 1024 * 1024;

pub struct ScopedCookies(Vec<Cookie>);

struct Cookie {
    domain: String,
    subdomains: bool,
    path: String,
    secure: bool,
    name: String,
    value: String,
}

impl Cookie {
    /// Read one record and its expiry. Zero, negative and empty mean a session.
    fn parse(line: &str) -> Option<(Self, i64)> {
        let fields: Vec<_> = line.split('\t').collect();
        let [domain, subdomains, path, secure, expires, name, value] = fields[..] else {
            return None;
        };
        let flag = |text| match text {
            "TRUE" => Some(true),
            "FALSE" => Some(false),
            _ => None,
        };
        // Chromium exports can contain fractional seconds.
        let expires = match expires.split('.').next() {
            None | Some("") => 0,
            Some(seconds) => seconds.parse().ok()?,
        };
        let domain = domain
            .trim_start_matches('.')
            .trim_end_matches('.')
            .to_ascii_lowercase();
        let token = |byte: u8| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte);
        let valid = !domain.is_empty()
            && path.starts_with('/')
            && !name.is_empty()
            && name.bytes().all(token)
            // A separator would add another cookie to the request header.
            && value.bytes().all(|byte| (0x20..0x7f).contains(&byte) && byte != b';');
        let cookie = Self {
            domain,
            subdomains: flag(subdomains)?,
            path: path.into(),
            secure: flag(secure)?,
            name: name.into(),
            value: value.into(),
        };
        valid.then_some((cookie, expires))
    }
}

fn domain_matches(host: &str, domain: &str, subdomains: bool) -> bool {
    host == domain
        || (subdomains
            && host
                .strip_suffix(domain)
                .is_some_and(|prefix| prefix.ends_with('.')))
}

impl ScopedCookies {
    pub fn load(path: &Path, source_host: &str) -> io::Result<Self> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(MAX_COOKIE_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_COOKIE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Could not read cookies.txt within the 4 MB limit.",
            ));
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid Netscape cookies file. Cookie contents omitted.",
            )
        })?;
        Self::parse(text, source_host)
    }

    fn parse(text: &str, source_host: &str) -> io::Result<Self> {
        let source_host = source_host.trim_end_matches('.').to_ascii_lowercase();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        let mut cookies = Vec::new();
        let (mut readable, mut malformed) = (false, false);
        for line in text.lines() {
            let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            // Browser extensions export some records other tools cannot read.
            // One of them must not reject the cookies this source needs.
            let Some((cookie, expires)) = Cookie::parse(line) else {
                malformed = true;
                continue;
            };
            readable = true;
            if domain_matches(&source_host, &cookie.domain, cookie.subdomains)
                && (expires <= 0 || expires > now)
            {
                cookies.push(cookie);
            }
        }
        if malformed && !readable {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid Netscape cookies file. Cookie contents omitted.",
            ));
        }
        Ok(Self(cookies))
    }

    pub fn header(&self, host: &str, path: &str, https: bool) -> Option<String> {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        let mut cookies: Vec<_> = self
            .0
            .iter()
            .filter(|cookie| {
                domain_matches(&host, &cookie.domain, cookie.subdomains)
                    && (!cookie.secure || https)
                    && path.starts_with(&cookie.path)
                    && (path.len() == cookie.path.len()
                        || cookie.path.ends_with('/')
                        || path.as_bytes().get(cookie.path.len()) == Some(&b'/'))
            })
            .collect();
        cookies.sort_by_key(|cookie| std::cmp::Reverse(cookie.path.len()));
        if cookies.is_empty() {
            None
        } else {
            Some(
                cookies
                    .iter()
                    .map(|cookie| format!("{}={}", cookie.name, cookie.value))
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_scope_path_secure_and_expiry_are_enforced_on_every_hop() {
        let jar = ScopedCookies::parse(
            concat!(
                "media.example.invalid\tFALSE\t/private\tTRUE\t0\tsession\tsynthetic\n",
                ".example.invalid\tTRUE\t/\tTRUE\t0\tshared\tsynthetic\n",
                "unrelated.invalid\tFALSE\t/\tTRUE\t0\tother\tsynthetic\n",
                "\tTRUE\t/\tTRUE\t0\tambiguous\tsynthetic\n",
                "media.example.invalid\tFALSE\t/\tTRUE\t1\texpired\tsynthetic\n"
            ),
            "media.example.invalid",
        )
        .unwrap();
        assert_eq!(
            jar.header("media.example.invalid", "/private/file", true)
                .as_deref(),
            Some("session=synthetic; shared=synthetic")
        );
        assert_eq!(
            jar.header("media.example.invalid", "/private-other", true)
                .as_deref(),
            Some("shared=synthetic")
        );
        assert_eq!(
            jar.header("child.media.example.invalid", "/private/file", true)
                .as_deref(),
            Some("shared=synthetic")
        );
        assert!(jar.header("unrelated.invalid", "/", true).is_none());
        assert!(jar
            .header("media.example.invalid", "/private/file", false)
            .is_none());
        assert!(jar.header("notexample.invalid", "/", true).is_none());
    }

    #[test]
    fn one_unreadable_record_does_not_reject_the_other_cookies() {
        let jar = ScopedCookies::parse(
            concat!(
                "broken extension line\n",
                "example.invalid\tFALSE\t/\tTRUE\t0\tinjected\tx; other=bad\n",
                "example.invalid\tFALSE\t/\tTRUE\t99999999999.25\tquoted\t\"a,b\"\n",
                "example.invalid\tFALSE\t/\tTRUE\t\tsession\tsynthetic\n",
            ),
            "example.invalid",
        )
        .unwrap();
        assert_eq!(
            jar.header("example.invalid", "/", true).as_deref(),
            Some("quoted=\"a,b\"; session=synthetic")
        );
    }

    #[test]
    fn malformed_records_do_not_echo_secrets_or_inject_headers() {
        let error = ScopedCookies::parse("bad secret record", "example.invalid")
            .err()
            .unwrap();
        assert!(!error.to_string().contains("secret record"));
        assert!(ScopedCookies::parse(
            "example.invalid\tFALSE\t/\tTRUE\t0\tsession\tx; other=bad",
            "example.invalid"
        )
        .is_err());
    }
}
