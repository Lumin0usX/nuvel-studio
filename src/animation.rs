// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

//! Bounded container metadata for preserving animations during image resizing.
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

pub const MAX_FRAMES: u32 = 200;
pub const MAX_OUTPUT_PIXELS: u64 = 64_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Png,
    Gif,
    Webp,
    Tiff,
}

#[derive(Debug, PartialEq)]
pub struct Animation {
    pub format: Format,
    pub frames: u32,
    pub plays: Option<u32>,
}

pub fn read(path: &Path) -> io::Result<Option<Animation>> {
    if let Some(png) = crate::png_info::read(path)? {
        return Ok(png.animated.then_some(Animation {
            format: Format::Png,
            frames: png.frames,
            plays: Some(png.plays),
        }));
    }
    let mut file = std::fs::File::open(path)?;
    inspect(&mut file)
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid image container metadata.",
    )
}

fn skip(input: &mut (impl Read + Seek), count: u64, size: u64) -> io::Result<()> {
    let end = input
        .stream_position()?
        .checked_add(count)
        .filter(|end| *end <= size)
        .ok_or_else(invalid)?;
    input.seek(SeekFrom::Start(end))?;
    Ok(())
}

fn byte(input: &mut impl Read) -> io::Result<u8> {
    let mut value = [0];
    input.read_exact(&mut value)?;
    Ok(value[0])
}

fn sub_blocks(input: &mut (impl Read + Seek), size: u64) -> io::Result<()> {
    loop {
        let length = byte(input)?;
        if length == 0 {
            return Ok(());
        }
        skip(input, u64::from(length), size)?;
    }
}

fn inspect(input: &mut (impl Read + Seek)) -> io::Result<Option<Animation>> {
    let size = input.seek(SeekFrom::End(0))?;
    input.seek(SeekFrom::Start(0))?;
    let mut header = [0; 12];
    if input.read_exact(&mut header).is_err() {
        return Ok(None);
    }
    if header.starts_with(b"GIF87a") || header.starts_with(b"GIF89a") {
        // Header + logical screen descriptor, followed by optional color table.
        input.seek(SeekFrom::Start(10))?;
        let flags = byte(input)?;
        skip(input, 2, size)?;
        if flags & 0x80 != 0 {
            skip(input, 3 * (1u64 << ((flags & 7) + 1)), size)?;
        }
        let mut info = Animation {
            format: Format::Gif,
            frames: 0,
            plays: None,
        };
        loop {
            match byte(input)? {
                0x3b => return Ok(Some(info)),
                0x21 => {
                    if byte(input)? == 0xff {
                        let length = usize::from(byte(input)?);
                        let mut application = vec![0; length];
                        input.read_exact(&mut application)?;
                        if application == b"NETSCAPE2.0" || application == b"ANIMEXTS1.0" {
                            let length = byte(input)?;
                            if length == 3 {
                                let mut data = [0; 3];
                                input.read_exact(&mut data)?;
                                if data[0] == 1 {
                                    info.plays =
                                        Some(u32::from(u16::from_le_bytes([data[1], data[2]])));
                                }
                            } else {
                                skip(input, u64::from(length), size)?;
                            }
                            if length != 0 {
                                sub_blocks(input, size)?;
                            }
                        } else {
                            sub_blocks(input, size)?;
                        }
                    } else {
                        sub_blocks(input, size)?;
                    }
                }
                0x2c => {
                    let mut descriptor = [0; 9];
                    input.read_exact(&mut descriptor)?;
                    if descriptor[8] & 0x80 != 0 {
                        skip(input, 3 * (1u64 << ((descriptor[8] & 7) + 1)), size)?;
                    }
                    byte(input)?; // LZW minimum code size.
                    sub_blocks(input, size)?;
                    info.frames += 1;
                    if info.frames > MAX_FRAMES {
                        return Ok(Some(info));
                    }
                }
                0 => {} // Padding accepted by image decoders.
                _ => return Err(invalid()),
            }
        }
    }
    if &header[..4] == b"RIFF" && &header[8..] == b"WEBP" {
        let declared = u64::from(u32::from_le_bytes(header[4..8].try_into().unwrap())) + 8;
        if declared > size {
            return Err(invalid());
        }
        let mut info = Animation {
            format: Format::Webp,
            frames: 0,
            plays: None,
        };
        while input.stream_position()?.saturating_add(8) <= declared {
            let mut chunk = [0; 8];
            input.read_exact(&mut chunk)?;
            let length = u64::from(u32::from_le_bytes(chunk[4..].try_into().unwrap()));
            let end = input
                .stream_position()?
                .checked_add(length)
                .and_then(|end| end.checked_add(length % 2))
                .filter(|end| *end <= declared)
                .ok_or_else(invalid)?;
            if &chunk[..4] == b"ANIM" && length >= 6 {
                let mut data = [0; 6];
                input.read_exact(&mut data)?;
                info.plays = Some(u32::from(u16::from_le_bytes([data[4], data[5]])));
            } else if &chunk[..4] == b"ANMF" {
                info.frames += 1;
            }
            if info.frames > MAX_FRAMES {
                return Ok(Some(info));
            }
            input.seek(SeekFrom::Start(end))?;
        }
        return Ok((info.frames > 0).then_some(info));
    }
    // Classic TIFF stores a linked list of image directories. A second page
    // must not silently become a single-frame output when resizing.
    let little = &header[..4] == b"II*\0";
    if little || &header[..4] == b"MM\0*" {
        let number = |bytes: [u8; 4]| {
            if little {
                u32::from_le_bytes(bytes)
            } else {
                u32::from_be_bytes(bytes)
            }
        };
        let offset = u64::from(number(header[4..8].try_into().unwrap()));
        if offset < 8 || offset.saturating_add(2) > size {
            return Err(invalid());
        }
        input.seek(SeekFrom::Start(offset))?;
        let mut count = [0; 2];
        input.read_exact(&mut count)?;
        let count = if little {
            u16::from_le_bytes(count)
        } else {
            u16::from_be_bytes(count)
        };
        skip(input, u64::from(count) * 12, size)?;
        let mut next = [0; 4];
        input.read_exact(&mut next)?;
        return Ok(Some(Animation {
            format: Format::Tiff,
            frames: if number(next) == 0 { 1 } else { 2 },
            plays: None,
        }));
    }
    Ok(None)
}

pub fn frame_limit(width: u32, height: u32, cap: u32) -> io::Result<u32> {
    if width == 0 || height == 0 || cap == 0 {
        return Err(invalid());
    }
    let ratio = (f64::from(cap) / f64::from(width.max(height))).min(1.0);
    let pixels =
        (f64::from(width) * ratio).ceil() as u64 * (f64::from(height) * ratio).ceil() as u64;
    Ok((MAX_OUTPUT_PIXELS / pixels.max(1)).min(u64::from(MAX_FRAMES)) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn gif_frames_and_loop_counts_are_retained_without_decoding() {
        let mut data = b"GIF89a\x01\0\x01\0\0\0\0".to_vec();
        data.extend_from_slice(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x03\0\0");
        for _ in 0..2 {
            data.extend_from_slice(b"\x2c\0\0\0\0\x01\0\x01\0\0\x02\x01\0\0");
        }
        data.push(0x3b);
        assert_eq!(
            inspect(&mut Cursor::new(data)).unwrap(),
            Some(Animation {
                format: Format::Gif,
                frames: 2,
                plays: Some(3)
            })
        );
    }

    #[test]
    fn webp_frame_counts_and_loops_are_read_from_bounded_chunks() {
        let mut data = b"RIFF\0\0\0\0WEBP".to_vec();
        data.extend_from_slice(b"ANIM\x06\0\0\0\0\0\0\0\x02\0");
        data.extend_from_slice(b"ANMF\0\0\0\0ANMF\0\0\0\0");
        let size = (data.len() - 8) as u32;
        data[4..8].copy_from_slice(&size.to_le_bytes());
        assert_eq!(
            inspect(&mut Cursor::new(data.clone())).unwrap(),
            Some(Animation {
                format: Format::Webp,
                frames: 2,
                plays: Some(2)
            })
        );
        data[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(inspect(&mut Cursor::new(data)).is_err());
    }

    #[test]
    fn frame_budget_enforces_both_frame_count_and_total_output_pixels() {
        assert_eq!(frame_limit(900, 500, 640).unwrap(), 200);
        assert!(frame_limit(8000, 8000, 4096).unwrap() < 4);
        assert!(frame_limit(0, 500, 640).is_err());
    }
}
