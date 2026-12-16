//! What the bytes of a file say against a picture where the reader
//! of pictures of the engine says nothing (`embed::check`): the few
//! files that it gives up without a reason, which are told from a
//! picture that it had no memory for. No model is needed.

mod common;

use aildb::embed::check::unread;

fn picture() -> Vec<u8> {
    common::png_file(64, 48, |x, y| [x as u8 * 4, y as u8 * 5, 90])
}

/// A chunk of PNG: its length, its name, its bytes and its sum.
fn chunk(name: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut out = (body.len() as u32).to_be_bytes().to_vec();
    let mut summed = name.to_vec();
    summed.extend_from_slice(body);
    out.extend_from_slice(&summed);
    out.extend_from_slice(&aildb::format::bytes::crc(&summed).to_be_bytes());
    out
}

#[test]
fn a_stream_with_a_block_of_no_kind_is_no_picture() {
    let whole = picture();
    assert_eq!(unread(&whole), None);
    // the block of the kind 3, for which the reader of llama.cpp
    // gives no picture and no reason
    let bad = common::png_of_no_block(&whole);
    assert_eq!(bad.len(), whole.len());
    let why = unread(&bad).unwrap();
    assert!(why.contains("no stream of DEFLATE"), "{why}");
    // and as many chunks `IDAT` as there are bytes, the two that
    // begin the stream in two chunks
    let at = 8 + 25;
    let length = u32::from_be_bytes([bad[at], bad[at + 1], bad[at + 2], bad[at + 3]]) as usize;
    let stream = &bad[at + 8..at + 8 + length];
    let mut pieces = bad[..at].to_vec();
    for byte in &stream[..4] {
        pieces.extend_from_slice(&chunk(b"IDAT", &[*byte]));
    }
    pieces.extend_from_slice(&chunk(b"tEXt", b"note\0between"));
    pieces.extend_from_slice(&chunk(b"IDAT", &stream[4..]));
    pieces.extend_from_slice(&chunk(b"IEND", &[]));
    assert!(unread(&pieces).is_some());
    // what follows the chunk `IEND` is not of the picture
    let mut after = whole.clone();
    after.extend_from_slice(&chunk(b"IDAT", stream));
    assert_eq!(unread(&after), None);
}

/// A picture of PNG of this size, bits and kind of colours whose
/// packed points are those of `stream`, with a chunk `tRNS` before
/// them if `clear`.
fn headed(width: u32, height: u32, bits: u8, colours: u8, clear: bool, stream: &[u8]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = width.to_be_bytes().to_vec();
    head.extend_from_slice(&height.to_be_bytes());
    head.extend_from_slice(&[bits, colours, 0, 0, 0]);
    out.extend_from_slice(&chunk(b"IHDR", &head));
    if clear {
        out.extend_from_slice(&chunk(b"tRNS", &[0; 6]));
    }
    out.extend_from_slice(&chunk(b"IDAT", stream));
    out.extend_from_slice(&chunk(b"IEND", &[]));
    out
}

#[test]
fn points_that_the_reader_asks_no_memory_for_are_no_picture() {
    // a stream of one stored block of no byte
    let stream = [0x78, 0x01, 0x01, 0, 0, 0xFF, 0xFF, 0, 0, 0, 1];
    // 16384 by 16384 points are 268435456: of four samples of two
    // bytes they are 2 GiB, one byte more than the reader counts
    let side = 16384;
    let why = unread(&headed(side, side, 16, 6, false, &stream)).unwrap();
    assert!(why.contains("more bytes than a reader lays out"), "{why}");
    // three samples of two bytes and a colour that is clear
    assert!(unread(&headed(side, side, 16, 2, true, &stream)).is_some());
    // and what it does lay out: a point fewer, a sample fewer, one
    // byte a sample, and a palette
    assert_eq!(unread(&headed(side, side - 1, 16, 6, false, &stream)), None);
    assert_eq!(unread(&headed(side, side, 16, 2, false, &stream)), None);
    assert_eq!(unread(&headed(side, side, 8, 6, false, &stream)), None);
    assert_eq!(unread(&headed(side, side, 8, 3, true, &stream)), None);
    assert_eq!(unread(&headed(64, 48, 16, 6, true, &stream)), None);
}

#[test]
fn what_the_reader_says_itself_is_not_said_here() {
    let whole = picture();
    // a file that ends early: in its points, in a chunk, after its
    // head, and one with words where its points would be, as the
    // pictures of the tests of the engine of the tests are
    for end in [whole.len() - 12, whole.len() - 500, 40, 33, 8] {
        assert_eq!(unread(&whole[..end]), None, "{end}");
    }
    let mut words = common::png_head(64, 48);
    words.extend_from_slice(b" zebra stripes savanna ");
    assert_eq!(unread(&words), None);
    // a stream whose sum is another: the reader does not look at it
    let at = 8 + 25;
    let length = u32::from_be_bytes([whole[at], whole[at + 1], whole[at + 2], whole[at + 3]]);
    let mut summed = whole.clone();
    summed[at + 8 + length as usize - 1] ^= 0xFF;
    assert_eq!(unread(&summed), None);
    // a stream that has no points at all
    let mut none = whole[..at].to_vec();
    none.extend_from_slice(&chunk(b"IDAT", &[]));
    none.extend_from_slice(&chunk(b"IEND", &[]));
    assert_eq!(unread(&none), None);
    // and bytes that are no file of the two kinds
    assert_eq!(unread(b"no picture"), None);
    assert_eq!(unread(b""), None);
}

#[test]
fn a_scan_of_a_part_that_the_frame_has_not_is_no_picture() {
    // a frame of three parts, named 1, 2 and 3
    let head = common::jpeg_head(64, 48, 0xC0, 8);
    let scan = |names: &[u8]| {
        let mut out = head.clone();
        out.extend_from_slice(&[0xFF, 0xDA, 0, 6 + 2 * names.len() as u8, names.len() as u8]);
        for name in names {
            out.extend_from_slice(&[*name, 0x00]);
        }
        out.extend_from_slice(&[0, 63, 0]);
        out
    };
    assert_eq!(unread(&scan(&[1, 2, 3])), None);
    assert_eq!(unread(&scan(&[2])), None);
    let why = unread(&scan(&[1, 2, 9])).unwrap();
    assert!(why.contains("its frame has not"), "{why}");
    assert!(unread(&scan(&[7])).is_some());
    // the head alone, a file that ends in its scan, and a scan
    // before any frame say nothing
    assert_eq!(unread(&head), None);
    let cut = scan(&[1, 2, 9]);
    assert_eq!(unread(&cut[..cut.len() - 6]), None);
    let mut first = vec![0xFF, 0xD8, 0xFF, 0xDA, 0, 8, 1, 9, 0, 0, 63, 0];
    first.extend_from_slice(&head[2..]);
    assert_eq!(unread(&first), None);
}
