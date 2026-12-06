//! Vectors that are in several runs of bytes, read as one sequence of
//! rows: the vectors of a file that is mapped are compacted and
//! arranged in groups where they are, with no copy of them in memory.

/// Rows of `width` bytes in runs that follow each other.
pub struct Rows<'a> {
    runs: Vec<&'a [u8]>,
    /// The number of the first row of each run.
    starts: Vec<usize>,
    width: usize,
    len: usize,
}

impl<'a> Rows<'a> {
    /// The rows of `runs`, each of which is whole rows; what a run has
    /// after its last whole row is no row.
    pub fn new(width: usize, runs: &[&'a [u8]]) -> Rows<'a> {
        let width = width.max(1);
        let mut kept = Vec::with_capacity(runs.len());
        let mut starts = Vec::with_capacity(runs.len());
        let mut len = 0;
        for run in runs {
            let rows = run.len() / width;
            if rows > 0 {
                kept.push(&run[..rows * width]);
                starts.push(len);
                len += rows;
            }
        }
        Rows {
            runs: kept,
            starts,
            width,
            len,
        }
    }

    /// The rows of one run.
    pub fn whole(width: usize, bytes: &'a [u8]) -> Rows<'a> {
        Rows::new(width, &[bytes])
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn width(&self) -> usize {
        self.width
    }

    /// The row `i`, which is below `len`.
    pub fn row(&self, i: usize) -> &'a [u8] {
        let k = match self.runs.len() {
            1 => 0,
            _ => self.starts.partition_point(|&s| s <= i) - 1,
        };
        let at = (i - self.starts[k]) * self.width;
        &self.runs[k][at..at + self.width]
    }
}
