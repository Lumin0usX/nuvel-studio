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
                "The cookies file exceeds the size limit.",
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
            .as_secs();
        let mut cookies = Vec::new();
        for line in text.lines() {
            let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<_> = line.split('\t').collect();
            let invalid = || {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid Netscape cookies file. Cookie contents omitted.",
                )
            };
            if fields.len() != 7 {
                return Err(invalid());
            }
            let domain = fields[0]
                .trim_start_matches('.')
                .trim_end_matches('.')
                .to_ascii_lowercase();
            let subdomains = match fields[1] {
                "TRUE" => true,
                "FALSE" => false,
                _ => return Err(invalid()),
            };
            let secure = match fields[3] {
                "TRUE" => true,
                "FALSE" => false,
                _ => return Err(invalid()),
            };
            let expires: u64 = fields[4].parse().map_err(|_| invalid())?;
            if domain.is_empty()
                || !domain_matches(&source_host, &domain, subdomains)
                || (expires != 0 && expires <= now)
            {
                continue;
            }
            if !fields[2].starts_with('/')
                || fields[5].is_empty()
                || fields[5].bytes().any(|byte| {
                    !byte.is_ascii_alphanumeric() && !b"!#$%&'*+-.^_`|~".contains(&byte)
                })
                || fields[6].bytes().any(|byte| {
                    !(0x21..0x7f).contains(&byte) || matches!(byte, b';' | b',' | b'"' | b'\\')
                })
            {
                return Err(invalid());
            }
            cookies.push(Cookie {
                domain,
                subdomains,
                secure,
                path: fields[2].into(),
                name: fields[5].into(),
                value: fields[6].into(),
            });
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
