//! The dimension registry of the module, read from data.
//!
//! Pattern: Builder (from data) - `catalog/dimensions.toml` names each dimension, its scale, its rounding and its allowed UCUM codes; the
//! exact factors are asked from the UCUM table behind the `UnitTable` adapter, so no unit and no factor stands in this code. The result
//! is the `BasicRules` every store of the module checks with: without it a measure field with a dimension is refused.

use std::fmt;

use fs_kernel_types::{
    BasicRules, CheckedName as _, Dimension, DimensionName, Dimensions, QuantityProblem, Rounding,
    ScaleName, TypeProblem, UcumCode, UcumTable, UnitTable,
};
use serde::Deserialize;

use crate::catalog::DIMENSIONS;

#[derive(Deserialize)]
struct Entry {
    name: String,
    scale: String,
    rounding: String,
    units: Vec<String>,
}

#[derive(Deserialize)]
struct File {
    dimensions: Vec<Entry>,
}

/// The words of `rounding` in the data, one per way a cut-off remainder goes (the words of `Rounding`).
const ROUNDINGS: [(&str, Rounding); 6] = [
    ("down", Rounding::Down),
    ("up", Rounding::Up),
    ("floor", Rounding::Floor),
    ("ceiling", Rounding::Ceiling),
    ("half-up", Rounding::HalfUp),
    ("half-even", Rounding::HalfEven),
];

/// Why the dimension data did not load.
#[derive(Debug)]
#[non_exhaustive]
pub enum DimensionProblem {
    /// The file is not the shape of the dimension format.
    Format(String),
    /// A name, a scale word or a rounding word of an entry is not accepted.
    Word(String, TypeProblem),
    /// An entry or one of its units is not accepted by the unit table.
    Quantity(QuantityProblem),
}

impl fmt::Display for DimensionProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(why) => write!(f, "dimension data: {why}"),
            Self::Word(word, why) => write!(f, "dimension data: `{word}`: {}", why.code()),
            Self::Quantity(why) => write!(f, "dimension data: {why:?}"),
        }
    }
}

impl std::error::Error for DimensionProblem {}

/// The registry in `text` (the format of `catalog/dimensions.toml`), the factors asked from `table`.
///
/// # Errors
/// [`DimensionProblem`] for a file that does not read, a word that is not accepted, a unit the table does not know or a unit of another dimension.
pub fn read(text: &str, table: &dyn UnitTable) -> Result<Dimensions, DimensionProblem> {
    let file: File = toml::from_str(text).map_err(|e| DimensionProblem::Format(e.to_string()))?;
    let mut registry = Dimensions::new();
    for entry in file.dimensions {
        let word = |why| DimensionProblem::Word(entry.name.clone(), why);
        let name = DimensionName::parse(&entry.name).map_err(word)?;
        let scale = ScaleName::parse(&entry.scale).map_err(word)?;
        let rounding = ROUNDINGS
            .iter()
            .find(|(w, _)| *w == entry.rounding)
            .map(|(_, r)| *r)
            .ok_or_else(|| word(TypeProblem::NotInList))?;
        let allowed = entry
            .units
            .iter()
            .map(|u| UcumCode::parse(u).map_err(word))
            .collect::<Result<Vec<_>, _>>()?;
        let dimension = Dimension::from_table(name, scale, rounding, &allowed, table)
            .map_err(DimensionProblem::Quantity)?;
        registry
            .insert(dimension)
            .map_err(DimensionProblem::Quantity)?;
    }
    Ok(registry)
}

/// The rules every store of the module checks with: the standard rules plus the dimensions shipped in `catalog/dimensions.toml`.
///
/// # Errors
/// [`DimensionProblem`] when the shipped data does not load (a defect of the package).
pub fn standard_rules() -> Result<BasicRules, DimensionProblem> {
    Ok(BasicRules::standard().with_dimensions(read(DIMENSIONS, &UcumTable)?))
}
