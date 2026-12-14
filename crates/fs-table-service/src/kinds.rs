//! The kinds this module knows, by name.
//!
//! Pattern: Registry - the kinds a person defined, looked up by their name. Module-internal (a plain value, not a trait): where the
//! kinds are kept for good (the object model) waits for its decision; the port `RecordPort` stays the only seam of the records.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_kernel_types::{CheckedName as _, KindName};
use fs_table_module::RecordKind;

use crate::forms::refuse;

/// The kinds of the module.
#[derive(Clone, Debug, Default)]
pub struct KindSet {
    all: BTreeMap<KindName, RecordKind>,
}

impl KindSet {
    /// No kind yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The set with `kind` too (a kind of the same name is replaced).
    #[must_use]
    pub fn with(mut self, kind: RecordKind) -> Self {
        self.all.insert(kind.name().clone(), kind);
        self
    }

    /// The kinds, in name order.
    pub fn iter(&self) -> impl Iterator<Item = &RecordKind> {
        self.all.values()
    }

    /// How many kinds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.all.len()
    }

    /// Whether there is no kind.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The kind of this name, if the module holds it.
    #[must_use]
    pub fn named(&self, text: &str) -> Option<&RecordKind> {
        KindName::parse(text)
            .ok()
            .and_then(|name| self.all.get(&name))
    }

    /// The kind a command names, as written.
    ///
    /// # Errors
    /// `bad-arguments` for a text that is no kind name, `unknown-kind` for a kind this module does not hold.
    pub(crate) fn resolve(&self, text: &str) -> Result<&RecordKind, Refusal> {
        let name = KindName::parse(text.trim()).map_err(|why| {
            refuse(
                kinds::BAD_ARGUMENTS,
                format!("kind: not a kind name ({})", why.code()),
            )
        })?;
        self.all
            .get(&name)
            .ok_or_else(|| refuse(kinds::UNKNOWN_KIND, format!("no kind {name}")))
    }
}
