//! What a person typed into one cell, not yet checked.
//!
//! Pattern: Value Object (edge) - the only place a bare text enters; the kind of the field turns it into a `FieldValue`.

/// The text typed for one value of a field, as typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawValue(String);

impl RawValue {
    /// The text as typed.
    #[must_use]
    pub fn typed(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The text as typed.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
