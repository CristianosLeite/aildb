//! The embedding engine: texts in, vectors out, computed in this
//! process from a model file (`docs/embedding.md`).

#[cfg(feature = "fake-embedder")]
pub mod fake;
#[cfg(feature = "llama")]
pub mod llama;

use std::fs::File;
use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::error::{Error, Result};

/// What a text is embedded as. A model may want another prefix for
/// each, which the caller puts before the text; the engine is told so
/// that an engine which treats the two differently can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Document,
    Query,
}

pub trait Embedder: Send {
    /// The number of elements of a vector of this model.
    fn dimension(&self) -> usize;

    /// The vector of each text, in their order, as the model gives
    /// them: not normalized by this function.
    fn embed(&mut self, texts: &[&str], kind: Kind) -> Result<Vec<Vec<f32>>>;
}

/// How an engine is asked to run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The threads of the processor it computes on; 0 is one for each
    /// processor.
    pub threads: usize,
    /// How many layers of the model go to a graphics card, in an
    /// executable built for one; `None` is all of them.
    pub gpu_layers: Option<u32>,
}

/// The engine for the model that `model` names: a file of GGUF.
pub fn open(model: &str, options: &Options) -> Result<Box<dyn Embedder>> {
    #[cfg(feature = "fake-embedder")]
    if let Some(dimension) = model.strip_prefix("fake:") {
        let _ = options;
        return Ok(Box::new(fake::Fake::new(dimension)?));
    }
    #[cfg(feature = "llama")]
    {
        Ok(Box::new(llama::Llama::load(Path::new(model), options)?))
    }
    #[cfg(not(feature = "llama"))]
    {
        let _ = (model, options);
        Err(Error::Embedding(
            "this aildb was built without its embedding engine".into(),
        ))
    }
}

/// The SHA-256 of a file, in hexadecimal: the identity of a model.
pub fn file_sha256(path: &Path) -> Result<String> {
    let name = path.display();
    let mut file = File::open(path).map_err(|e| Error::io(format!("cannot open {name}"), e))?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let n = file
            .read(&mut buffer)
            .map_err(|e| Error::io(format!("cannot read {name}"), e))?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
