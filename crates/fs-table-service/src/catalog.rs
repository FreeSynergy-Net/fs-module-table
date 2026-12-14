//! The packed catalog of the module: its commands, the forms it offers, its defaults and its sample data.
//!
//! Pattern: Registry (data, not code) - the ONE place is `catalog/` of the repository, the folder the module package ships; no copy and no
//! link in the crate. Texts are in `texts/` next to it.

/// The commands of the module, as `catalog/commands.json` declares them.
pub const COMMANDS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/commands.json"
));
/// The forms of the module, as `catalog/forms.json` declares them.
pub const FORMS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/forms.json"
));
/// The defaults of the limits, as `catalog/defaults.toml` has them.
pub const DEFAULTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/defaults.toml"
));
/// The sample data (the kind "Books" and its records), as `catalog/sample.toml` has them.
pub const SAMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/sample.toml"
));
/// The dimensions a `measure` field may declare (scale, rounding, allowed UCUM units), as `catalog/dimensions.toml` has them.
pub const DIMENSIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/dimensions.toml"
));
