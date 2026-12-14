//! What the asking person may do with a record.
//!
//! Pattern: Strategy - the rights of the person over a record (readable, hidden fields, lock, commands) are told by one object; the
//! read standard `Records` never decides them itself. `OwnerAccess` is the module's own case: the door admits the owner only, so
//! the owner may read and do everything. Per-person rights (a shared table) are another object behind the same trait.

use fs_kernel_types_records::RecordLock;
use fs_table_module::{KEY_RECORD_ADD, KEY_RECORD_DELETE, KEY_RECORD_EDIT, Record, RecordKind};

/// What one person may do with one record: the rights, never `supported` and never the lock (as `RecordView::may`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowRights {
    readable: bool,
    hidden: Vec<String>,
    lock: Option<RecordLock>,
    may: Vec<String>,
}

impl RowRights {
    /// May read the record whole and run these record commands.
    #[must_use]
    pub fn reading_all(may: &[&str]) -> Self {
        Self {
            readable: true,
            hidden: Vec::new(),
            lock: None,
            may: may.iter().map(|c| (*c).to_owned()).collect(),
        }
    }

    /// May not read the record at all: it does not exist for the asking person.
    #[must_use]
    pub fn unreadable() -> Self {
        Self {
            readable: false,
            ..Self::reading_all(&[])
        }
    }

    /// May not read this field.
    #[must_use]
    pub fn hiding(mut self, field: &str) -> Self {
        self.hidden.push(field.to_owned());
        self
    }

    /// The record is locked.
    #[must_use]
    pub fn locked(mut self, lock: RecordLock) -> Self {
        self.lock = Some(lock);
        self
    }

    /// Whether the asking person may read the record.
    #[must_use]
    pub fn is_readable(&self) -> bool {
        self.readable
    }

    /// The fields the asking person may not read.
    #[must_use]
    pub fn hidden(&self) -> &[String] {
        &self.hidden
    }

    /// The lock, if any.
    #[must_use]
    pub fn lock(&self) -> Option<&RecordLock> {
        self.lock.as_ref()
    }

    /// The record commands the asking person has the right to.
    #[must_use]
    pub fn may(&self) -> &[String] {
        &self.may
    }
}

/// Tells what the asking person may do.
pub trait RecordAccess: Send + Sync {
    /// The rights of the asking person over `record`.
    fn over(&self, kind: &RecordKind, record: &Record) -> RowRights;

    /// The commands of the kind as a whole (adding a record ...) the asking person has the right to.
    fn over_kind(&self, kind: &RecordKind) -> Vec<String>;
}

/// The owner of the module: reads everything, runs every command.
#[derive(Clone, Copy, Debug, Default)]
pub struct OwnerAccess;

impl RecordAccess for OwnerAccess {
    fn over(&self, _kind: &RecordKind, _record: &Record) -> RowRights {
        RowRights::reading_all(&[KEY_RECORD_EDIT, KEY_RECORD_DELETE])
    }

    fn over_kind(&self, _kind: &RecordKind) -> Vec<String> {
        vec![KEY_RECORD_ADD.to_owned()]
    }
}
