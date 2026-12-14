//! A kind as it arrives from outside, before it is parsed.
//!
//! Pattern: Data Transfer Object (edge) - plain words as a form or a file gives them; `RecordKind::parse` turns them into objects once.

/// One field of a kind as written.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RawField {
    /// The field name (lower camel case).
    pub name: String,
    /// The basic type word of the schema (`text`, `integer`, `measure` ...).
    pub basic: String,
    /// A value is needed.
    pub required: bool,
    /// The keys of a `choice`.
    pub choices: Vec<String>,
    /// The dimension of a `measure` (`mass`); none = a free unit.
    pub dimension: Option<String>,
}

/// A kind as written: its name, the kinds it extends, its fields.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RawKind {
    /// The kind name (`Books`).
    pub name: String,
    /// The parents; empty or exactly `Object` in the first slice.
    pub extends: Vec<String>,
    /// The fields, in order.
    pub fields: Vec<RawField>,
}
