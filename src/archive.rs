// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{anyhow, bail, Result};
use regex::Regex;
use reqwest::{Client, StatusCode, Url};
use serde_json::Value;
use std::collections::HashSet;
use std::sync::LazyLock;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

const CDX: &str = "https://web.archive.org/cdx/search/cdx";
const UNAVAILABLE: &str = "Web Archive ไม่ตอบสนองชั่วคราว ลองใหม่ภายหลัง";
const MAX_METADATA: usize = 4 * 1024 * 1024;

static STATUS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^/(?:i(?:/web)?|([A-Za-z0-9_]{1,15}))/status(?:es)?/(\d{5,25})(?:/|$)").unwrap()
});
static VIDEO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"https://video\.twimg\.com/[^"'\s\\<>]+?\.mp4(?:\?[^"'\s\\<>]*)?"#).unwrap()
});
static DIMENSIONS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/\d{2,5}x(\d{2,5})/").unwrap());

pub struct Recovered {
    pub url: Url,
    pub stem: String,
    pub title: String,
}

/// A deleted post has no page left to name the file, so use its archived text.
fn post_title(post: &Value, name: &str, id: &str) -> String {
    static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*https://t\.co/\S+").unwrap());
    let text = post["text"].as_str().unwrap_or_default();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text: String = LINK.replace_all(&text, "").chars().take(80).collect();
    match text.trim() {
        "" => format!("@{name} {id}"),
        text => text.into(),
    }
}

pub fn status_link(url: &Url) -> Option<(&str, &str)> {
    let host = url.host_str()?.trim_start_matches("www.");
    if ![
        "x.com",
        "twitter.com",
        "mobile.twitter.com",
        "mobile.x.com",
        "fxtwitter.com",
        "vxtwitter.com",
        "fixupx.com",
    ]
    .contains(&host)
    {
        return None;
    }
    let parts = STATUS.captures(url.path())?;
    Some((
        parts.get(1).map_or("", |value| value.as_str()),
        parts.get(2)?.as_str(),
    ))
}

fn allowed(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(url.host_str(), Some("web.archive.org" | "video.twimg.com"))
}

async fn read(
    client: &Client,
    url: Url,
    limit: usize,
    probe: bool,
    cancel: &CancellationToken,
) -> Result<(StatusCode, Vec<u8>)> {
    if !allowed(&url) {
        bail!("Invalid archive URL.");
    }
    // The archive often answers 5xx under load; the media CDN is only probed.
    let attempts = if url.host_str() == Some("web.archive.org") {
        3
    } else {
        1
    };
    retry(client, url, limit, probe, attempts, cancel).await
}

async fn retry(
    client: &Client,
    url: Url,
    limit: usize,
    probe: bool,
    attempts: u32,
    cancel: &CancellationToken,
) -> Result<(StatusCode, Vec<u8>)> {
    let mut attempt = 1;
    loop {
        let result = fetch(client, url.clone(), limit, probe, cancel).await;
        let retryable = match &result {
            Ok((status, _)) => status.is_server_error(),
            Err(error) => error.is::<reqwest::Error>(),
        };
        if !retryable || attempt >= attempts {
            return match result {
                Err(error) if error.is::<reqwest::Error>() => bail!(UNAVAILABLE),
                result => result,
            };
        }
        tokio::select! {
            biased;
            _ = cancel.cancelled() => bail!("Download cancelled"),
            _ = tokio::time::sleep(Duration::from_secs(attempt.into())) => {}
        }
        attempt += 1;
    }
}

async fn fetch(
    client: &Client,
    url: Url,
    limit: usize,
    probe: bool,
    cancel: &CancellationToken,
) -> Result<(StatusCode, Vec<u8>)> {
    let operation = async {
        let mut request = client.get(url);
        if probe {
            request = request.header(reqwest::header::RANGE, "bytes=0-15");
        }
        let mut response = request.send().await?;
        let status = response.status();
        let mut bytes = Vec::new();
        if status.is_success() {
            while let Some(chunk) = response.chunk().await? {
                let remaining = limit.saturating_sub(bytes.len());
                if chunk.len() > remaining && !probe {
                    bail!(UNAVAILABLE);
                }
                bytes.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
                if probe && bytes.len() == limit {
                    break;
                }
            }
        }
        Ok((status, bytes))
    };
    tokio::select! { biased; _ = cancel.cancelled() => bail!("Download cancelled"), result = operation => result }
}

async fn captures(
    client: &Client,
    target: &str,
    media: bool,
    cancel: &CancellationToken,
) -> Result<Vec<(String, String)>> {
    let mut query = Url::parse(CDX)?;
    query
        .query_pairs_mut()
        .append_pair("url", target)
        .append_pair("matchType", "prefix")
        .append_pair("limit", if media { "5" } else { "25" })
        .append_pair("fl", "timestamp,original")
        .append_pair("filter", "statuscode:200");
    if media {
        query
            .query_pairs_mut()
            .append_pair("filter", "mimetype:video/mp4");
    }
    let (status, bytes) = read(client, query, MAX_METADATA, false, cancel).await?;
    if status.is_server_error()
        || status == StatusCode::TOO_MANY_REQUESTS
        || bytes.first() == Some(&b'<')
    {
        bail!(UNAVAILABLE);
    }
    Ok(String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|line| {
            let (time, original) = line.split_once(' ')?;
            (time.len() == 14 && time.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| (time.into(), original.trim().into()))
        })
        .collect())
}

fn replay(time: &str, original: &str) -> Result<Url> {
    Ok(Url::parse(&format!(
        "https://web.archive.org/web/{time}id_/{original}"
    ))?)
}

fn variants(text: &str) -> Vec<(usize, Url)> {
    let text = text.replace("\\/", "/");
    let mut seen = HashSet::new();
    let mut result: Vec<_> = VIDEO
        .find_iter(&text)
        .filter_map(|item| {
            let url = Url::parse(item.as_str()).ok().filter(allowed)?;
            let height = DIMENSIONS
                .captures(url.path())
                .and_then(|parts| parts[1].parse().ok())
                .unwrap_or(0);
            seen.insert(url.path().to_owned()).then_some((height, url))
        })
        .collect();
    result.sort_by_key(|(height, _)| std::cmp::Reverse(*height));
    result
}

async fn playable(client: &Client, url: Url, cancel: &CancellationToken) -> Result<Option<Url>> {
    let valid = |(status, body): (StatusCode, Vec<u8>)| {
        status.is_success() && body.get(4..8) == Some(b"ftyp")
    };
    if read(client, url.clone(), 16, true, cancel)
        .await
        .is_ok_and(valid)
    {
        return Ok(Some(url));
    }
    for (time, original) in captures(
        client,
        url.as_str().split('?').next().unwrap_or_default(),
        true,
        cancel,
    )
    .await?
    .into_iter()
    .rev()
    {
        let Some(original) = Url::parse(&original)
            .ok()
            .filter(|item| allowed(item) && item.host_str() == url.host_str())
        else {
            continue;
        };
        let source = replay(&time, original.as_str())?;
        if read(client, source.clone(), 16, true, cancel)
            .await
            .is_ok_and(valid)
        {
            return Ok(Some(source));
        }
    }
    Ok(None)
}

pub async fn recover(
    url: &Url,
    quality: &str,
    cancel: &CancellationToken,
) -> Result<Option<Recovered>> {
    let Some((screen_name, id)) = status_link(url) else {
        return Ok(None);
    };
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(20))
        .user_agent("NUVEL Studio")
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 5 && allowed(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()?;
    let operation = async {
        let endpoint = format!("cdn.syndication.twimg.com/tweet-result?id={id}");
        for (time, original) in captures(&client, &endpoint, false, cancel)
            .await?
            .into_iter()
            .rev()
        {
            let Some(embedded) = Url::parse(&original).ok() else {
                continue;
            };
            if embedded.host_str() != Some("cdn.syndication.twimg.com")
                || embedded.path() != "/tweet-result"
                || !embedded
                    .query_pairs()
                    .any(|(key, value)| key == "id" && value == id)
            {
                continue;
            }
            let (_, metadata) = read(
                &client,
                replay(&time, embedded.as_str())?,
                MAX_METADATA,
                false,
                cancel,
            )
            .await?;
            let Ok(json) = serde_json::from_slice::<Value>(&metadata) else {
                continue;
            };
            let mut videos = variants(&String::from_utf8_lossy(&metadata));
            if let Ok(cap) = quality.parse::<usize>() {
                if videos
                    .iter()
                    .any(|(height, _)| *height > 0 && *height <= cap)
                {
                    videos.retain(|(height, _)| *height > 0 && *height <= cap);
                } else {
                    videos.reverse();
                }
            }
            let name: String = json["user"]["screen_name"]
                .as_str()
                .unwrap_or(screen_name)
                .chars()
                .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
                .take(15)
                .collect();
            let name = if name.is_empty() { "x" } else { &name };
            for (_, url) in videos {
                if let Some(url) = playable(&client, url, cancel).await? {
                    return Ok(Some(Recovered {
                        url,
                        title: post_title(&json, name, id),
                        stem: format!("X-{name}-{id} [recovered]"),
                    }));
                }
            }
        }
        Ok(None)
    };
    tokio::time::timeout(Duration::from_secs(65), operation)
        .await
        .map_err(|_| anyhow!(UNAVAILABLE))?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognizes_status_links_and_limits_recovery_to_video_cdn() {
        assert_eq!(
            status_link(&Url::parse("https://x.com/i/web/status/123450").unwrap()),
            Some(("", "123450"))
        );
        assert!(
            status_link(&Url::parse("https://x.com.example.org/user/status/123450").unwrap())
                .is_none()
        );
        let found = variants(
            r#"https:\/\/video.twimg.com\/foo\/800x600\/a.mp4 https://example.org/x.mp4 https://video.twimg.com/foo/320x200/b.mp4"#,
        );
        assert_eq!(
            found.iter().map(|entry| entry.0).collect::<Vec<_>>(),
            vec![600, 200]
        );
    }

    #[test]
    fn recovered_posts_are_named_after_their_text() {
        let post = serde_json::json!({"text":"ทดสอบ\n  clip https://t.co/abc https://t.co/def"});
        assert_eq!(post_title(&post, "user", "123450"), "ทดสอบ clip");
        assert_eq!(post_title(&Value::Null, "user", "123450"), "@user 123450");
    }

    #[tokio::test]
    async fn a_busy_archive_is_asked_again() {
        use std::sync::atomic::{AtomicU32, Ordering};
        use std::sync::Arc;
        let served = Arc::new(AtomicU32::new(0));
        let count = served.clone();
        let busy_once = axum::routing::get(move || {
            let first = count.fetch_add(1, Ordering::SeqCst) == 0;
            async move {
                if first {
                    (StatusCode::BAD_GATEWAY, "")
                } else {
                    (StatusCode::OK, "found")
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
        let app = axum::Router::new().route("/", busy_once);
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let cancel = CancellationToken::new();
        let result = retry(&Client::new(), url, 64, false, 3, &cancel).await;
        assert_eq!(result.unwrap(), (StatusCode::OK, b"found".to_vec()));
        assert_eq!(served.load(Ordering::SeqCst), 2);
        server.abort();
    }
}
