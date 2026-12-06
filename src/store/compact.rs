//! A file written again without what its root no longer names.

use std::path::Path;

use super::reader::Index;
use super::writer::{NewSegment, Writer};
use crate::error::Result;
use crate::format::record::Record;
use crate::format::rows::Rows;
use crate::format::segment::PartKind;
use crate::search::groups::{arrange, default_count, reorder};

/// What a compaction did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
/// The vectors and the data of the records are read where the old
/// file is mapped and are not copied into memory; the name and the
/// fields of every record that is kept are held while the new file is
/// written, and with groups a number for each record.
pub fn compact(path: &Path) -> Result<Compacted> {
    compact_as(path, None)
}

/// `compact`, with the new segment in groups if `groups` says so, and
/// as the index was if it says nothing.
pub fn compact_as(path: &Path, groups: Option<bool>) -> Result<Compacted> {
    let index = Index::open(path)?;
    index.verify()?;
    let bytes_before = index.end() + index.tail();
    let width = index.header().dimension as usize * 4;
    let keeps_data = index.segments().iter().any(|s| s.head.part_is_there_data());
    let integers = index
        .segments()
        .iter()
        .any(|s| s.head.part(PartKind::Integers).is_some());
    let mut vectors: Vec<&[u8]> = Vec::new();
    let mut records: Vec<Record> = Vec::new();
    let mut data: Vec<&[u8]> = Vec::new();
    for s in index.segments() {
        let v = index.vectors(s);
        let r = index.records(s)?;
        let d = index.data(s)?;
        for (first, count) in s.live_ranges() {
            let (first, count) = (first as usize, count as usize);
            vectors.push(&v[first * width..(first + count) * width]);
            for i in first..first + count {
                records.push(r.get(i)?.to_owned());
                data.push(match &d {
                    Some(d) => d.get(i)?,
                    None => &[],
                });
            }
        }
    }
    // an index that had groups has them again, for the records that
    // are left
    let grouped = groups.unwrap_or_else(|| {
        index
            .segments()
            .iter()
            .any(|s| s.head.part(PartKind::Groups).is_some())
    });
    let mut groups = None;
    if grouped && !records.is_empty() {
        let rows = Rows::new(width, &vectors);
        let arranged = arrange(
            &rows,
            index.header().dimension as usize,
            default_count(records.len()),
            index.header().measure,
        )?;
        vectors = arranged
            .order
            .iter()
            .map(|&i| rows.row(i as usize))
            .collect();
        records = reorder(records, &arranged.order);
        data = reorder(data, &arranged.order);
        groups = Some(arranged.part);
    }
    let mut writer = Writer::create(path, index.header())?;
    *writer.sections() = index.root().sections.clone();
    if !records.is_empty() {
        writer.add(&NewSegment {
            vectors: &vectors,
            records: &records,
            data: keeps_data.then_some(&data),
            integers,
            groups: groups.as_deref(),
        })?;
    }
    let bytes_after = writer.publish()?;
    drop(writer);
    Ok(Compacted {
        records: records.len() as u64,
        bytes_before,
        bytes_after,
    })
}
