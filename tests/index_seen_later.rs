//! An index with a model of images that an executable without the
//! decoders of video wrote, read by one that has them: the videos
//! it has are read for their scenes, though no byte of them is
//! another, what is said in them is not heard again, and no other
//! file is read. The test says that the first run decodes no
//! video, by a point that is of the whole process, so it is alone
//! in its file, which is compiled with the features `video`,
//! `fake-embedder` and `failpoints`.
#![cfg(all(feature = "video", feature = "fake-embedder", feature = "failpoints"))]

use std::path::{Path, PathBuf};

use aildb::index::state::Rules;
use aildb::index::{Options, run};
use aildb::store::Index;

fn kept(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/media")
        .join(name)
}

/// The names of the records, and the readers the list names.
fn index(dir: &Path) -> (Vec<String>, Vec<String>) {
    let index = Index::open(&dir.join(".aildb")).unwrap();
    index.verify().unwrap();
    let mut out = Vec::new();
    for s in index.segments() {
        let records = index.records(s).unwrap();
        for i in 0..records.len() {
            if !s.is_removed(i as u64) {
                out.push(records.get(i).unwrap().name.to_string());
            }
        }
    }
    out.sort();
    let rules = Rules::decode(&index.root().sections["manifest"]).unwrap();
    (out, rules.readers.into_keys().collect())
}

fn directory(top: &Path, name: &str) -> PathBuf {
    let dir = top.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["scenes.mp4", "silent.mov", "words.mp3"] {
        std::fs::copy(kept(name), dir.join(name)).unwrap();
    }
    std::fs::write(dir.join("a.txt"), b"a giraffe is tall\n").unwrap();
    dir
}

#[test]
fn the_videos_of_an_index_that_was_written_without_the_decoders() {
    let top = tempfile::tempdir().unwrap();
    let heard = directory(top.path(), "heard");
    let unheard = directory(top.path(), "unheard");
    let both = Options {
        model: Some("fake-images:512".into()),
        speech_model: Some("fake-speech:".into()),
        ..Default::default()
    };
    let images = Options {
        speech_model: Some(String::new()),
        ..both.clone()
    };

    // as an executable without the decoders: what is said, and no
    // scene
    aildb::hook::fail(Some("no-video"));
    let first = run(&heard, &both, &mut |_| {}).unwrap();
    let alone = run(&unheard, &images, &mut |_| {}).unwrap();
    aildb::hook::fail(None);
    let spoken = [
        "a.txt:1-1",
        "scenes.mp4:speech:1000-2100",
        "words.mp3:speech:1000-2000",
    ];
    let (names, readers) = index(&heard);
    assert_eq!(names, spoken);
    assert!(!readers.contains(&"visual".to_string()), "{readers:?}");
    assert_eq!((first.records, first.passed_over), (3, 1));
    assert_eq!((alone.records, alone.speech_skipped), (1, 3));

    // with them, and no file changed: the two videos are read for
    // their scenes, nothing is heard, and the text and the
    // recording are not read
    let second = run(&heard, &both, &mut |_| {}).unwrap();
    assert_eq!(
        (second.changed, second.unchanged, second.added),
        (2, 2, 0),
        "{second:?}"
    );
    assert_eq!((second.embedded, second.transcribed_ms), (6, 0));
    assert_eq!((second.records, second.passed_over), (9, 0));
    let (names, readers) = index(&heard);
    assert_eq!(
        names,
        [
            "a.txt:1-1",
            "scenes.mp4:speech:1000-2100",
            "scenes.mp4:visual:0-2000",
            "scenes.mp4:visual:2000-4000",
            "scenes.mp4:visual:4000-6000",
            "silent.mov:visual:0-2000",
            "silent.mov:visual:2000-4000",
            "silent.mov:visual:4000-6000",
            "words.mp3:speech:1000-2000",
        ]
    );
    assert!(readers.contains(&"visual".to_string()));
    assert_eq!(second.originals, 4);

    // and a third run finds the index as the directory is
    let third = run(&heard, &both, &mut |_| {}).unwrap();
    assert_eq!((third.unchanged, third.changed, third.embedded), (4, 0, 0));
    assert_eq!(third.records, 9);

    // an index that hears nothing has read no byte of its videos
    // but the first: they are read for their scenes all the same
    let seen = run(&unheard, &images, &mut |_| {}).unwrap();
    assert_eq!((seen.records, seen.embedded, seen.unchanged), (7, 6, 2));
    assert_eq!(seen.speech_skipped, 3);

    // without the decoders again, the scenes stay, and the list no
    // longer names their reader; with them, the scenes are read
    // again and are the same, once
    aildb::hook::fail(Some("no-video"));
    let without = run(&heard, &both, &mut |_| {}).unwrap();
    aildb::hook::fail(None);
    assert_eq!((without.records, without.embedded), (9, 0));
    let fourth = run(&heard, &both, &mut |_| {}).unwrap();
    assert_eq!((fourth.records, fourth.embedded), (9, 6));
    assert_eq!(fourth.transcribed_ms, 0);
    assert_eq!(index(&heard).0, names);
}
