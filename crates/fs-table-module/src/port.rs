//! The port of the records: what the module needs from a store, and nothing about where the records live.
//!
//! Pattern: Repository - one async trait; the object-model store and the memory store both stand behind it. It is module-internal
//! (the public read standard is `ModuleRead`; the name `Records` is taken). Every write is checked by the kind first
//! (the description TELLS whether it admits the values), then done whole or not at all.

use async_trait::async_trait;
use fs_kernel_types::{KindName, Revision, Utc};

use crate::{
    ChangeCursor, ChangePage, FieldName, RawValue, Record, RecordDraft, RecordId, RecordKind,
    StoreProblem,
};

/// One page of a list: where it starts and how many at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    /// How many records to skip.
    pub skip: usize,
    /// How many to give at most.
    pub take: usize,
}

/// A page of records and how many there are of the kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordPage {
    /// The records of the page, in the order they were made.
    pub items: Vec<Record>,
    /// All records of the kind.
    pub total: usize,
}

/// One field and the value a person typed for it (the edit of one cell).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneField {
    /// The field.
    pub field: FieldName,
    /// The typed value; empty clears an optional field.
    pub value: RawValue,
}

/// The store of records.
#[async_trait]
pub trait RecordPort: Send + Sync {
    /// A page of the records of `kind`.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn list(&self, kind: &KindName, page: PageRequest) -> Result<RecordPage, StoreProblem>;

    /// One record.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`].
    async fn get(&self, kind: &KindName, id: &RecordId) -> Result<Record, StoreProblem>;

    /// Adds a record of `kind`; its revision is the first.
    ///
    /// # Errors
    /// [`StoreProblem::Refused`] with one finding per field; nothing is stored.
    async fn add(
        &self,
        kind: &RecordKind,
        draft: RecordDraft,
        at: Utc,
    ) -> Result<Record, StoreProblem>;

    /// Changes one field if the record is still at the revision `expect`.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`], [`StoreProblem::Refused`], or [`StoreProblem::Conflict`] with the revision now (nothing is changed).
    async fn edit(
        &self,
        kind: &RecordKind,
        id: &RecordId,
        expect: Revision,
        one: OneField,
        at: Utc,
    ) -> Result<Record, StoreProblem>;

    /// Deletes the record if it is still at the revision `expect`.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`], or [`StoreProblem::Conflict`] with the revision now (nothing is changed).
    async fn delete(
        &self,
        kind: &KindName,
        id: &RecordId,
        expect: Revision,
        at: Utc,
    ) -> Result<(), StoreProblem>;

    /// The changes of `kind` after `since`, at most `take`, oldest first.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn changes(
        &self,
        kind: &KindName,
        since: ChangeCursor,
        take: usize,
    ) -> Result<ChangePage, StoreProblem>;
}
