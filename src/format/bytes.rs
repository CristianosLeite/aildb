//! Numbers read from bytes within their bounds, and written.

use crate::error::{Error, Result};

/// A place in a slice of bytes that is read forwards. A read beyond the
/// end is an error that names what was being read.
pub struct Rd<'a> {
    bytes: &'a [u8],
    at: usize,
    what: &'static str,
}

impl<'a> Rd<'a> {
    pub fn new(bytes: &'a [u8], what: &'static str) -> Rd<'a> {
        Rd { bytes, at: 0, what }
    }

    pub fn at(&self) -> usize {
        self.at
    }

    pub fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > self.left() {
            return Err(Error::invalid(format!("{} ends too early", self.what)));
        }
        let s = &self.bytes[self.at..self.at + n];
        self.at += n;
        Ok(s)
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    pub fn u32(&mut self) -> Result<u32> {
        Ok(u32_at(self.take(4)?, 0))
    }

    pub fn u64(&mut self) -> Result<u64> {
        Ok(u64_at(self.take(8)?, 0))
    }

    /// A length or an offset of 8 bytes that this machine can address.
    pub fn size(&mut self) -> Result<usize> {
        let v = self.u64()?;
        usize::try_from(v).map_err(|_| Error::invalid(format!("{} is too large", self.what)))
    }

    /// The zeros up to the next multiple of 8.
    pub fn pad8(&mut self) -> Result<()> {
        let n = pad8(self.at) - self.at;
        if self.take(n)?.iter().any(|&b| b != 0) {
            return Err(Error::invalid(format!(
                "{} has bytes that are not zeros where zeros are",
                self.what
            )));
        }
        Ok(())
    }
}

/// The four bytes at `at` as a number; the caller has checked the bounds.
pub fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The eight bytes at `at` as a number; the caller has checked the bounds.
pub fn u64_at(b: &[u8], at: usize) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(a)
}

/// The first multiple of 8 at or after `n`.
pub fn pad8(n: usize) -> usize {
    n.div_ceil(8) * 8
}

/// Zeros appended up to the next multiple of 8.
pub fn put_pad8(out: &mut Vec<u8>) {
    out.resize(pad8(out.len()), 0);
}

pub fn put_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

pub fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

pub fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

pub fn crc(bytes: &[u8]) -> u32 {
    crc32fast::hash(bytes)
}

/// Vectors as the bytes of their elements, each a binary32.
pub fn put_f32s(out: &mut Vec<u8>, v: &[f32]) {
    out.reserve(v.len() * 4);
    for x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

/// The elements of the vectors in `b`, whose length is a multiple of 4.
pub fn f32s(b: &[u8]) -> impl ExactSizeIterator<Item = f32> + '_ {
    b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c))
}
