//! `fs-table-service`: the module table as a service (one process per person) over fs-rpc. It serves the form source of the
//! module `table` as `Guarded<TableCore<P>>` (rights: the owner only): the forms `rows@1.0.0` (the records of one kind, or the kinds)
//! and `single-record@1.2.0` (one record) and the commands `table.record.list`, `table.record.get`, `table.record.add`, `table.record.edit`,
//! `table.record.delete`, `table.kind.list` and `table.kind.get`. The records are the port `RecordPort` of `fs-table-module`, here its memory store
//! seeded with the sample data of `catalog/`; the store over the object model comes behind the same port.
//!
//! Nobody names the actor: the connection only decides who may call, the owner is the person "me" of the module person (the service
//! stays up and says `not-set-up-yet` until it exists). A value a kind does not admit is refused per field ([`FieldFinding`]).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod access;
mod args;
mod catalog;
mod commands;
mod compose;
mod core;
mod dimensions;
mod errors;
mod finding;
mod forms;
mod handlers;
mod kinds;
mod limits;
mod pages;
mod revision;
mod rows;
mod sample;
mod service;
mod start;
mod table_records;
mod table_shape;

pub use access::{OwnerAccess, RecordAccess, RowRights};
pub use catalog::{COMMANDS, DEFAULTS, DIMENSIONS, FORMS, SAMPLE};
pub use compose::{build, build_over};
pub use core::TableCore;
pub use dimensions::{DimensionProblem, read as read_dimensions, standard_rules};
pub use finding::FieldFinding;
pub use forms::{
    COMMAND_KIND_GET, COMMAND_KIND_LIST, COMMAND_RECORD_ADD, COMMAND_RECORD_DELETE,
    COMMAND_RECORD_EDIT, COMMAND_RECORD_GET, COMMAND_RECORD_LIST, FORM_RECORD, FORM_ROWS, LEVEL,
    PROGRAM, PROVIDER, SCOPE_KINDS,
};
pub use kinds::KindSet;
pub use limits::{Limits, PageSize, ValueLimit};
pub use sample::{Sample, SampleProblem};
pub use service::TableService;
pub use start::TableModule;
pub use table_records::TableRecords;
