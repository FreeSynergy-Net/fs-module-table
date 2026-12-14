//! The per-field refusal of a write, as the detail of one refusal and back.
//!
//! Pattern: Value Object (typed) - the findings of the description (`field`, `code`) travel in the detail of an `invalid` (422)
//! refusal as `field=code`, joined by `;`. The one writer and the one reader are here, so a frontend that shows the finding on the
//! cell parses it with [`FieldFinding::read`] and never guesses. The code is the stable code of the description (`not-integer`,
//! `missing` ...), a key of the words, never a sentence.

use fs_kernel_types::RecordIssue;

/// One field of a write that the description does not admit, and why (a code).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldFinding {
    field: String,
    code: String,
}

impl FieldFinding {
    /// The findings of the description, as they come from the port.
    #[must_use]
    pub fn of_issues(issues: &[RecordIssue]) -> Vec<Self> {
        issues
            .iter()
            .map(|i| Self {
                field: i.field.clone(),
                code: i.problem.code().to_owned(),
            })
            .collect()
    }

    /// The field the finding belongs to (where the cell shows it).
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// The code of the problem (a key of the words).
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The detail of a refusal that carries `findings`.
    #[must_use]
    pub fn write(findings: &[Self]) -> String {
        findings
            .iter()
            .map(|f| format!("{}={}", f.field, f.code))
            .collect::<Vec<_>>()
            .join(";")
    }

    /// The findings a refusal detail carries; a part that is no `field=code` is skipped.
    #[must_use]
    pub fn read(detail: &str) -> Vec<Self> {
        detail
            .split(';')
            .filter_map(|part| part.split_once('='))
            .filter(|(field, code)| !field.is_empty() && !code.is_empty())
            .map(|(field, code)| Self {
                field: field.trim().to_owned(),
                code: code.trim().to_owned(),
            })
            .collect()
    }
}
