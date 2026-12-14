//! The shape of a kind: what it can be grouped and ordered by.
//!
//! Pattern: Adapter - the resolved description of a kind (its columns) is told to the read standard as a `Shape`: a `choice`
//! column is a grouping, every column is an order; nothing is invented that the description does not have.

use fs_kernel_types::{BasicType, CheckedName as _};
use fs_kernel_types_records::{GroupingDescription, OrderDescription, SearchPolicy, Shape, path};
use fs_table_module::RecordKind;

/// The shape of `kind`; `may` are the commands of the kind as a whole the person has the right to.
pub(crate) fn shape_of(kind: &RecordKind, may: Vec<String>) -> Shape {
    let columns = || {
        kind.columns()
            .iter()
            .filter_map(|c| kind.description().find_field(c.as_str()))
    };
    Shape {
        data_type: kind.name().as_str().to_owned(),
        groupings: columns()
            .filter(|f| f.basic == BasicType::Choice)
            .map(|f| GroupingDescription {
                name: f.name.clone(),
                label: f.label.clone(),
                field: Some(path(&f.name)),
                move_command: None,
            })
            .collect(),
        orders: columns()
            .map(|f| OrderDescription {
                name: f.name.clone(),
                label: f.label.clone(),
                field: Some(path(&f.name)),
                manual: false,
            })
            .collect(),
        search: SearchPolicy::complete_only(),
        may,
    }
}
