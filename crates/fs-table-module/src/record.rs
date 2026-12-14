//! A record and the draft of a new one.
//!
//! Pattern: Value Object - a record is an object of a person's kind (id, revision, time, checked values); a draft is what a person typed.

use std::collections::BTreeMap;

use fs_kernel_types::{KindName, Revision, Utc};

use crate::{FieldName, FieldValue, RawValue, RecordId};

/// A stored record of a kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The identity the store made.
    pub id: RecordId,
    /// The kind the record is of.
    pub kind: KindName,
    /// The checked values per field; a field left out has none.
    pub values: BTreeMap<FieldName, Vec<FieldValue>>,
    /// The revision: 1 at the start, one more with every change. A change names the one it was read at.
    pub revision: Revision,
    /// When the last change happened.
    pub updated: Utc,
}

/// The values a person typed for a new record, not yet checked.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RecordDraft {
    values: BTreeMap<FieldName, Vec<RawValue>>,
}

impl RecordDraft {
    /// An empty draft.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one typed value for `field`.
    #[must_use]
    pub fn with(mut self, field: FieldName, value: RawValue) -> Self {
        self.values.entry(field).or_default().push(value);
        self
    }

    /// The typed values per field.
    #[must_use]
    pub fn values(&self) -> &BTreeMap<FieldName, Vec<RawValue>> {
        &self.values
    }
}
