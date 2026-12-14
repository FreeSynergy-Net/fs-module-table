//! The text arguments of a command, and the record a call names.
//!
//! Pattern: Parameter Object - the arguments by path, nothing else taken and nothing twice; an unknown or doubled one is a refusal with
//! its field and reason, never dropped. A value of a new record comes as `value.<field>`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_kernel_interfaces::module::{Invocation, Refusal, Value, kinds};
use fs_table_module::RecordId;

use crate::forms::refuse;

/// The arguments `table.record.list` takes.
pub(crate) const LIST_ARGS: [&str; 3] = ["kind", "cursor", "limit"];
/// The arguments `table.record.get` and `table.record.delete` take.
pub(crate) const TARGET_ARGS: [&str; 2] = ["kind", "id"];
/// The arguments `table.record.edit` takes.
pub(crate) const EDIT_ARGS: [&str; 4] = ["kind", "id", "field", "value"];
/// The arguments `table.kind.get` takes.
pub(crate) const KIND_ARGS: [&str; 1] = ["kind"];
/// The path in front of the name of a field in the arguments of `table.record.add`.
pub(crate) const VALUE_PREFIX: &str = "value.";

pub(crate) fn bad(field: &str, why: impl std::fmt::Display) -> Refusal {
    refuse(kinds::BAD_ARGUMENTS, format!("{field}: {why}"))
}

/// The text values by path; a path that is not in `allowed` or that comes twice is refused with the reason.
pub(crate) fn collect(
    args: &[Value],
    allowed: &[&str],
) -> Result<BTreeMap<String, String>, Refusal> {
    let mut got = BTreeMap::new();
    for a in args {
        if !allowed.contains(&a.path.as_str()) {
            return Err(bad(
                &a.path,
                format!("unknown argument (allowed: {})", allowed.join(", ")),
            ));
        }
        if got.insert(a.path.clone(), a.text.clone()).is_some() {
            return Err(bad(&a.path, "given twice"));
        }
    }
    Ok(got)
}

/// The arguments of `table.record.add`: `kind` and one `value.<field>` per field typed.
pub(crate) struct AddArgs {
    /// The kind, as written.
    pub kind: String,
    /// The typed values: field name and text, in the order given.
    pub values: Vec<(String, String)>,
}

pub(crate) fn collect_add(args: &[Value]) -> Result<AddArgs, Refusal> {
    let mut kind = None;
    let mut values: Vec<(String, String)> = Vec::new();
    for a in args {
        if a.path == "kind" {
            if kind.replace(a.text.clone()).is_some() {
                return Err(bad("kind", "given twice"));
            }
        } else if let Some(field) = a.path.strip_prefix(VALUE_PREFIX) {
            if values.iter().any(|(f, _)| f == field) {
                return Err(bad(&a.path, "given twice"));
            }
            values.push((field.to_owned(), a.text.clone()));
        } else {
            return Err(bad(
                &a.path,
                "unknown argument (allowed: kind, value.<field>)",
            ));
        }
    }
    Ok(AddArgs {
        kind: kind.ok_or_else(|| bad("kind", "is missing"))?,
        values,
    })
}

/// The record a call names: the kind text and the id.
pub(crate) struct Target {
    pub kind: String,
    pub id: RecordId,
}

/// The record a call names: `record` as `Kind/id`, or the arguments `kind` and `id` (the same one; a `urn:uuid:` is no part of it).
pub(crate) fn target(
    c: &Invocation,
    kind: Option<&String>,
    id: Option<&String>,
) -> Result<Target, Refusal> {
    let given = |t: Option<&str>| {
        t.map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let from_record = given(c.record.as_deref()).map(|r| match r.split_once('/') {
        Some((k, i)) => (Some(k.to_owned()), i.to_owned()),
        None => (None, r),
    });
    let kind_arg = given(kind.map(String::as_str));
    let id_arg = given(id.map(String::as_str));
    let (record_kind, record_id) = match from_record {
        Some((k, i)) => (k, Some(i)),
        None => (None, None),
    };
    if let (Some(a), Some(b)) = (&kind_arg, &record_kind)
        && a != b
    {
        return Err(bad("kind", "`record` and `kind` name different kinds"));
    }
    if let (Some(a), Some(b)) = (&id_arg, &record_id)
        && a != b
    {
        return Err(bad("id", "`record` and `id` name different records"));
    }
    let kind = kind_arg
        .or(record_kind)
        .ok_or_else(|| bad("kind", "is missing (or the record as Kind/id)"))?;
    let id = id_arg
        .or(record_id)
        .ok_or_else(|| bad("id", "is missing (or the record)"))?;
    Ok(Target {
        kind,
        id: RecordId::read(&id),
    })
}
