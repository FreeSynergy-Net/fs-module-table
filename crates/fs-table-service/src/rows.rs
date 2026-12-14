//! A record or a kind as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the record of the port as a `RecordView`: `label` (what names the row: the first column, else the
//! id), `field.<name>` per column of the kind in the order written, `updated`; the revision as the token of the contract, and what the
//! module offers on the record (`table.record.edit`, `table.record.delete`). The value is the canonical text; the columns and their types come
//! from the kind (`table.kind.get`), so no cell guesses.

use fs_kernel_interfaces::module::{RecordView, Value};
use fs_kernel_types::CheckedName as _;
use fs_table_module::{Record, RecordKind};

use crate::forms::{COMMAND_RECORD_DELETE, COMMAND_RECORD_EDIT};
use crate::revision::token_of;

/// The path of the value of a column.
pub(crate) fn column_path(name: &str) -> String {
    format!("field.{name}")
}

/// The id of a record on the wire: `Kind/id`.
pub(crate) fn id_of(record: &Record) -> String {
    format!("{}/{}", record.kind, record.id)
}

fn values_of(kind: &RecordKind, record: &Record) -> Vec<Value> {
    let text = |name| {
        record
            .values
            .get(name)
            .and_then(|v| v.first())
            .map_or("", |v| v.canonical())
    };
    let label = kind
        .columns()
        .first()
        .map(&text)
        .filter(|t| !t.is_empty())
        .map_or_else(|| record.id.to_string(), str::to_owned);
    let mut values = vec![Value::new("label", &label)];
    values.extend(
        kind.columns()
            .iter()
            .map(|c| Value::new(&column_path(c.as_str()), text(c))),
    );
    values.push(Value::new(
        "updated",
        &record.updated.to_rfc3339().unwrap_or_default(),
    ));
    values
}

/// One record of a kind: the line in the list and the whole record are the same values (a table has no more to say about one row).
#[must_use]
pub(crate) fn row(kind: &RecordKind, record: &Record) -> RecordView {
    let mut view = RecordView::default();
    view.id = id_of(record);
    view.values = values_of(kind, record);
    view.revision = token_of(record.revision);
    view.may = vec![
        COMMAND_RECORD_EDIT.to_owned(),
        COMMAND_RECORD_DELETE.to_owned(),
    ];
    view
}

/// A kind as a line of the list of kinds: its name and the basic type of every column (`field.<name>`).
#[must_use]
pub(crate) fn kind_row(kind: &RecordKind) -> RecordView {
    let mut view = RecordView::default();
    kind.name().as_str().clone_into(&mut view.id);
    let mut values = vec![Value::new("label", kind.name().as_str())];
    for column in kind.columns() {
        let basic = kind
            .description()
            .find_field(column.as_str())
            .map_or("", |f| f.basic.word());
        values.push(Value::new(&column_path(column.as_str()), basic));
    }
    view.values = values;
    view
}
