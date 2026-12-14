//! A refusal of the store or of the edge as the refusal of the contract.
//!
//! Pattern: Adapter - a `StoreProblem` of the port `RecordPort` and a `KindProblem` as the `Refusal` of the module contract, each with its
//! status and reason. A value the description does not admit is `invalid` (422) with one finding per field ([`FieldFinding`]).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Refusal;
use fs_table_module::StoreProblem;

use crate::finding::FieldFinding;
use crate::forms::refuse;
use fs_kernel_interfaces::module::kinds;

/// The refusal for a problem of the store.
#[must_use]
pub(crate) fn refusal_of(why: &StoreProblem) -> Refusal {
    match why {
        StoreProblem::NotFound(id) => refuse(kinds::UNKNOWN_RECORD, format!("no record {id}")),
        StoreProblem::Conflict { current } => refuse(
            kinds::CONFLICT,
            format!("changed by someone else (revision {})", current.0),
        ),
        StoreProblem::Refused(issues) => refuse(
            kinds::INVALID,
            FieldFinding::write(&FieldFinding::of_issues(issues)),
        ),
        _ => refuse(kinds::INTERNAL, "the store of the module failed"),
    }
}
