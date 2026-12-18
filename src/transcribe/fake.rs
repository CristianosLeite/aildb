//! An engine of speech for the tests, which needs no model file: a
//! tone is a word, by its pitch, and silence is a pause, so that a
//! test writes samples in which known words are said at known times.
//! It is compiled only with the feature `fake-embedder`, which the
//! executable that is distributed has not.

use super::{RATE, Segment, Transcriber};
use crate::error::Result;

/// What the name of its model begins with: `fake-speech:`.
pub const NAME: &str = "fake-speech:";

/// The words: a tone of `(i + 1) * 100` Hz is the word `i`.
pub const WORDS: [&str; 24] = [
    "river", "copper", "lantern", "harbour", "winter", "orchard", "signal", "marble", "saddle",
    "thunder", "garden", "ledger", "candle", "window", "anchor", "meadow", "pepper", "ribbon",
    "silver", "tunnel", "violet", "walnut", "yellow", "zephyr",
];

/// A tenth of a second, in which a tone is heard or not.
const WINDOW: usize = RATE as usize / 10;
/// The windows of silence that end a passage: 300 ms.
const PAUSE: usize = 3;
/// Below this a window is silence: the root of the mean square.
const QUIET: f32 = 0.01;

pub struct Fake;

/// The word of a window, or nothing for silence: by how often its
/// samples change their sign, which a tone of `f` Hz does `2 f` times
/// a second.
fn word(window: &[f32]) -> Option<usize> {
    let power: f32 = window.iter().map(|s| s * s).sum::<f32>() / window.len() as f32;
    if power.sqrt() < QUIET {
        return None;
    }
    let crossings = window
        .windows(2)
        .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
        .count();
    // 20 crossings of a window for each 100 Hz
    let tone = (crossings as f32 / 20.0).round() as usize;
    (1..=WORDS.len()).contains(&tone).then(|| tone - 1)
}

impl Transcriber for Fake {
    /// A passage is the words of the tones that follow one another
    /// without a pause of 300 ms, each tone once however long it is,
    /// with a full stop after them. Its time is that of its windows,
    /// so it begins and ends at a tenth of a second.
    fn transcribe(&mut self, samples: &[f32]) -> Result<Vec<Segment>> {
        let mut out = Vec::new();
        // the passage that is heard: its first window, the window
        // after its last tone, its words and its last tone
        let mut heard: Option<(usize, usize, Vec<usize>)> = None;
        let mut last = None;
        let mut close = |heard: &mut Option<(usize, usize, Vec<usize>)>| {
            if let Some((first, end, words)) = heard.take() {
                let text: Vec<&str> = words.iter().map(|w| WORDS[*w]).collect();
                out.push(Segment {
                    start_ms: first as u64 * 100,
                    end_ms: end as u64 * 100,
                    text: format!("{}.", text.join(" ")),
                });
            }
        };
        for (i, window) in samples.chunks(WINDOW).enumerate() {
            // what is left after the last whole window is not heard
            let tone = match window.len() == WINDOW {
                true => word(window),
                false => None,
            };
            match tone {
                Some(w) => {
                    let passage = heard.get_or_insert_with(|| (i, i, Vec::new()));
                    if last != Some(w) {
                        passage.2.push(w);
                    }
                    passage.1 = i + 1;
                    last = Some(w);
                }
                None => {
                    last = None;
                    if heard.as_ref().is_some_and(|h| i + 1 - h.1 >= PAUSE) {
                        close(&mut heard);
                    }
                }
            }
        }
        close(&mut heard);
        Ok(out)
    }
}
