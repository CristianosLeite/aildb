//! What the bytes of a file of PNG or of JPEG say against a picture
//! where the reader of pictures of the engine says nothing. stb_image
//! gives no picture and no reason when the system gives it no memory
//! for what it unpacks, and also for a few files that are no picture
//! whatever the machine has: the engine asks here which of the two
//! it was, so that a file that is none is left out of an index and
//! a run that had no memory ends (`docs/embedding.md`, "A model of
//! images"). It says `outofmem` too for a size that it does not
//! compute, whatever memory there is, which is asked here as well.
//! Nothing here calls llama.cpp, and no point of a picture is kept.

use flate2::{Decompress, FlushDecompress, Status};

use crate::index::extract::{JPEG, PNG};

/// Why the bytes are no picture, for the files that the reader of
/// pictures gives up without a reason or with the one of memory
/// that was not given, or nothing: nothing says that the bytes are
/// a picture, only that none of those reasons was found.
///
/// Of a file of PNG: its packed points, the chunks `IDAT` up to the
/// chunk `IEND`, are no stream of DEFLATE that can be unpacked, as
/// one with a block of the kind 3, which no stream has; they are
/// 2 GiB or more; or its points, as the reader lays them out, are
/// 2 GiB or more, which it asks no memory for. They are unpacked a piece at a time and what comes
/// of them is not kept. Of a file of JPEG: its first scan names a
/// part of the picture that its frame has not.
///
/// It says no more than the reader refuses, so that a picture which
/// the reader makes with memory is never said to be none: a chunk
/// that ends after the file, a stream that ends early and the sums
/// of a stream are not looked at, which the reader says itself or
/// does not mind.
pub fn unread(image: &[u8]) -> Option<String> {
    if image.starts_with(PNG) {
        png(image)
    } else if image.starts_with(JPEG) {
        jpeg(image)
    } else {
        None
    }
}

fn png(image: &[u8]) -> Option<String> {
    let mut packed: Vec<&[u8]> = Vec::new();
    let mut bytes = 0u64;
    // a file as an iPhone writes it has a chunk `CgBI`, and its
    // stream has not the two bytes that begin one of zlib
    let mut begun = 2;
    // what the first chunk says: the points, the bits of a sample
    // and the kind of the colours; and whether one colour is said
    // to be clear, which is one sample more of each point
    let mut head: Option<(u64, u8, u8)> = None;
    let mut clear = false;
    let mut at = PNG.len();
    while let Some(chunk) = image.get(at..at + 8) {
        let length = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as usize;
        let Some(body) = at
            .checked_add(8 + length)
            .and_then(|end| image.get(at + 8..end))
        else {
            break;
        };
        match &chunk[4..8] {
            b"IHDR" if at == PNG.len() && length == 13 => {
                let side = |i: usize| {
                    u64::from(u32::from_be_bytes([
                        body[i],
                        body[i + 1],
                        body[i + 2],
                        body[i + 3],
                    ]))
                };
                head = Some((side(0) * side(4), body[8], body[9]));
            }
            b"tRNS" => clear = true,
            b"IDAT" => {
                bytes += length as u64;
                packed.push(body);
            }
            b"CgBI" => begun = 0,
            b"IEND" => break,
            _ => {}
        }
        // the sum of the chunk, which the reader does not look at
        at += 12 + length;
    }
    if bytes > i32::MAX as u64 {
        return Some("its packed points are more bytes than a reader takes".to_string());
    }
    // the samples of a point as the reader lays them out, of one
    // byte or of two: a picture with a palette is laid out as one
    // sample of a byte
    if let Some((points, bits, colours)) = head {
        let samples = match colours {
            0 => Some(1),
            2 => Some(3),
            4 => Some(2),
            6 => Some(4),
            _ => None,
        };
        let wide = if bits == 16 { 2 } else { 1 };
        if let Some(samples) = samples
            && points
                .saturating_mul(samples + u64::from(clear))
                .saturating_mul(wide)
                > i32::MAX as u64
        {
            return Some("its points are more bytes than a reader lays out".to_string());
        }
    }
    let mut unpack = Decompress::new(false);
    let mut out = vec![0u8; 1 << 16];
    for mut part in packed {
        let skip = begun.min(part.len());
        part = &part[skip..];
        begun -= skip;
        while !part.is_empty() {
            let (read, written) = (unpack.total_in(), unpack.total_out());
            match unpack.decompress(part, &mut out, FlushDecompress::None) {
                Err(_) => {
                    return Some(
                        "its packed points are no stream of DEFLATE that can be unpacked"
                            .to_string(),
                    );
                }
                Ok(Status::StreamEnd) => return None,
                Ok(_) => {}
            }
            let taken = (unpack.total_in() - read) as usize;
            // what is neither read nor written goes no further
            if taken == 0 && unpack.total_out() == written {
                return None;
            }
            part = &part[taken.min(part.len())..];
        }
    }
    None
}

fn jpeg(image: &[u8]) -> Option<String> {
    let be16 =
        |at: usize| Some(usize::from(*image.get(at)?) << 8 | usize::from(*image.get(at + 1)?));
    // the names of the parts of the picture that the frame has
    let mut parts: Option<&[u8]> = None;
    let mut at = 2;
    loop {
        // a marker is 0xFF and a byte that is not 0xFF, with bytes of
        // 0xFF before it at will
        if *image.get(at)? != 0xFF {
            return None;
        }
        while *image.get(at)? == 0xFF {
            at += 1;
        }
        let marker = image[at];
        at += 1;
        let length = be16(at)?;
        if length < 2 {
            return None;
        }
        match marker {
            // the frames that the reader takes: the samples, the
            // height, the width, how many parts, and three bytes of
            // each, of which the first is its name
            0xC0..=0xC2 if parts.is_none() => {
                let count = usize::from(*image.get(at + 7)?);
                parts = Some(image.get(at + 8..at + 8 + count * 3)?);
            }
            // the first scan: how many parts, and two bytes of each
            0xDA => {
                let parts = parts?;
                let count = usize::from(*image.get(at + 2)?);
                for i in 0..count {
                    let name = *image.get(at + 3 + i * 2)?;
                    if !parts.chunks(3).any(|part| part[0] == name) {
                        return Some(
                            "a scan of it names a part of the picture that its frame has not"
                                .to_string(),
                        );
                    }
                }
                return None;
            }
            // the tables, the interval, what an application wrote and
            // a comment, which the reader passes by their length
            0xC4 | 0xDB | 0xDD | 0xE0..=0xEF | 0xFE => {}
            // anything else the reader says, or ends the picture at
            _ => return None,
        }
        at += length;
    }
}
