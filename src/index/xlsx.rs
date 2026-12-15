//! A workbook of Excel read for its cells and cut into chunks of rows
//! (`docs/index.md`, "A workbook of Excel").

use std::io::Cursor;

use calamine::{DataRef, Reader, SheetType, Xlsx};

use super::chunk::{Chunk, Limits};
use super::extract::Place;

/// A row of a sheet that has a cell with something in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Its number in the sheet, from 1, as Excel shows it.
    pub number: u32,
    /// Its cells that have something in them, each with its column,
    /// from 0, in the order of the columns.
    pub cells: Vec<(u32, String)>,
}

/// A sheet of a workbook: the rows that are not empty, in their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub name: String,
    pub rows: Vec<Row>,
}

impl Sheet {
    /// The first and the last column that a row of the sheet has a
    /// cell in, from 0; nothing for a sheet without rows.
    pub fn columns(&self) -> Option<(u32, u32)> {
        let cells = || self.rows.iter().flat_map(|r| r.cells.iter().map(|c| c.0));
        Some((cells().min()?, cells().max()?))
    }
}

/// What a cell says, as a text: a number as Excel keeps it, a date as
/// `2026-12-15` and with its time, `2026-12-15 08:30:00`, where it
/// has one, and nothing for a cell that is empty.
fn said(value: &DataRef) -> String {
    match value {
        DataRef::Empty => String::new(),
        DataRef::String(s) => s.trim().to_string(),
        DataRef::SharedString(s) => s.trim().to_string(),
        DataRef::DateTime(d) if d.is_datetime() => {
            let (year, month, day, hour, minute, second, _) = d.to_ymd_hms_milli();
            let date = format!("{year:04}-{month:02}-{day:02}");
            match (hour, minute, second) {
                (0, 0, 0) => date,
                _ => format!("{date} {hour:02}:{minute:02}:{second:02}"),
            }
        }
        DataRef::DateTime(d) => d.as_f64().to_string(),
        DataRef::Int(n) => n.to_string(),
        DataRef::Float(n) => n.to_string(),
        DataRef::Bool(b) => b.to_string(),
        DataRef::DateTimeIso(t) | DataRef::DurationIso(t) => t.trim().to_string(),
        DataRef::Error(e) => e.to_string(),
    }
}

/// The sheets of a workbook with their rows, or nothing for bytes
/// that cannot be read as a workbook, one of which a sheet cannot be
/// read among them. The cells are read as they come in the file, and
/// no sheet is held as a rectangle of its cells: a sheet with a cell
/// far from the others is no more than its cells.
pub fn sheets(bytes: &[u8]) -> Option<Vec<Sheet>> {
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).ok()?;
    let names: Vec<String> = book
        .sheets_metadata()
        .iter()
        .filter(|s| s.typ == SheetType::WorkSheet)
        .map(|s| s.name.clone())
        .collect();
    let mut out = Vec::with_capacity(names.len());
    for name in names {
        let mut cells = book.worksheet_cells_reader(&name).ok()?;
        let mut rows: Vec<Row> = Vec::new();
        while let Some(cell) = cells.next_cell().ok()? {
            let text = said(cell.get_value());
            if text.is_empty() {
                continue;
            }
            let (row, column) = cell.get_position();
            let number = row.checked_add(1)?;
            match rows.last_mut() {
                Some(last) if last.number == number => last.cells.push((column, text)),
                _ => rows.push(Row {
                    number,
                    cells: vec![(column, text)],
                }),
            }
        }
        // a file may have its rows and its cells in another order
        // than that of the sheet
        rows.sort_by_key(|r| r.number);
        let mut joined: Vec<Row> = Vec::with_capacity(rows.len());
        for mut row in rows {
            match joined.last_mut() {
                Some(last) if last.number == row.number => last.cells.append(&mut row.cells),
                _ => joined.push(row),
            }
        }
        for row in &mut joined {
            row.cells.sort_by_key(|c| c.0);
        }
        out.push(Sheet { name, rows: joined });
    }
    Some(out)
}

/// What is between two cells of a row in the text of a chunk.
const BETWEEN: &str = " | ";

/// A row as a line of text: its cells from the column `first` of the
/// sheet to the last it has, with nothing for one that is empty, so
/// that a cell is under the heading of its column.
fn line(row: &Row, first: u32) -> String {
    let mut out = String::new();
    let mut next = first;
    for (column, text) in &row.cells {
        while next < *column {
            out.push_str(BETWEEN);
            next += 1;
        }
        // a cell of several lines is one line of the chunk
        for (i, part) in text
            .split(['\n', '\r'])
            .filter(|p| !p.is_empty())
            .enumerate()
        {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(part);
        }
    }
    out
}

/// The name of a column as Excel writes it: `A` for 0, `Z` for 25,
/// `AA` for 26.
pub fn column_name(mut column: u32) -> String {
    let mut letters = Vec::new();
    loop {
        letters.push(b'A' + (column % 26) as u8);
        if column < 26 {
            break;
        }
        column = column / 26 - 1;
    }
    letters.reverse();
    // the letters are of ASCII
    String::from_utf8(letters).unwrap_or_default()
}

/// The range of the cells of these columns, from 0, and these rows,
/// from 1, as Excel writes it: `A2:F40`.
pub fn range(columns: (u32, u32), rows: (u32, u32)) -> String {
    format!(
        "{}{}:{}{}",
        column_name(columns.0),
        rows.0,
        column_name(columns.1),
        rows.1
    )
}

/// The longest beginning of `text` of at most `bytes` bytes that ends
/// at a character, and of one character at least.
fn piece(text: &str, bytes: usize) -> &str {
    let mut end = bytes.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    if end == 0 {
        end = text.chars().next().map_or(0, char::len_utf8);
    }
    &text[..end]
}

/// The chunks of the sheets of a workbook, each with its place. A
/// chunk is rows of one sheet that follow one another, at most
/// `limits.lines` of them and `limits.bytes` bytes with what it
/// begins with: the name of the sheet on a line and, on the next,
/// the first row of the sheet, the headings of its columns, which
/// every chunk of the sheet repeats. The headings are left out where
/// the two lines would be more than half of the bytes of a chunk, and
/// the name too where it alone would be. A row of more bytes than a
/// chunk has left is cut into pieces at characters, each a chunk of
/// that one row. `start` and `end` of a chunk are the numbers of its
/// first and its last row.
pub fn cut(sheets: &[Sheet], limits: Limits) -> (Vec<Chunk>, Vec<Place>) {
    let mut chunks = Vec::new();
    let mut places = Vec::new();
    for sheet in sheets {
        let Some(columns) = sheet.columns() else {
            continue;
        };
        let name = line(
            &Row {
                number: 0,
                cells: vec![(0, sheet.name.clone())],
            },
            0,
        );
        let headings = line(&sheet.rows[0], columns.0);
        let half = limits.bytes / 2;
        let (begins, headed) = if name.len() + 1 + headings.len() < half {
            (format!("{name}\n{headings}\n"), true)
        } else if name.len() < half {
            (format!("{name}\n"), false)
        } else {
            (String::new(), false)
        };
        let room = limits.bytes - begins.len();
        let mut push = |text: String, rows: (u32, u32)| {
            chunks.push(Chunk {
                start: rows.0 as usize,
                end: rows.1 as usize,
                text,
            });
            places.push(Place::Cells {
                sheet: sheet.name.clone(),
                cells: range(columns, rows),
            });
        };
        // the rows of the chunk that is being made, and its text
        // after what it begins with
        let mut rows: Option<(u32, u32)> = None;
        let mut text = String::new();
        let mut count = 0;
        // the first row is in what the first chunk begins with, where
        // the headings are repeated
        let first = sheet.rows[0].number;
        if headed {
            rows = Some((first, first));
        }
        for row in &sheet.rows[usize::from(headed)..] {
            let said = line(row, columns.0);
            if count == limits.lines || text.len() + said.len() + 1 > room {
                if let Some(of) = rows.take() {
                    push(format!("{begins}{text}"), of);
                }
                text.clear();
                count = 0;
            }
            if said.len() + 1 > room {
                // the row alone is more than a chunk: what was begun
                // with the headings alone is of the first row
                if let Some(of) = rows.take() {
                    push(format!("{begins}{text}"), of);
                    text.clear();
                    count = 0;
                }
                let mut rest = said.as_str();
                while !rest.is_empty() {
                    let part = piece(rest, room.saturating_sub(1).max(1));
                    push(format!("{begins}{part}\n"), (row.number, row.number));
                    rest = &rest[part.len()..];
                }
                continue;
            }
            text.push_str(&said);
            text.push('\n');
            count += 1;
            rows = Some((rows.map_or(row.number, |r| r.0), row.number));
        }
        if let Some(of) = rows {
            push(format!("{begins}{text}"), of);
        }
    }
    (chunks, places)
}
