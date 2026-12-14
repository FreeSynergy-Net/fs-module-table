//! A checked value of one field.
//!
//! Pattern: Value Object - made only by the kind after its check passed; it carries the basic type and, for a `measure`, the
//! dimension the field declared, so a reader never has to guess what the canonical text is.

use fs_kernel_types::{BasicType, BasicValue as _, DimensionName, FieldDescription, Measure};

/// One checked value: the canonical text, its basic type and the dimension of a measure field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldValue {
    basic: BasicType,
    canonical: String,
    dimension: Option<DimensionName>,
}

impl FieldValue {
    /// The value `canonical` that `field` just admitted.
    pub(crate) fn admitted(field: &FieldDescription, canonical: String) -> Self {
        Self {
            basic: field.basic,
            canonical,
            dimension: field.dimension.clone(),
        }
    }

    /// The basic type of the field.
    #[must_use]
    pub fn basic(&self) -> BasicType {
        self.basic
    }

    /// The canonical text, to store, show and compare.
    #[must_use]
    pub fn canonical(&self) -> &str {
        &self.canonical
    }

    /// For a `measure`: the dimension its field declares; none for a free unit and for every other type.
    #[must_use]
    pub fn dimension(&self) -> Option<&DimensionName> {
        self.dimension.as_ref()
    }

    /// For a `measure`: the amount with its unit (`fs-types` `Measure`); none for every other type.
    #[must_use]
    pub fn measure(&self) -> Option<Measure> {
        (self.basic == BasicType::Measure)
            .then(|| Measure::parse(&self.canonical).ok())
            .flatten()
    }
}
