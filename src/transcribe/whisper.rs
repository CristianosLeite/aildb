//! whisper.cpp as the engine of speech (the feature `whisper`). It is
//! compiled by `build.rs` from `vendor/whisper.cpp` and linked with
//! the ggml of llama.cpp; no other source calls it, and it is called
//! through the functions of `shim.cpp`.

use std::ffi::{CStr, CString, c_char, c_int, c_longlong, c_void};
use std::path::Path;
use std::ptr::NonNull;

use super::{Options, RATE, Segment, Transcriber};
use crate::error::{Error, Result};

unsafe extern "C" {
    fn aildb_whisper_open(path: *const c_char, gpu: c_int) -> *mut c_void;
    fn aildb_whisper_multilingual(ctx: *mut c_void) -> c_int;
    fn aildb_whisper_run(
        ctx: *mut c_void,
        samples: *const f32,
        n: c_int,
        threads: c_int,
        language: *const c_char,
    ) -> c_int;
    fn aildb_whisper_segments(ctx: *mut c_void) -> c_int;
    fn aildb_whisper_text(ctx: *mut c_void, i: c_int) -> *const c_char;
    fn aildb_whisper_start(ctx: *mut c_void, i: c_int) -> c_longlong;
    fn aildb_whisper_end(ctx: *mut c_void, i: c_int) -> c_longlong;
    fn aildb_whisper_close(ctx: *mut c_void);
}

/// A model of whisper.cpp that is loaded.
pub struct Whisper {
    ctx: NonNull<c_void>,
    threads: c_int,
    language: CString,
}

// SAFETY: the context is used by one thread at a time, since every
// function that takes it takes the engine by `&mut self` or by value,
// and whisper.cpp keeps nothing of a context in the thread that made
// it.
unsafe impl Send for Whisper {}

impl Whisper {
    /// The model of the file `model`, loaded.
    pub fn load(model: &Path, options: &Options) -> Result<Whisper> {
        let name = model.display();
        // a file that is not there is said as that, and not as a
        // model that cannot be loaded
        std::fs::File::open(model).map_err(|e| Error::io(format!("cannot open {name}"), e))?;
        let text = |t: &str, what: &str| {
            CString::new(t).map_err(|_| Error::Usage(format!("{what} has a byte that is zero")))
        };
        let path = text(&model.to_string_lossy(), "the name of the model of speech")?;
        let language = text(
            options.language.as_deref().unwrap_or("auto"),
            "the language",
        )?;
        let threads = match options.threads {
            0 => std::thread::available_parallelism().map_or(1, |n| n.get()),
            n => n,
        };
        // SAFETY: `path` is a text that ends with a zero and lives
        // until the call returns; whisper.cpp copies what it keeps.
        let ctx = unsafe { aildb_whisper_open(path.as_ptr(), c_int::from(!options.processor)) };
        let ctx = NonNull::new(ctx).ok_or_else(|| {
            Error::Embedding(format!("{name} cannot be loaded as a model of whisper.cpp"))
        })?;
        Ok(Whisper {
            ctx,
            threads: c_int::try_from(threads).unwrap_or(c_int::MAX),
            language,
        })
    }

    /// Whether the model was trained on more languages than English.
    pub fn multilingual(&self) -> bool {
        // SAFETY: the context is one that `aildb_whisper_open` gave
        // and that is not closed before `self` is dropped.
        unsafe { aildb_whisper_multilingual(self.ctx.as_ptr()) != 0 }
    }
}

impl Drop for Whisper {
    fn drop(&mut self) {
        // SAFETY: the context is closed once, here, and no pointer
        // into it outlives a call of `transcribe`.
        unsafe { aildb_whisper_close(self.ctx.as_ptr()) }
    }
}

/// Whether a passage is words: whisper.cpp writes what it hears that
/// is no speech between brackets or parentheses, as `[BLANK_AUDIO]`
/// and `(music)`, also where it was told not to.
fn spoken(text: &str) -> bool {
    let whole = |open: char, close: char| text.starts_with(open) && text.ends_with(close);
    !text.is_empty() && !whole('[', ']') && !whole('(', ')')
}

impl Transcriber for Whisper {
    fn transcribe(&mut self, samples: &[f32]) -> Result<Vec<Segment>> {
        let n = c_int::try_from(samples.len()).map_err(|_| {
            Error::Embedding(format!(
                "{} samples are more than whisper.cpp takes at once",
                samples.len()
            ))
        })?;
        // less than a tenth of a second is refused by whisper.cpp,
        // and has no word
        if samples.len() < RATE as usize / 10 {
            return Ok(Vec::new());
        }
        let ctx = self.ctx.as_ptr();
        // SAFETY: `samples` has `n` elements and `language` ends with
        // a zero; both live until the call returns, and the context
        // is the one that was opened.
        let ran = unsafe {
            aildb_whisper_run(
                ctx,
                samples.as_ptr(),
                n,
                self.threads,
                self.language.as_ptr(),
            )
        };
        if ran != 0 {
            return Err(Error::Embedding(format!(
                "whisper.cpp could not transcribe {n} samples: it returned {ran}"
            )));
        }
        // SAFETY: the context has the segments of the run that just
        // returned, and `i` is below their number.
        let count = unsafe { aildb_whisper_segments(ctx) };
        let mut out = Vec::new();
        for i in 0..count {
            // SAFETY: as above; the text is of the context and is
            // copied before the next call that changes it.
            let (text, start, end) = unsafe {
                let text = aildb_whisper_text(ctx, i);
                if text.is_null() {
                    continue;
                }
                (
                    CStr::from_ptr(text).to_string_lossy().trim().to_string(),
                    aildb_whisper_start(ctx, i),
                    aildb_whisper_end(ctx, i),
                )
            };
            if !spoken(&text) {
                continue;
            }
            // hundredths of a second, never below zero and never an
            // end before its start
            let start_ms = u64::try_from(start).unwrap_or(0) * 10;
            let end_ms = (u64::try_from(end).unwrap_or(0) * 10).max(start_ms);
            out.push(Segment {
                start_ms,
                end_ms,
                text,
            });
        }
        Ok(out)
    }
}
