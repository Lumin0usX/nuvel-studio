// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use std::io::{self, Read, Write};

/// Copy untrusted input without writing beyond its declared/allowed size.
/// Cancellation is checked between fixed-size blocks, including empty input.
pub fn copy_bounded(
    source: &mut impl Read,
    destination: &mut impl Write,
    limit: u64,
    mut cancelled: impl FnMut() -> bool,
) -> io::Result<u64> {
    let mut copied = 0u64;
    let mut buffer = [0; 64 * 1024];
    loop {
        if cancelled() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
        }
        let length = source.read(&mut buffer)?;
        if length == 0 {
            return Ok(copied);
        }
        copied = copied
            .checked_add(length as u64)
            .filter(|size| *size <= limit)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Input exceeds its allowed size.",
                )
            })?;
        destination.write_all(&buffer[..length])?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn exact_size_and_empty_inputs_are_copied() {
        let mut output = Vec::new();
        assert_eq!(
            copy_bounded(&mut Cursor::new(b"data"), &mut output, 4, || false).unwrap(),
            4
        );
        assert_eq!(output, b"data");
        assert_eq!(
            copy_bounded(&mut Cursor::new(b""), &mut output, 0, || false).unwrap(),
            0
        );
    }

    #[test]
    fn oversized_input_is_rejected_before_writing_the_excess_block() {
        let mut output = Vec::new();
        let error =
            copy_bounded(&mut Cursor::new(b"oversized"), &mut output, 4, || false).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(output.is_empty());
    }

    #[test]
    fn cancellation_never_writes_the_input() {
        let mut output = Vec::new();
        assert_eq!(
            copy_bounded(&mut Cursor::new(b"data"), &mut output, 4, || true)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Interrupted
        );
        assert!(output.is_empty());
    }
}
