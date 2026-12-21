// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use std::io;
use tokio::io::{AsyncBufRead, AsyncBufReadExt};

/// Read one UTF-8 line without allowing its encoded bytes (including newline)
/// to exceed the limit. A missing newline cannot grow memory without bound.
pub async fn read_line(
    input: &mut (impl AsyncBufRead + Unpin),
    limit: usize,
) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    loop {
        let available = input.fill_buf().await?;
        if available.is_empty() {
            break;
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let count = newline.map_or(available.len(), |index| index + 1);
        if bytes
            .len()
            .checked_add(count)
            .is_none_or(|length| length > limit)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "The media engine output line exceeds its safety limit.",
            ));
        }
        bytes.extend_from_slice(&available[..count]);
        input.consume(count);
        if newline.is_some() {
            break;
        }
    }
    if bytes.is_empty() {
        return Ok(None);
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
    }
    String::from_utf8(bytes).map(Some).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "The media engine returned invalid UTF-8.",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncWriteExt, BufReader};

    #[tokio::test]
    async fn supports_crlf_empty_lines_and_unterminated_final_lines() {
        let mut reader = BufReader::new(&b"first\r\n\nlast"[..]);
        assert_eq!(
            read_line(&mut reader, 8).await.unwrap().as_deref(),
            Some("first")
        );
        assert_eq!(
            read_line(&mut reader, 8).await.unwrap().as_deref(),
            Some("")
        );
        assert_eq!(
            read_line(&mut reader, 8).await.unwrap().as_deref(),
            Some("last")
        );
        assert!(read_line(&mut reader, 8).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn oversized_unterminated_lines_fail_before_waiting_for_eof() {
        let (mut writer, reader) = tokio::io::duplex(32);
        writer.write_all(b"0123456789").await.unwrap();
        let error = read_line(&mut BufReader::new(reader), 8).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[tokio::test]
    async fn invalid_utf8_is_rejected_without_echoing_upstream_data() {
        let error = read_line(&mut BufReader::new(&b"\xffsecret\n"[..]), 32)
            .await
            .unwrap_err();
        assert!(!error.to_string().contains("secret"));
    }
}
