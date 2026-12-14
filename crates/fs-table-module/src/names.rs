//! The keys of the commands of the module `table`.
//!
//! Pattern: Value Object - the seven keys carry the word of the contract (`table.`) and are spelled ONCE, here; the service, the
//! forms and the tests take them from this file, and the catalog is checked against them.

use fs_kernel_types::{CheckedName as _, CommandKey, TypeProblem};

/// `table.record.list`: the records of one table, paged.
pub const KEY_RECORD_LIST: &str = "table.record.list";
/// `table.record.get`: one record.
pub const KEY_RECORD_GET: &str = "table.record.get";
/// `table.record.add`: a new record of a kind.
pub const KEY_RECORD_ADD: &str = "table.record.add";
/// `table.record.edit`: change one field of a record (with the revision it was read at).
pub const KEY_RECORD_EDIT: &str = "table.record.edit";
/// `table.record.delete`: remove a record (with the revision it was read at).
pub const KEY_RECORD_DELETE: &str = "table.record.delete";
/// `table.kind.list`: the kinds a person defined.
pub const KEY_KIND_LIST: &str = "table.kind.list";
/// `table.kind.get`: one kind with its fields.
pub const KEY_KIND_GET: &str = "table.kind.get";

/// The commands of the first slice: five on records, two on kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableCommands {
    /// `table.record.list`: the records of one table, paged.
    pub record_list: CommandKey,
    /// `table.record.get`: one record.
    pub record_get: CommandKey,
    /// `table.record.add`: a new record of a kind.
    pub record_add: CommandKey,
    /// `table.record.edit`: change one field of a record (with the revision it was read at).
    pub record_edit: CommandKey,
    /// `table.record.delete`: remove a record (with the revision it was read at).
    pub record_delete: CommandKey,
    /// `table.kind.list`: the kinds a person defined.
    pub kind_list: CommandKey,
    /// `table.kind.get`: one kind with its fields.
    pub kind_get: CommandKey,
}

impl TableCommands {
    /// The seven keys, parsed from the constants above.
    ///
    /// # Errors
    /// What the key type refuses; never for these words.
    pub fn new() -> Result<Self, TypeProblem> {
        Ok(Self {
            record_list: CommandKey::parse(KEY_RECORD_LIST)?,
            record_get: CommandKey::parse(KEY_RECORD_GET)?,
            record_add: CommandKey::parse(KEY_RECORD_ADD)?,
            record_edit: CommandKey::parse(KEY_RECORD_EDIT)?,
            record_delete: CommandKey::parse(KEY_RECORD_DELETE)?,
            kind_list: CommandKey::parse(KEY_KIND_LIST)?,
            kind_get: CommandKey::parse(KEY_KIND_GET)?,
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
