//! The name of a field of a kind.
//!
//! Pattern: Value Object - checked once (parse, do not validate): the part name of the type description, in lower camel case.

use std::fmt;

use fs_kernel_types::{CheckedName as _, PartName, TypeProblem};

/// The name of a field: lower camel case (`title`, `pageCount`), at most the length of a part name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldName(PartName);

impl FieldName {
    /// The field name `text`.
    ///
    /// # Errors
    /// `Empty`, `TooLong`, or `Character` (not lower camel case).
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        let part = PartName::parse(text)?;
        let mut chars = text.chars();
        let camel = chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_alphanumeric());
        if camel {
            Ok(Self(part))
        } else {
            Err(TypeProblem::Character)
        }
    }

    /// The name as text, for the wire and the description only.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Display for FieldName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
