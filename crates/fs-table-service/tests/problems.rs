//! The problem codes of a refused field: the data table `catalog/problems.toml`, the words `table.refusal.<code>` in both
//! languages and the codes of the types of `fs-kernel-types` say the same, so a new code of the types cannot go without words.
//!
//! Pattern: Contract test - the table is the declaration; the types and the texts are checked against it.

use std::collections::BTreeSet;

use fs_kernel_types::{RecordProblem, TypeProblem, ValueProblem};

const PROBLEMS: &str = include_str!("../../../catalog/problems.toml");
const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");
const PREFIX: &str = "table.refusal.";

fn table() -> BTreeSet<String> {
    let root: toml::Value = toml::from_str(PROBLEMS).unwrap();
    root["codes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap().to_owned())
        .collect()
}

/// Every problem a field can be refused with, as far as the types name them (the enums are `non_exhaustive`: a new variant is
/// added here when the table says it, and the test below fails until both agree).
fn from_types() -> BTreeSet<String> {
    let own = [
        RecordProblem::UnknownField,
        RecordProblem::Missing,
        RecordProblem::NotMultiple,
        RecordProblem::WrongDimension,
        RecordProblem::DimensionUnknown,
        RecordProblem::WrongType,
        RecordProblem::NestedPath,
        RecordProblem::ReadOnly,
        RecordProblem::DuplicatePath,
    ];
    let value = [
        TypeProblem::Empty,
        TypeProblem::TooLong,
        TypeProblem::Character,
        TypeProblem::BadLanguage,
        TypeProblem::BadUri,
        TypeProblem::UnsafeScheme,
        TypeProblem::NotAbsolute,
        TypeProblem::BadDate,
        TypeProblem::BadDateTime,
        TypeProblem::BadPlace,
        TypeProblem::PlaceRange,
        TypeProblem::BadFingerprint,
        TypeProblem::NotInList,
        TypeProblem::NotImage,
        TypeProblem::BadKeyword,
        TypeProblem::NoParts,
        TypeProblem::BadCountryCode,
        TypeProblem::BadTime,
        TypeProblem::BadZone,
        TypeProblem::BadTimeZone,
        TypeProblem::UnknownTimeZone,
        TypeProblem::TimeZoneSpelling,
        TypeProblem::OutOfRange,
        TypeProblem::BadId,
        TypeProblem::BadVersion,
        TypeProblem::BadNumber,
        TypeProblem::BadDuration,
        TypeProblem::BadFlag,
        TypeProblem::BadTimeOfDay,
        TypeProblem::BadColor,
        TypeProblem::BadMediaType,
        TypeProblem::BadDecimal,
        TypeProblem::BadUnit,
        TypeProblem::NotALeaf,
    ];
    let contact = [
        ValueProblem::MissingAt,
        ValueProblem::ManyAt,
        ValueProblem::EmptyLocal,
        ValueProblem::EmptyDomain,
        ValueProblem::LocalCharacter,
        ValueProblem::LocalTooLong,
        ValueProblem::BadDomain,
        ValueProblem::DomainWithoutDot,
        ValueProblem::AddressTooLong,
        ValueProblem::NoCountryCode,
        ValueProblem::PhoneCharacter,
        ValueProblem::PhoneLength,
    ];
    own.iter()
        .map(|p| p.code())
        .chain(value.iter().map(|p| RecordProblem::Value(*p).code()))
        .chain(
            contact
                .iter()
                .map(|p| RecordProblem::Value(TypeProblem::Contact(*p)).code()),
        )
        .map(str::to_owned)
        .collect()
}

fn texted(mf2: &str) -> BTreeSet<String> {
    mf2.lines()
        .filter_map(|l| l.strip_prefix(PREFIX))
        .filter_map(|l| l.split_once(" = "))
        .filter(|(_, text)| !text.trim().is_empty())
        .map(|(code, _)| code.to_owned())
        .collect()
}

#[test]
fn the_table_has_the_codes_of_the_types() {
    assert_eq!(table(), from_types());
}

#[test]
fn every_code_has_words_in_both_languages_and_no_word_is_without_a_code() {
    assert_eq!(texted(EN), table(), "texts/en.mf2");
    assert_eq!(texted(DE), table(), "texts/de.mf2");
}
