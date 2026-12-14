//! The word a label key is made of.
//!
//! Pattern: Value Object (function) - a name as a lower-case key part.

/// The name as a key part: lower-case letters and digits, every other character a dash.
pub(crate) fn label_word(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}
