//! What the module says about itself, and the refusals it speaks.
//!
//! Pattern: Adapter - the names of `catalog/forms.json` and `catalog/commands.json` as constants, and the `Refusal` of the module
//! contract (`fs_kernel_interfaces::module`) as one function; the wrapper adds the prefix `form-source-`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{NamedKind, Refusal};
use fs_table_module::{
    KEY_KIND_GET, KEY_KIND_LIST, KEY_RECORD_ADD, KEY_RECORD_DELETE, KEY_RECORD_EDIT,
    KEY_RECORD_GET, KEY_RECORD_LIST,
};

/// Who the service says it is in `hello`: the module name and the contract.
pub const PROVIDER: &str = "table";
/// The module name of the socket and the data folder (`table.sock`).
pub const PROGRAM: &str = "table";
/// The level of `FormSource` this core says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The records of one kind (scope = the kind name) or the kinds (scope `kinds`); `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One record as a whole (scope = `Kind/id`); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";
/// The scope of the rows that list the kinds.
pub const SCOPE_KINDS: &str = "kinds";
/// The seven command keys are spelled once in `fs-table-module` (`names.rs`); the service names them as it matches them.
/// `table.record.list`: the records of one kind, paged (read).
pub const COMMAND_RECORD_LIST: &str = KEY_RECORD_LIST;
/// `table.record.get`: one record (read).
pub const COMMAND_RECORD_GET: &str = KEY_RECORD_GET;
/// `table.record.add`: a new record of a kind.
pub const COMMAND_RECORD_ADD: &str = KEY_RECORD_ADD;
/// `table.record.edit`: change one field (with the revision it was read at).
pub const COMMAND_RECORD_EDIT: &str = KEY_RECORD_EDIT;
/// `table.record.delete`: delete a record (with the revision it was read at).
pub const COMMAND_RECORD_DELETE: &str = KEY_RECORD_DELETE;
/// `table.kind.list`: the kinds (read).
pub const COMMAND_KIND_LIST: &str = KEY_KIND_LIST;
/// `table.kind.get`: one kind with its fields (read).
pub const COMMAND_KIND_GET: &str = KEY_KIND_GET;

/// Which of its forms a key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// `rows@1.0`: the list.
    Rows,
    /// `single-record@1.2`: one record.
    Record,
}

/// The form a key `name@x.y` or `name@x.y.z` names (the patch does not count), if this module draws it.
pub(crate) fn served(form: &str) -> Option<Served> {
    let (name, v) = parse_key(form)?;
    match (name, v.major, v.minor) {
        ("rows", 1, 0) => Some(Served::Rows),
        ("single-record", 1, 2) => Some(Served::Record),
        _ => None,
    }
}

/// A refusal of `kind` with a reason for people (the status is the kind's).
pub(crate) fn refuse(kind: &'static NamedKind, detail: impl AsRef<str>) -> Refusal {
    Refusal::saying(&kind, detail.as_ref())
}
