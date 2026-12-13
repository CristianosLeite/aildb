//! An engine for the tests, which needs no model file: the vector of a
//! text is made of its words, so texts that share words are near each
//! other. It is compiled only with the feature `fake-embedder`, which
//! the executable that is distributed has not.

use super::{Embedder, Kind};
use crate::error::{Error, Result};

pub struct Fake {
    dimension: usize,
}

impl Fake {
    /// The engine that `fake:<dimension>` names.
    pub fn new(dimension: &str) -> Result<Fake> {
        match dimension.parse::<usize>() {
            Ok(d) if (1..=4096).contains(&d) => Ok(Fake { dimension: d }),
            _ => Err(Error::Embedding(format!(
                "fake:{dimension} is no model of the fake engine: the dimension is 1 to 4096"
            ))),
        }
    }
}

/// FNV-1a of 64 bits.
fn hash(word: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in word.bytes() {
        h = (h ^ u64::from(b.to_ascii_lowercase())).wrapping_mul(0x100000001b3);
    }
    h
}

impl Embedder for Fake {
    fn dimension(&self) -> usize {
        self.dimension
    }

    fn embed(&mut self, texts: &[&str], _kind: Kind) -> Result<Vec<Vec<f32>>> {
        let mut out = Vec::with_capacity(texts.len());
        for text in texts {
            // a text that has the word `fail-embedding` is one the
            // engine cannot embed, for the tests of that
            if text.contains("fail-embedding") {
                return Err(Error::Embedding("the fake engine was asked to fail".into()));
            }
            let mut v = vec![0f32; self.dimension];
            for word in text
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
            {
                let h = hash(word);
                let at = (h % self.dimension as u64) as usize;
                v[at] += if h >> 63 == 0 { 1.0 } else { -1.0 };
            }
            // a text of no words still has a direction
            if v.iter().all(|x| *x == 0.0) {
                v[0] = 1.0;
            }
            out.push(v);
        }
        Ok(out)
    }
}
