//! The one writer of a file: it holds the lock, appends segments and
//! publishes them with a root (`docs/durability.md`).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use super::reader::Index;
use crate::error::{Error, Result};
use crate::format::bytes::pad8;
use crate::format::record::{Record, encode};
use crate::format::root::{Root, SegmentRef};
use crate::format::segment::{PartKind, SegmentHead};
use crate::format::{Header, MAX_RECORDS};

/// `path` with `suffix` after its last name.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}

/// The lock of the writers of `path`: the file `<path>.lock`, which is
/// made if it is not there and is left where it is. It is held until it
/// is dropped.
pub fn lock(path: &Path) -> Result<File> {
    let name = beside(path, ".lock");
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&name)
        .map_err(|e| Error::io(format!("cannot open {}", name.display()), e))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(Error::Busy(format!(
            "another process is writing {}",
            path.display()
        ))),
        Err(TryLockError::Error(e)) => Err(Error::io(format!("cannot lock {}", name.display()), e)),
    }
}

/// The records of a segment that is to be written.
pub struct NewSegment<'a> {
    /// The elements of the vectors, 4 bytes each, in the order of the
    /// records, as runs of bytes that follow each other; each run is
    /// whole vectors. A writer copies none of them.
    pub vectors: &'a [&'a [u8]],
    pub records: &'a [Record],
    /// The data of each record, if they are kept.
    pub data: Option<&'a [&'a [u8]]>,
    /// Whether the vectors are written as integers of 8 bits too.
    pub integers: bool,
    /// The groups part, if the records are in the order of groups
    /// (`search::groups::arrange`).
    pub groups: Option<&'a [u8]>,
}

/// Where the bytes of a part of a segment come from. A part is made
/// piece by piece, so that none is in memory whole beside what the
/// caller holds.
enum Source<'a> {
    /// The runs as they are.
    Runs(&'a [&'a [u8]]),
    /// The integers part of the vectors in the runs, with its scale.
    Integers(f32, &'a [&'a [u8]]),
    /// The data part of one run of bytes for each record.
    Blobs(&'a [&'a [u8]]),
}

impl Source<'_> {
    /// The bytes of the part given to `to`, in their order.
    fn feed(&self, to: &mut dyn FnMut(&[u8]) -> std::io::Result<()>) -> std::io::Result<()> {
        use crate::search::int8::{PIECE, head, steps};
        match self {
            Source::Runs(runs) => runs.iter().try_for_each(|r| to(r)),
            Source::Integers(scale, runs) => {
                to(&head(*scale))?;
                let mut some = Vec::with_capacity(PIECE / 4);
                for piece in runs.iter().flat_map(|r| r.chunks(PIECE)) {
                    some.clear();
                    steps(*scale, piece, &mut some);
                    to(&some)?;
                }
                Ok(())
            }
            Source::Blobs(items) => {
                // as `format::record::encode_blobs` writes them: where
                // each ends, and then the bytes
                let mut ends = Vec::with_capacity(PIECE);
                let mut end = 0u64;
                ends.extend_from_slice(&end.to_le_bytes());
                for item in items.iter() {
                    end += item.len() as u64;
                    ends.extend_from_slice(&end.to_le_bytes());
                    if ends.len() >= PIECE {
                        to(&ends)?;
                        ends.clear();
                    }
                }
                to(&ends)?;
                items.iter().try_for_each(|i| to(i))
            }
        }
    }
}

pub struct Writer {
    path: PathBuf,
    /// Where the bytes go: the file itself, or for a new file the one
    /// that takes its name when it is published.
    target: PathBuf,
    file: File,
    new: bool,
    header: Header,
    root: Root,
    end: u64,
    /// Whether a segment was written since the last sync.
    unsynced: bool,
    _lock: File,
}

impl Writer {
    /// A writer of a new file at `path`, which replaces what is there
    /// when it is published. Until then `path` is as it was.
    pub fn create(path: &Path, header: Header) -> Result<Writer> {
        let lock = lock(path)?;
        let target = beside(path, ".tmp");
        let mut file = File::create(&target)
            .map_err(|e| Error::io(format!("cannot create {}", target.display()), e))?;
        let bytes = header.encode();
        file.write_all(&bytes)
            .map_err(|e| Error::io(format!("cannot write {}", target.display()), e))?;
        Ok(Writer {
            path: path.to_path_buf(),
            target,
            file,
            new: true,
            header,
            root: Root::default(),
            end: bytes.len() as u64,
            unsynced: true,
            _lock: lock,
        })
    }

    /// A writer that appends to the file at `path`. What the file has
    /// after its root in use, which a writer that was interrupted left,
    /// is taken away.
    pub fn append(path: &Path) -> Result<Writer> {
        let lock = lock(path)?;
        let (header, root, end, tail) = {
            let index = Index::open(path)?;
            (
                index.header(),
                index.root().clone(),
                index.end(),
                index.tail(),
            )
        };
        let name = path.display();
        let mut file = OpenOptions::new()
            .write(true)
            .open(path)
            .map_err(|e| Error::io(format!("cannot open {name} to write"), e))?;
        if tail > 0 && file.set_len(end).is_err() {
            // Windows does not cut a file that a reader has mapped:
            // zeros, which are no block, are written in the place of
            // what is not cut
            file.seek(SeekFrom::Start(end))
                .and_then(|_| std::io::copy(&mut std::io::repeat(0).take(tail), &mut file))
                .and_then(|_| file.sync_data())
                .map_err(|e| Error::io(format!("cannot clear the end of {name}"), e))?;
        }
        file.seek(SeekFrom::Start(end))
            .map_err(|e| Error::io(format!("cannot write {name}"), e))?;
        Ok(Writer {
            path: path.to_path_buf(),
            target: path.to_path_buf(),
            file,
            new: false,
            header,
            root,
            end,
            unsynced: false,
            _lock: lock,
        })
    }

    pub fn header(&self) -> Header {
        self.header
    }

    /// The root as the next publication is to write it, but for its
    /// sequence.
    pub fn root(&self) -> &Root {
        &self.root
    }

    pub fn sections(&mut self) -> &mut BTreeMap<String, Vec<u8>> {
        &mut self.root.sections
    }

    fn write_error(&self, e: std::io::Error) -> Error {
        Error::io(format!("cannot write {}", self.target.display()), e)
    }

    /// A segment appended to the file. It is of the index once
    /// `publish` has written a root.
    pub fn add(&mut self, s: &NewSegment) -> Result<()> {
        let n = s.records.len() as u64;
        if n == 0 {
            return Err(Error::invalid("a segment of no records cannot be written"));
        }
        if self.root.live().saturating_add(n) > MAX_RECORDS {
            return Err(Error::invalid("an index has more than 2^40 records"));
        }
        let width = self.header.dimension as usize * 4;
        let bytes: u64 = s.vectors.iter().map(|r| r.len() as u64).sum();
        if bytes != n * width as u64 || s.vectors.iter().any(|r| r.len() % width != 0) {
            return Err(Error::invalid(format!(
                "{bytes} bytes of vectors are not {n} vectors of the dimension {}",
                self.header.dimension
            )));
        }
        if s.data.is_some_and(|d| d.len() as u64 != n) {
            return Err(Error::invalid(
                "the data are not one run of bytes for each record",
            ));
        }
        for r in s.records {
            r.validate()?;
        }
        let records = encode(s.records)?;
        let records = [&records[..]];
        let mut parts = vec![
            (PartKind::Vectors, Source::Runs(s.vectors)),
            (PartKind::Records, Source::Runs(&records)),
        ];
        if let Some(d) = s.data {
            parts.push((PartKind::Data, Source::Blobs(d)));
        }
        if s.integers {
            let scale = crate::search::int8::scale_of(s.vectors);
            parts.push((PartKind::Integers, Source::Integers(scale, s.vectors)));
        }
        let groups = s.groups.map(|g| [g]);
        if let Some(g) = &groups {
            crate::search::groups::Groups::open(g[0], n, self.header.dimension as usize)?;
            parts.push((PartKind::Groups, Source::Runs(g)));
        }
        // each part is made twice, once for its length and its sum,
        // which the head before the parts has, and once into the file:
        // nothing that was written is written over
        let mut sums: Vec<(PartKind, u64, u32)> = Vec::with_capacity(parts.len());
        for (kind, source) in &parts {
            let mut hasher = crc32fast::Hasher::new();
            let mut len = 0u64;
            let fed: std::io::Result<()> = source.feed(&mut |b| {
                hasher.update(b);
                len += b.len() as u64;
                Ok(())
            });
            fed.map_err(|e| self.write_error(e))?;
            sums.push((*kind, len, hasher.finalize()));
        }
        let (block, head) = SegmentHead::layout(n, &sums);
        let zeros = [0u8; 8];
        let write = || -> std::io::Result<()> {
            let mut out = BufWriter::with_capacity(1 << 20, &self.file);
            out.write_all(&block.encode())?;
            out.write_all(&head)?;
            for ((_, source), (_, len, _)) in parts.iter().zip(&sums) {
                source.feed(&mut |b| out.write_all(b))?;
                out.write_all(&zeros[..pad8(*len as usize) - *len as usize])?;
            }
            out.flush()
        };
        write().map_err(|e| self.write_error(e))?;
        self.root.segments.push(SegmentRef {
            offset: self.end,
            records: n,
            removed: Vec::new(),
        });
        self.end += 32 + block.body_len;
        self.unsynced = true;
        Ok(())
    }

    /// The records `first` to `first + count - 1` of the segment
    /// `segment` of the root taken out of the index, as of the next
    /// publication. A segment of which nothing is left then leaves the
    /// root.
    pub fn remove(&mut self, segment: usize, first: u64, count: u64) -> Result<()> {
        let s = self
            .root
            .segments
            .get_mut(segment)
            .ok_or_else(|| Error::invalid("a segment the index has not was named"))?;
        if count == 0 || first.checked_add(count).is_none_or(|e| e > s.records) {
            return Err(Error::invalid(
                "records that their segment has not were taken out",
            ));
        }
        let mut ranges = std::mem::take(&mut s.removed);
        ranges.push((first, count));
        ranges.sort_unstable();
        for (a, n) in ranges {
            match s.removed.last_mut() {
                // a range that touches the one before it is one with it
                Some(last) if a <= last.0 + last.1 => {
                    last.1 = last.1.max(a + n - last.0);
                }
                _ => s.removed.push((a, n)),
            }
        }
        Ok(())
    }

    /// What was added and taken out becomes the index, and the length
    /// of its file is returned. The writer can go on after it, and
    /// what it adds then is of the index at its next publication: the segments are
    /// synced, a root is written and synced, and a new file takes its
    /// name. `Error::Unconfirmed` says that the index is the new one
    /// and that the system did not confirm it is on the disk.
    pub fn publish(&mut self) -> Result<u64> {
        self.root.segments.retain(|s| s.live() > 0);
        self.root.sequence += 1;
        self.root.validate()?;
        if self.unsynced {
            self.file.sync_data().map_err(|e| self.write_error(e))?;
        }
        crate::hook::stop("segments-synced");
        let block = self.root.block();
        self.file
            .write_all(&block)
            .map_err(|e| self.write_error(e))?;
        self.end += block.len() as u64;
        self.unsynced = false;
        let len = self.end;
        crate::hook::stop("root-written");
        let synced = self.file.sync_all();
        if !self.new {
            return synced.map(|()| len).map_err(|e| {
                Error::Unconfirmed(format!("cannot sync {}", self.path.display()), e)
            });
        }
        // a new file that is not known to be on the disk is not given
        // the name: what was there stays
        synced.map_err(|e| self.write_error(e))?;
        crate::hook::stop("file-synced");
        std::fs::rename(&self.target, &self.path).map_err(|e| {
            Error::io(
                format!(
                    "cannot rename {} to {}",
                    self.target.display(),
                    self.path.display()
                ),
                e,
            )
        })?;
        // the file has its name: nothing is to be removed, and what
        // follows is appended to it
        self.new = false;
        self.target = self.path.clone();
        crate::hook::stop("renamed");
        sync_directory(&self.path).map(|()| len).map_err(|e| {
            Error::Unconfirmed(
                format!("cannot sync the directory of {}", self.path.display()),
                e,
            )
        })
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        // a new file that was not published is taken away; what an
        // append left is cut by the next writer
        if self.new {
            let _ = std::fs::remove_file(&self.target);
        }
    }
}

/// The directory of `path` synced, so that a rename in it is on the
/// disk. Windows has no such call, and the rename there is asked to be
/// written through by the system.
fn sync_directory(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        let dir = match path.parent() {
            Some(d) if !d.as_os_str().is_empty() => d,
            _ => Path::new("."),
        };
        File::open(dir)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}
