//! A filter of a search: a test of one field of a record
//! (`docs/usage.md`, "Filters").

use std::cmp::Ordering;

use crate::error::{Error, Result};
use crate::format::record::{RecordRef, ValueRef};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Equal,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Prefix,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Number {
    Integer(i64),
    Real(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    key: String,
    op: Op,
    text: String,
    number: Option<Number>,
}

/// An integer against a real number, with no rounding of either.
fn compare(i: i64, x: f64) -> Ordering {
    // 2^63, which is a binary64 and one more than the greatest integer
    // of 64 bits; the least one is its negative
    const EDGE: f64 = 9_223_372_036_854_775_808.0;
    let floor = x.floor();
    if floor < -EDGE {
        return Ordering::Greater;
    }
    if floor >= EDGE {
        return Ordering::Less;
    }
    // between those bounds the floor is a whole number that 64 bits
    // hold, and the conversion changes it not
    let whole = floor as i64;
    i.cmp(&whole).then(if x > floor {
        Ordering::Less
    } else {
        Ordering::Equal
    })
}

impl Filter {
    /// The filter that `text` writes: a key, one of `=`, `<`, `<=`,
    /// `>`, `>=` and `^=`, and a value.
    pub fn parse(text: &str) -> Result<Filter> {
        let bad = |why: &str| Error::Usage(format!("the filter {text:?} {why}"));
        let at = text
            .find(['=', '<', '>', '^'])
            .ok_or_else(|| bad("has none of =, <, <=, >, >= and ^="))?;
        let rest = &text[at..];
        let (op, len) = if rest.starts_with("^=") {
            (Op::Prefix, 2)
        } else if rest.starts_with("<=") {
            (Op::LessOrEqual, 2)
        } else if rest.starts_with(">=") {
            (Op::GreaterOrEqual, 2)
        } else if rest.starts_with('=') {
            (Op::Equal, 1)
        } else if rest.starts_with('<') {
            (Op::Less, 1)
        } else if rest.starts_with('>') {
            (Op::Greater, 1)
        } else {
            return Err(bad("has none of =, <, <=, >, >= and ^="));
        };
        let key = &text[..at];
        if key.is_empty() {
            return Err(bad("has no key"));
        }
        let value = &rest[len..];
        let number = match value.parse::<i64>() {
            Ok(i) => Some(Number::Integer(i)),
            Err(_) => value
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite())
                .map(Number::Real),
        };
        let compares = matches!(
            op,
            Op::Less | Op::LessOrEqual | Op::Greater | Op::GreaterOrEqual
        );
        if compares && number.is_none() {
            return Err(bad("compares with what is not a number"));
        }
        Ok(Filter {
            key: key.to_string(),
            op,
            text: value.to_string(),
            number,
        })
    }

    /// How the number of a field stands to the number of the filter,
    /// if the field is a number and the filter has one.
    fn order(&self, value: ValueRef) -> Option<Ordering> {
        match (value, self.number?) {
            (ValueRef::Integer(a), Number::Integer(b)) => Some(a.cmp(&b)),
            (ValueRef::Integer(a), Number::Real(b)) => Some(compare(a, b)),
            (ValueRef::Real(a), Number::Integer(b)) => Some(compare(b, a).reverse()),
            (ValueRef::Real(a), Number::Real(b)) => a.partial_cmp(&b),
            (ValueRef::Text(_), _) => None,
        }
    }

    /// Whether the record passes. One without the key does not.
    pub fn matches(&self, record: &RecordRef) -> bool {
        let Some(value) = record.field(&self.key) else {
            return false;
        };
        match (self.op, value) {
            (Op::Equal, ValueRef::Text(t)) => t == self.text,
            (Op::Prefix, ValueRef::Text(t)) => t.starts_with(&self.text),
            (Op::Prefix, _) => false,
            (op, value) => match (op, self.order(value)) {
                (_, None) => false,
                (Op::Equal, Some(o)) => o == Ordering::Equal,
                (Op::Less, Some(o)) => o == Ordering::Less,
                (Op::LessOrEqual, Some(o)) => o != Ordering::Greater,
                (Op::Greater, Some(o)) => o == Ordering::Greater,
                (Op::GreaterOrEqual, Some(o)) => o != Ordering::Less,
                (Op::Prefix, Some(_)) => false,
            },
        }
    }
}
