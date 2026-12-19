//! The scenes of a video: a frame is looked at every half second, a
//! scene ends where what is shown is another thing, and each scene
//! is given with its interval and one frame of it, as a picture of
//! PNG that a model of images embeds (`docs/media.md`).

use std::sync::atomic::{AtomicBool, Ordering};

use super::picture;
use super::video::{Picture, Video};
use crate::error::Result;

/// The time between two frames that are looked at.
pub const STEP_MS: u64 = 500;
/// A scene of this length ends where its picture is no longer the
/// one it began with, also without a cut.
pub const MOST_MS: u64 = 30_000;
/// The most points of a side of the picture that is given: a frame
/// of more is made smaller, its sides in their proportion.
pub const SIDE: usize = 768;
/// How far apart two frames that follow one another are across a
/// cut, how far a frame is from the first of its scene when the
/// scene has become another without one, and how near a frame is
/// to the first of a long scene when nothing has changed: of 0, the
/// same, to 1, nothing in common.
const CUT: f32 = 0.35;
const DRIFT: f32 = 0.5;
const SAME: f32 = 0.1;
/// The frame that is given of a scene is the first that is looked
/// at this long after its beginning, since a scene may begin within
/// a change; that of a shorter scene is its first.
const SETTLED_MS: u64 = 1000;

/// A scene of a video.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    /// From when it is shown and until when, which is not of it, in
    /// milliseconds of the playing.
    pub start_ms: u64,
    pub end_ms: u64,
    /// The time of the frame that is given of it.
    pub frame_ms: u64,
    /// That frame, a file of PNG.
    pub png: Vec<u8>,
}

const BINS: usize = 16;

/// What a frame looks like, for telling it from another: how many
/// of its values are in each sixteenth of their range, for the
/// brightness and the two planes of the colour, each as parts of
/// one.
type Look = [f32; BINS * 3];

fn look(picture: &Picture) -> Look {
    let mut out = [0f32; BINS * 3];
    for (n, plane) in [&picture.y, &picture.u, &picture.v].into_iter().enumerate() {
        if plane.is_empty() {
            continue;
        }
        let each = 1.0 / plane.len() as f32;
        for value in plane {
            out[n * BINS + usize::from(*value) * BINS / 256] += each;
        }
    }
    out
}

/// How far apart two frames are: half the sum of the differences of
/// their parts, the mean of the three planes.
fn apart(a: &Look, b: &Look) -> f32 {
    a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>() / 6.0
}

/// A picture as a file of PNG, with no side of more than `SIDE`
/// points: one of more is made smaller, each point the mean of
/// those it is made of.
pub fn png(frame: &Picture) -> Vec<u8> {
    let rgb = frame.rgb();
    let (width, height) = (frame.width, frame.height);
    let longer = width.max(height);
    if longer <= SIDE || width == 0 || height == 0 {
        return picture::written(width, height, &rgb);
    }
    let to = |side: usize| (side * SIDE / longer).max(1);
    let (w, h) = (to(width), to(height));
    let mut small = Vec::with_capacity(w * h * 3);
    for row in 0..h {
        let rows = row * height / h..((row + 1) * height / h).max(row * height / h + 1);
        for column in 0..w {
            let columns =
                column * width / w..((column + 1) * width / w).max(column * width / w + 1);
            let mut sums = [0u32; 3];
            for y in rows.clone() {
                for x in columns.clone() {
                    for (sum, value) in sums.iter_mut().zip(&rgb[(y * width + x) * 3..]) {
                        *sum += u32::from(*value);
                    }
                }
            }
            let count = (rows.len() * columns.len()) as u32;
            small.extend(sums.map(|sum| (sum / count) as u8));
        }
    }
    picture::written(w, h, &small)
}

/// A scene that has not ended.
struct Open {
    start_ms: u64,
    first: Look,
    last: Look,
    frame: Picture,
    settled: bool,
}

impl Open {
    fn new(frame: Picture, looks: Look) -> Open {
        Open {
            start_ms: frame.time_ms,
            first: looks,
            last: looks,
            frame,
            settled: false,
        }
    }

    fn ended(self, end_ms: u64) -> Scene {
        Scene {
            start_ms: self.start_ms,
            end_ms: end_ms.max(self.start_ms + 1),
            frame_ms: self.frame.time_ms,
            png: png(&self.frame),
        }
    }
}

/// The scenes of `video`, each given to `each` when it has ended,
/// which says whether to go on. A scene ends where a frame is far
/// from the one before it, a cut, or far from the first of the
/// scene, or after `MOST_MS` if the picture is no longer the one
/// the scene began with: a picture that stands still is one scene,
/// however long. Two frames are held, the one that is looked at
/// and the one that is given of the scene. `false` says that `each`
/// said to end, or `stop` did, which is asked at each frame.
pub fn scenes(
    video: &mut Video,
    stop: Option<&AtomicBool>,
    each: &mut dyn FnMut(Scene) -> Result<bool>,
) -> Result<bool> {
    let mut open: Option<Open> = None;
    let mut from = 0;
    loop {
        if stop.is_some_and(|s| s.load(Ordering::Relaxed)) {
            return Ok(false);
        }
        let Some(frame) = video.next(from) else {
            break;
        };
        from = frame.time_ms + STEP_MS;
        let looks = look(&frame);
        let Some(scene) = &mut open else {
            open = Some(Open::new(frame, looks));
            continue;
        };
        let since = frame.time_ms - scene.start_ms;
        let from_first = apart(&scene.first, &looks);
        if apart(&scene.last, &looks) > CUT
            || from_first > DRIFT
            || (since >= MOST_MS && from_first >= SAME)
        {
            let at = frame.time_ms;
            if let Some(ended) = open.replace(Open::new(frame, looks))
                && !each(ended.ended(at))?
            {
                return Ok(false);
            }
            continue;
        }
        scene.last = looks;
        if !scene.settled && since >= SETTLED_MS {
            scene.frame = frame;
            scene.settled = true;
        }
    }
    match open {
        Some(last) => each(last.ended(video.ends_ms())),
        None => Ok(true),
    }
}
