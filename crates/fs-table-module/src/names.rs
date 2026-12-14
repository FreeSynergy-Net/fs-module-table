//! The keys of the commands of the module `table`.
//!
//! Pattern: Value Object - the keys are made once from the kind keys `record` and `kind`, so no caller spells a key by hand.

use fs_kernel_types::{CheckedName as _, CommandKey, KindKey, TypeProblem};

/// The commands of the first slice: five on records, two on kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableCommands {
    /// `record.list`: the records of one table, paged.
    pub record_list: CommandKey,
    /// `record.get`: one record.
    pub record_get: CommandKey,
    /// `record.add`: a new record of a kind.
    pub record_add: CommandKey,
    /// `record.edit`: change one field of a record (with the revision it was read at).
    pub record_edit: CommandKey,
    /// `record.delete`: remove a record (with the revision it was read at).
    pub record_delete: CommandKey,
    /// `kind.list`: the kinds a person defined.
    pub kind_list: CommandKey,
    /// `kind.get`: one kind with its fields.
    pub kind_get: CommandKey,
}

impl TableCommands {
    /// The keys of the kinds `record` and `kind`.
    ///
    /// # Errors
    /// What the key types refuse; never for these words.
    pub fn new() -> Result<Self, TypeProblem> {
        let record = KindKey::parse("record")?;
        let kind = KindKey::parse("kind")?;
        Ok(Self {
            record_list: CommandKey::of(&record, "list")?,
            record_get: CommandKey::of(&record, "get")?,
            record_add: CommandKey::of(&record, "add")?,
            record_edit: CommandKey::of(&record, "edit")?,
            record_delete: CommandKey::of(&record, "delete")?,
            kind_list: CommandKey::of(&kind, "list")?,
            kind_get: CommandKey::of(&kind, "get")?,
        })
    }

    /// All seven, in the order of the fields.
    #[must_use]
    pub fn all(&self) -> [&CommandKey; 7] {
        [
            &self.record_list,
            &self.record_get,
            &self.record_add,
            &self.record_edit,
            &self.record_delete,
            &self.kind_list,
            &self.kind_get,
        ]
    }
}
