//! The identity of a record.
//!
//! Pattern: Value Object - a text the store made, never chosen by a caller.

use std::fmt;

/// The identity of a record.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecordId(String);

impl RecordId {
    /// The id the store made (`n` is its own counter).
    pub(crate) fn made(n: u64) -> Self {
        Self(format!("record-{n}"))
    }

    /// An id read from outside (a command argument); whether a record of that id exists is the store's answer.
    #[must_use]
    pub fn read(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The id as text, for the wire only.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RecordId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
