//! llama.cpp, linked into the executable: a model file of GGUF loaded
//! once, and the texts embedded on the processor or, in an executable
//! built for one, on a graphics card.

use std::num::NonZeroU32;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::model::params::LlamaModelParams;

use super::{Embedder, Kind, Options, TOGETHER};
use crate::error::{Error, Result};

/// What llama.cpp logged as errors since the list was last emptied,
/// a line each, and whether the line that is being written is one of
/// them: a line comes in pieces, of which those after the first have
/// no level of their own.
struct Said {
    errors: Vec<String>,
    open: bool,
}

static SAID: Mutex<Said> = Mutex::new(Said {
    errors: Vec::new(),
    open: false,
});

/// One model is loaded at a time, so that the errors llama.cpp logs
/// while it loads one are those of that model.
static LOADING: Mutex<()> = Mutex::new(());

/// The log of llama.cpp and of its tensor library: nothing is
/// printed, and the lines of an error are kept, since the reason of a
/// model that does not load is said nowhere else.
unsafe extern "C" fn record(
    level: llama_cpp_sys_2::ggml_log_level,
    text: *const std::os::raw::c_char,
    _data: *mut std::os::raw::c_void,
) {
    if text.is_null() {
        return;
    }
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    let said = &mut *said;
    let more = level == llama_cpp_sys_2::GGML_LOG_LEVEL_CONT && said.open;
    if level != llama_cpp_sys_2::GGML_LOG_LEVEL_ERROR && !more {
        said.open = false;
        return;
    }
    // SAFETY: llama.cpp gives a string that ends with a zero and
    // lives until this function returns
    let text = unsafe { std::ffi::CStr::from_ptr(text) }.to_string_lossy();
    // a line is open until a piece ends it
    let open = !text.ends_with('\n');
    if more && let Some(line) = said.errors.last_mut() {
        line.push_str(&text);
    } else if said.errors.len() < 16 {
        // a failure that logs without end keeps its first lines
        said.errors.push(text.into_owned());
    } else {
        return;
    }
    said.open = open;
}

/// The first error llama.cpp logged, which is the cause of those
/// after it, without the errors that are kept.
fn first_error() -> Option<String> {
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    said.open = false;
    let lines = std::mem::take(&mut said.errors);
    lines
        .iter()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

/// llama.cpp is started once in a process, and says nothing on the
/// standard error: what it has to say of a failure comes back as an
/// error.
fn backend() -> Result<&'static LlamaBackend> {
    static BACKEND: OnceLock<std::result::Result<LlamaBackend, String>> = OnceLock::new();
    BACKEND
        .get_or_init(|| {
            // the log of llama.cpp and that of its tensor library,
            // which a build for a graphics card writes to while it
            // starts: both are taken before anything is started
            // SAFETY: the two calls keep a pointer to a function that
            // lives as long as the process
            unsafe {
                llama_cpp_sys_2::llama_log_set(Some(record), std::ptr::null_mut());
                llama_cpp_sys_2::ggml_log_set(Some(record), std::ptr::null_mut());
            }
            LlamaBackend::init().map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(|e| Error::Embedding(format!("llama.cpp did not start: {e}")))
}

/// The devices llama.cpp can compute on.
pub fn devices() -> Result<Vec<super::Device>> {
    use llama_cpp_2::LlamaBackendDeviceType as Type;
    backend()?;
    Ok(llama_cpp_2::list_llama_ggml_backend_devices()
        .into_iter()
        .map(|d| super::Device {
            name: d.name,
            kind: match d.device_type {
                Type::Cpu => "cpu",
                Type::Gpu => "gpu",
                Type::IntegratedGpu => "igpu",
                Type::Accelerator => "accelerator",
                _ => "unknown",
            },
            backend: d.backend,
            description: d.description,
            memory: d.memory_total as u64,
            memory_free: d.memory_free as u64,
        })
        .collect())
}

pub struct Llama {
    model: LlamaModel,
    threads: i32,
    /// Whether nothing is to be computed on a graphics card: no layer
    /// was asked to go to one.
    processor: bool,
    /// The most tokens of a text that the model takes.
    context: u32,
    /// The most tokens of the texts of one run: as many as a text may
    /// have, and fewer once a context of a run was not made, as on a
    /// card that does not hold it.
    most: usize,
}

impl Llama {
    pub fn load(path: &Path, options: &Options) -> Result<Llama> {
        let name = path.display();
        // llama.cpp ends the process for some files it cannot read:
        // one that is not there or is no GGUF is refused here
        let mut magic = [0u8; 4];
        std::fs::File::open(path)
            .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut magic))
            .map_err(|e| Error::Embedding(format!("cannot read the model {name}: {e}")))?;
        if &magic != b"GGUF" {
            return Err(Error::Embedding(format!(
                "the model {name} is no file of GGUF"
            )));
        }
        let backend = backend()?;
        let mut params = LlamaModelParams::default();
        let mut layers = options.gpu_layers;
        if let Some(asked) = &options.device {
            let all = devices()?;
            let found = all.iter().position(|d| {
                d.name.eq_ignore_ascii_case(asked) || (d.kind != "unknown" && d.kind == asked)
            });
            match found {
                // the processor is every layer kept from a card
                Some(i) if all[i].kind == "cpu" => layers = Some(0),
                Some(i) => {
                    params = params.with_devices(&[i]).map_err(|e| {
                        Error::Embedding(format!("cannot take the device {asked}: {e}"))
                    })?;
                }
                None if asked == "cpu" => layers = Some(0),
                None => {
                    let names: Vec<&str> = all.iter().map(|d| d.name.as_str()).collect();
                    return Err(Error::Embedding(format!(
                        "this aildb has no device {asked}; it has {}",
                        match names.is_empty() {
                            true => "the processor alone".to_string(),
                            false => names.join(", "),
                        }
                    )));
                }
            }
        }
        if let Some(layers) = layers {
            params = params.with_n_gpu_layers(layers);
        }
        // llama.cpp says only that it gave no model: why is the first
        // error it logged while it read the file
        let loading = LOADING.lock().unwrap_or_else(|e| e.into_inner());
        first_error();
        let loaded = LlamaModel::load_from_file(backend, path, &params);
        let reason = first_error();
        drop(loading);
        let model = loaded.map_err(|e| {
            let reason = reason.unwrap_or_else(|| e.to_string());
            Error::Embedding(format!("cannot load the model {name}: {reason}"))
        })?;
        let threads = match options.threads {
            0 => std::thread::available_parallelism().map_or(1, |n| n.get()),
            n => n,
        };
        let context = model.n_ctx_train().clamp(1, 8192);
        Ok(Llama {
            model,
            threads: i32::try_from(threads).unwrap_or(i32::MAX),
            processor: layers == Some(0),
            context,
            most: context as usize,
        })
    }

    /// A context of `model` for runs of at most `size` tokens. It is
    /// given the model and not the engine, which changes what it
    /// asks for while it holds a context that was refused.
    fn context(
        model: &LlamaModel,
        size: usize,
        threads: i32,
        processor: bool,
    ) -> Result<llama_cpp_2::context::LlamaContext<'_>> {
        // as many tokens as a multiple of the sequences it has:
        // llama.cpp ends the process for a context of fewer tokens
        // than sequences, and for one of a model that takes the mean
        // of its tokens whose sequences do not divide its tokens
        let size = u32::try_from(size.max(1).next_multiple_of(TOGETHER)).unwrap_or(u32::MAX);
        // one buffer for the texts of a run of the model, so that each
        // may be as long as the run
        let params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(size))
            .with_n_batch(size)
            .with_n_ubatch(size)
            .with_n_seq_max(TOGETHER as u32)
            .with_kv_unified(true)
            .with_n_threads(threads)
            .with_n_threads_batch(threads)
            .with_embeddings(true);
        // llama.cpp gives a card operations of a model whose layers
        // are all on the processor, unless it is told not to
        let params = match processor {
            true => params.with_op_offload(false).with_offload_kqv(false),
            false => params,
        };
        // llama.cpp says only that it gave no context: why is the
        // first error it logged while it made one, as the memory of
        // a card that does not hold it
        let making = LOADING.lock().unwrap_or_else(|e| e.into_inner());
        first_error();
        let made = model.new_context(backend()?, params);
        let reason = first_error();
        drop(making);
        made.map_err(|e| {
            let reason = reason.unwrap_or_else(|| e.to_string());
            Error::Embedding(format!("llama.cpp could not make a context: {reason}"))
        })
    }
}

impl Embedder for Llama {
    fn dimension(&self) -> usize {
        usize::try_from(self.model.n_embd_out()).unwrap_or(0)
    }

    fn embed(&mut self, texts: &[&str], _kind: Kind) -> Result<Vec<Vec<f32>>> {
        let failed = |what: &str, e: &dyn std::fmt::Display| {
            Error::Embedding(format!("llama.cpp could not {what}: {e}"))
        };
        let vocab = self.model.vocab();
        let mut tokens = Vec::with_capacity(texts.len());
        for text in texts {
            let mut t = vocab.tokenize(text.as_bytes(), true, false);
            // a text of more tokens than the model takes is embedded by
            // its start
            t.truncate(self.context as usize);
            if t.is_empty() {
                return Err(Error::Embedding("a text has no token to embed".into()));
            }
            tokens.push(t);
        }
        if tokens.is_empty() {
            return Ok(Vec::new());
        }
        let lengths: Vec<usize> = tokens.iter().map(Vec::len).collect();
        let longest = lengths.iter().copied().max().unwrap_or(1);
        // the context is made for the longest run of these texts, not
        // for the longest the model takes: a card holds a context of
        // the texts of an index where it holds none of 8192 tokens.
        // One that is still not made is asked again for runs of half
        // the tokens, down to a text alone
        let (mut context, runs, size) = loop {
            let runs = super::runs(&lengths, self.most);
            let size = runs
                .iter()
                .map(|r| lengths[r.clone()].iter().sum())
                .max()
                .unwrap_or(longest);
            match Llama::context(&self.model, size, self.threads, self.processor) {
                Ok(context) => break (context, runs, size),
                Err(_) if size > longest => self.most = (size / 2).max(longest),
                Err(e) => return Err(e),
            }
        };
        let mut batch = LlamaBatch::new(size, 1);
        let mut out = Vec::with_capacity(texts.len());
        for run in runs {
            batch.clear();
            for (seq, t) in tokens[run.clone()].iter().enumerate() {
                batch
                    .add_sequence(t, seq as i32, false)
                    .map_err(|e| failed("take a text", &e))?;
            }
            context.clear_kv_cache();
            context
                .decode(&mut batch)
                .map_err(|e| failed("embed a text", &e))?;
            for seq in 0..run.len() {
                let vector = context.embeddings_seq_ith(seq as i32).map_err(|e| {
                    failed(
                        "give an embedding; the model may be none for embeddings",
                        &e,
                    )
                })?;
                if vector.iter().any(|x| !x.is_finite()) {
                    return Err(Error::Embedding(
                        "the model gave an embedding with an element that is not finite".into(),
                    ));
                }
                out.push(vector.to_vec());
            }
        }
        Ok(out)
    }
}
