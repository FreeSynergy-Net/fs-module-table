//! Why a kind is not accepted.
//!
//! Pattern: Value Object (a closed set of refusals) - typed, one per defect; the parser never panics.

use std::fmt;

use fs_kernel_types::{DescriptionProblem, KindName, TypeProblem};

use crate::FieldName;

/// A defect in a kind a person wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum KindProblem {
    /// The kind name is not a kind name.
    BadName(TypeProblem),
    /// The name is one of the system kinds (`Object`, `Document` ...): a person's kind stays in the owner's namespace.
    SystemName(KindName),
    /// The kind extends something other than `Object` (not allowed in the first slice).
    ExtendsOther,
    /// The kind has no field.
    NoFields,
    /// The field at `index` has a name that is not a field name.
    BadFieldName {
        /// Position in the list of fields (0-based).
        index: usize,
        /// Why.
        why: TypeProblem,
    },
    /// The field at `index` names a basic type this version does not know.
    UnknownBasicType {
        /// Position in the list of fields (0-based).
        index: usize,
    },
    /// The field at `index` names a dimension that is no dimension name.
    BadDimension {
        /// Position in the list of fields (0-based).
        index: usize,
        /// Why.
        why: TypeProblem,
    },
    /// Two fields have one name.
    DuplicateField(FieldName),
    /// The description is not accepted (choices, dimension on a non-measure ...).
    Description(DescriptionProblem),
}

impl fmt::Display for KindProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName(why) => write!(f, "bad kind name: {}", why.code()),
            Self::SystemName(name) => write!(f, "{name} is a system kind"),
            Self::ExtendsOther => f.write_str("a kind may only extend Object"),
            Self::NoFields => f.write_str("a kind needs at least one field"),
            Self::BadFieldName { index, why } => {
                write!(f, "field {index}: bad name: {}", why.code())
            }
            Self::UnknownBasicType { index } => write!(f, "field {index}: unknown basic type"),
            Self::BadDimension { index, why } => {
                write!(f, "field {index}: bad dimension: {}", why.code())
            }
            Self::DuplicateField(name) => write!(f, "field {name} twice"),
            Self::Description(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for KindProblem {}
