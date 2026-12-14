//! A file written again without what its root no longer names.

use std::collections::BTreeSet;
use std::path::Path;

use super::reader::Index;
use super::writer::{Items, Ordered, Part, Parts, Runs, Sink, Writer, beside, lock};
use crate::error::Result;
use crate::format::record::{encode_keys, keys_of, rekey};
use crate::format::root::Root;
use crate::format::rows::Rows;
use crate::format::segment::PartKind;
use crate::search::groups::{arrange, default_count};

/// What a compaction did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Compacted {
    pub records: u64,
    pub bytes_before: u64,
    pub bytes_after: u64,
}

/// The index at `path` written as a new file of one segment, with the
/// records that were not taken out in the order they had and the
/// sections as they were, and put in the place of the old file. The
/// old file is checked whole first, as `check` checks it.
///
/// Nothing of a record is copied into memory: the vectors, the names,
/// the fields and the data are read where the old file is mapped as
/// the new one is written. With groups two numbers for each record
/// are kept in files beside the index while it is written
/// (`search::groups::arrange`).
pub fn compact(path: &Path) -> Result<Compacted> {
    compact_as(path, None)
}

/// `compact`, with the new segment in groups if `groups` says so, and
/// as the index was if it says nothing.
pub fn compact_as(path: &Path, groups: Option<bool>) -> Result<Compacted> {
    // with no root named, the index is never another
    written(path, groups, None).map(|c| c.unwrap_or_default())
}

/// `compact_as` of the index whose root is `root`, and nothing if the
/// file at `path` has another root by the time the lock is held: a
/// writer that let go of the index to have it compacted writes again
/// what it published, and not what another writer published after it.
pub fn compact_of(path: &Path, groups: Option<bool>, root: &Root) -> Result<Option<Compacted>> {
    written(path, groups, Some(root))
}

fn written(path: &Path, groups: Option<bool>, root: Option<&Root>) -> Result<Option<Compacted>> {
    // a file that cannot be opened is said before a lock is made for it
    drop(Index::open(path)?);
    crate::hook::stop("compaction-begins");
    // the lock before the index is read: what is read is then what is
    // written again, and the files beside the index are this writer's
    // alone
    let held = lock(path)?;
    let index = Index::open(path)?;
    if root.is_some_and(|r| r != index.root()) {
        return Ok(None);
    }
    index.verify()?;
    let bytes_before = index.end() + index.tail();
    let width = index.header().dimension as usize * 4;
    let keeps_data = index.segments().iter().any(|s| s.head.part_is_there_data());
    let integers = index
        .segments()
        .iter()
        .any(|s| s.head.part(PartKind::Integers).is_some());

    // the runs of records that are kept, each of one segment: the
    // segment, its first record and how many, and the row of the new
    // order its first record has without groups
    let mut records = Vec::with_capacity(index.segments().len());
    let mut data = Vec::with_capacity(index.segments().len());
    let mut vectors: Vec<&[u8]> = Vec::new();
    let mut runs: Vec<(usize, usize, usize)> = Vec::new();
    let mut starts: Vec<usize> = Vec::new();
    let mut n = 0usize;
    for (k, s) in index.segments().iter().enumerate() {
        let v = index.vectors(s);
        records.push(index.records(s)?);
        data.push(index.data(s)?);
        for (first, count) in s.live_ranges() {
            let (first, count) = (first as usize, count as usize);
            vectors.push(&v[first * width..(first + count) * width]);
            runs.push((k, first, count));
            starts.push(n);
            n += count;
        }
    }

    // the keys of the new segment are those the records that are kept
    // use; a record of a segment that had other keys has the numbers
    // of its keys written again
    let mut used: Vec<Vec<bool>> = records
        .iter()
        .map(|r| vec![false; r.keys().len()])
        .collect();
    for &(k, first, count) in &runs {
        for i in first..first + count {
            keys_of(records[k].bytes(i)?, &mut |_, key| {
                if let Some(u) = used[k].get_mut(key as usize) {
                    *u = true;
                }
            })?;
        }
    }
    let keys: BTreeSet<&str> = records
        .iter()
        .zip(&used)
        .flat_map(|(r, u)| r.keys().iter().zip(u).filter(|(_, u)| **u).map(|(k, _)| *k))
        .collect();
    let keys: Vec<&str> = keys.into_iter().collect();
    let before = encode_keys(&keys)?;
    let places: Vec<Option<Vec<u16>>> = records
        .iter()
        .zip(&used)
        .map(|(r, u)| {
            // every key that is used is among `keys`
            let places: Vec<u16> = r
                .keys()
                .iter()
                .map(|k| keys.binary_search(k).unwrap_or(0) as u16)
                .collect();
            let same = places
                .iter()
                .enumerate()
                .all(|(k, p)| !u[k] || *p as usize == k);
            (!same).then_some(places)
        })
        .collect();

    // an index that had groups has them again, for the records that
    // are left
    let grouped = groups.unwrap_or_else(|| {
        index
            .segments()
            .iter()
            .any(|s| s.head.part(PartKind::Groups).is_some())
    });
    let rows = Rows::new(width, &vectors);
    let arranged = match grouped && n > 0 {
        true => Some(arrange(
            &rows,
            index.header().dimension as usize,
            default_count(n),
            index.header().measure,
            Some(&beside(path, ".tmp")),
        )?),
        false => None,
    };

    // the records in the order they are written: `f` is given the
    // segment of each and its place there
    let each = |f: &mut dyn FnMut(usize, usize) -> Result<()>| -> Result<()> {
        match &arranged {
            None => {
                for &(k, first, count) in &runs {
                    for i in first..first + count {
                        f(k, i)?;
                    }
                }
            }
            Some(a) => {
                for row in a.order.iter() {
                    let run = starts.partition_point(|&s| s <= row as usize) - 1;
                    let (k, first, _) = runs[run];
                    f(k, first + row as usize - starts[run])?;
                }
            }
        }
        Ok(())
    };
    let each_fields = |to: &mut Sink| {
        let mut again = Vec::new();
        each(&mut |k, i| {
            let bytes = records[k].bytes(i)?;
            match &places[k] {
                None => to(bytes),
                Some(places) => {
                    again.clear();
                    rekey(bytes, places, &mut again)?;
                    to(&again)
                }
            }
        })
    };
    let each_data = |to: &mut Sink| {
        each(&mut |k, i| match &data[k] {
            Some(d) => to(d.get(i)?),
            None => to(&[]),
        })
    };
    let fields = Items {
        before: &before,
        each: &each_fields,
    };
    let blobs = Items {
        before: &[],
        each: &each_data,
    };
    let as_they_are = Runs(&vectors);
    let in_groups = arranged.as_ref().map(|a| Ordered {
        rows: &rows,
        order: &a.order,
    });

    let mut writer = Writer::create_held(path, index.header(), held)?;
    *writer.sections() = index.root().sections.clone();
    if n > 0 {
        writer.add_parts(&Parts {
            records: n as u64,
            vectors: match &in_groups {
                Some(o) => o,
                None => &as_they_are,
            },
            fields: &fields,
            data: keeps_data.then_some(&blobs as &dyn Part),
            integers,
            groups: arranged.as_ref().map(|a| &a.part[..]),
        })?;
    }
    let bytes_after = writer.publish()?;
    drop(writer);
    Ok(Some(Compacted {
        records: n as u64,
        bytes_before,
        bytes_after,
    }))
}
