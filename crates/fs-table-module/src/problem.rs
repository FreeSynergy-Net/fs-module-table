//! Why the store refuses a call.
//!
//! Pattern: Value Object (a closed set of refusals).

use std::fmt;

use fs_kernel_types::{RecordIssue, Revision};

use crate::RecordId;

/// A call the store does not carry out.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreProblem {
    /// No record of this kind has this id.
    NotFound(RecordId),
    /// The change named a revision that is no longer the current one: nothing was changed (a 409).
    Conflict {
        /// The revision the record has now.
        current: Revision,
    },
    /// The values break the description: one finding per field, nothing was stored.
    Refused(Vec<RecordIssue>),
}

impl fmt::Display for StoreProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "no record {id}"),
            Self::Conflict { current } => {
                write!(f, "the record is at revision {} now", current.0)
            }
            Self::Refused(issues) => {
                for (i, issue) in issues.iter().enumerate() {
                    if i > 0 {
                        f.write_str("; ")?;
                    }
                    write!(f, "{}: {}", issue.field, issue.problem.code())?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for StoreProblem {}
