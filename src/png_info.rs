// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug, PartialEq)]
pub struct PngInfo {
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub plays: u32,
    pub animated: bool,
}

pub fn read(path: &Path) -> io::Result<Option<PngInfo>> {
    parse(&mut std::fs::File::open(path)?)
}

fn parse(input: &mut (impl Read + Seek)) -> io::Result<Option<PngInfo>> {
    let mut signature = [0; 8];
    if input.read_exact(&mut signature).is_err() || &signature != b"\x89PNG\r\n\x1a\n" {
        return Ok(None);
    }
    let size = input.seek(SeekFrom::End(0))?;
    input.seek(SeekFrom::Start(8))?;
    let mut info = None;
    loop {
        let mut header = [0; 8];
        input.read_exact(&mut header)?;
        let length = u32::from_be_bytes(header[..4].try_into().unwrap()) as u64;
        let end = input
            .stream_position()?
            .checked_add(length)
            .and_then(|end| end.checked_add(4));
        let end = end
            .filter(|end| *end <= size)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Truncated PNG chunk."))?;
        match &header[4..] {
            b"IHDR" if length == 13 && info.is_none() => {
                let mut data = [0; 13];
                input.read_exact(&mut data)?;
                let width = u32::from_be_bytes(data[..4].try_into().unwrap());
                let height = u32::from_be_bytes(data[4..8].try_into().unwrap());
                if width == 0 || height == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid PNG dimensions.",
                    ));
                }
                info = Some(PngInfo {
                    width,
                    height,
                    frames: 1,
                    plays: 0,
                    animated: false,
                });
            }
            b"acTL" if length == 8 => {
                let mut data = [0; 8];
                input.read_exact(&mut data)?;
                let info = info.as_mut().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "Missing PNG header.")
                })?;
                info.frames = u32::from_be_bytes(data[..4].try_into().unwrap());
                info.plays = u32::from_be_bytes(data[4..].try_into().unwrap());
                info.animated = true;
                if info.frames == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid PNG frame count.",
                    ));
                }
            }
            b"IDAT" | b"IEND" => return Ok(info),
            _ => {}
        }
        input.seek(SeekFrom::Start(end))?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn chunk(bytes: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
        bytes.extend_from_slice(&(data.len() as u32).to_be_bytes());
        bytes.extend_from_slice(name);
        bytes.extend_from_slice(data);
        bytes.extend_from_slice(&[0; 4]); // Metadata parsing leaves CRC validation to the decoder.
    }

    #[test]
    fn reads_animation_before_pixel_data_without_decoding_frames() {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&900u32.to_be_bytes());
        ihdr.extend_from_slice(&500u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        chunk(&mut bytes, b"IHDR", &ihdr);
        chunk(&mut bytes, b"acTL", &[0, 0, 0, 2, 0, 0, 0, 3]);
        chunk(&mut bytes, b"IDAT", &[]);
        assert_eq!(
            parse(&mut Cursor::new(bytes)).unwrap(),
            Some(PngInfo {
                width: 900,
                height: 500,
                frames: 2,
                plays: 3,
                animated: true
            })
        );
    }

    #[test]
    fn rejects_chunks_past_the_file_boundary() {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&u32::MAX.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        assert!(parse(&mut Cursor::new(bytes)).is_err());
        assert!(parse(&mut Cursor::new(b"not a png")).unwrap().is_none());
    }
}
