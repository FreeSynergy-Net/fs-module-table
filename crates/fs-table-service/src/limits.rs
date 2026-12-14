//! What a person may set about the module: the size of a page and the longest value typed.
//!
//! Pattern: Parameter Object (data with a default) - the default ships as DATA (`catalog/defaults.toml`) and a settings profile
//! replaces it; no number stands in the code of a command. Nothing picks its own profile: the composition root hands the limits in.

use serde::Deserialize;

use crate::catalog::DEFAULTS;

/// How many records a page holds: when the caller names none, and the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct PageSize {
    default: u32,
    max: u32,
}

impl PageSize {
    /// A page of `default` records when none is asked, never more than `max` (and never fewer than one).
    #[must_use]
    pub const fn new(default: u32, max: u32) -> Self {
        let max = if max == 0 { 1 } else { max };
        let default = if default == 0 || default > max {
            max
        } else {
            default
        };
        Self { default, max }
    }

    /// How many to give for a caller who asked `asked` (0 = nothing named).
    #[must_use]
    pub fn of(self, asked: u32) -> usize {
        (if asked == 0 {
            self.default
        } else {
            asked.min(self.max)
        }) as usize
    }
}

#[derive(Deserialize)]
struct Text {
    value_chars: usize,
}

#[derive(Deserialize)]
struct Defaults {
    page: PageSize,
    text: Text,
}

/// The longest text typed for one value, in characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueLimit(usize);

impl ValueLimit {
    /// A limit of `chars` characters.
    #[must_use]
    pub const fn new(chars: usize) -> Self {
        Self(chars)
    }

    /// Whether `typed` is within the limit.
    #[must_use]
    pub fn admits(self, typed: &str) -> bool {
        typed.chars().count() <= self.0
    }
}

/// The limits of the module: its page size and the longest value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The page size.
    pub page: PageSize,
    /// The longest value typed.
    pub value: ValueLimit,
}

impl Limits {
    /// The defaults, read from `catalog/defaults.toml` (data). A file that does not read is a defect of the package and says so.
    ///
    /// # Panics
    /// The embedded defaults do not read (a test holds that they do).
    #[must_use]
    pub fn standard() -> Self {
        let read: Defaults = toml::from_str(DEFAULTS).expect("the embedded defaults.toml reads");
        Self {
            page: PageSize::new(read.page.default, read.page.max),
            value: ValueLimit::new(read.text.value_chars),
        }
    }
}
