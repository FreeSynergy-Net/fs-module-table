//! The changes feed of the store.
//!
//! Pattern: Event Log - every write appends one `Change`; a reader continues from the cursor it was given (what `ModuleRead::changes` needs).

use fs_kernel_types::{KindName, Revision, Utc};

use crate::RecordId;

/// A position in the log of changes: `START` before the first, then the number of the last change read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChangeCursor(u64);

impl ChangeCursor {
    /// Before the first change.
    pub const START: Self = Self(0);

    pub(crate) fn after(n: u64) -> Self {
        Self(n)
    }

    /// The number of the change, for the wire only.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }
}

/// What a change did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChangeKind {
    /// The record was added.
    Added,
    /// One field of the record was changed.
    Edited,
    /// The record was deleted.
    Deleted,
}

/// One entry of the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Its position: reading from this cursor returns the changes after it.
    pub at_cursor: ChangeCursor,
    /// The kind of the record.
    pub kind: KindName,
    /// The record.
    pub record: RecordId,
    /// What happened.
    pub what: ChangeKind,
    /// The revision the record has after the change (for a delete, the one it had).
    pub revision: Revision,
    /// When.
    pub at: Utc,
}

/// A page of changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangePage {
    /// The changes of the kind after the cursor, oldest first.
    pub items: Vec<Change>,
    /// Where to continue: the cursor of the last change read, or the one asked from when nothing is new.
    pub next: ChangeCursor,
}
