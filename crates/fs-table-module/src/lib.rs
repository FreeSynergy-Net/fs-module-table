//! `fs-table-module`: what the module `table` knows about the kinds a person defines and their records: the keys of its
//! commands, the `RecordKind` (parsed at the edge, with typed refusals), the checked values of a record, and the module-internal
//! port `RecordPort` (paged list, get, add, edit one field with the expected revision, delete, changes feed) with a memory store.
//! The store over the object model, the service and the forms come on top and take their rules from here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod change;
mod field_name;
mod field_value;
mod kind;
mod kind_problem;
mod label_word;
mod memory;
mod names;
mod port;
mod problem;
mod raw_kind;
mod raw_value;
mod record;
mod record_id;

pub use change::{Change, ChangeCursor, ChangeKind, ChangePage};
pub use field_name::FieldName;
pub use field_value::FieldValue;
pub use kind::RecordKind;
pub use kind_problem::KindProblem;
pub use memory::MemoryRecords;
pub use names::{
    KEY_KIND_GET, KEY_KIND_LIST, KEY_RECORD_ADD, KEY_RECORD_DELETE, KEY_RECORD_EDIT,
    KEY_RECORD_GET, KEY_RECORD_LIST, TableCommands,
};
pub use port::{OneField, PageRequest, RecordPage, RecordPort};
pub use problem::StoreProblem;
pub use raw_kind::{RawField, RawKind};
pub use raw_value::RawValue;
pub use record::{Record, RecordDraft};
pub use record_id::RecordId;
