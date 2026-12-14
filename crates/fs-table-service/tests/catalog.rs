//! The files of `catalog/` agree with the code: the forms with the catalog of forms of the contract, the words with the labels in
//! both languages, the arguments with the parameters, and the sample and the defaults with what the code reads.
//!
//! Pattern: Contract test - the files are the declaration, `fs_kernel_interfaces` the contract.

use std::collections::BTreeSet;

use fs_kernel_interfaces::forms::find_key;
use fs_table_service::{COMMANDS, FORMS, Limits, Sample};
use serde_json::Value;

const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");

fn commands() -> Vec<Value> {
    let root: Value = serde_json::from_str(COMMANDS).unwrap();
    root["commands"].as_array().unwrap().clone()
}

#[test]
fn the_forms_are_forms_of_the_contract_and_map_their_required_channels() {
    let forms: Value = serde_json::from_str(FORMS).unwrap();
    for f in forms.as_array().unwrap() {
        let key = format!(
            "{}@{}",
            f["name"].as_str().unwrap(),
            f["version"].as_str().unwrap()
        );
        let form = find_key(&key).unwrap_or_else(|| panic!("{key} is no form of the catalog"));
        for name in f["map"].as_object().unwrap().keys() {
            assert!(
                form.channel(name).is_some(),
                "{key}: `{name}` is no channel"
            );
        }
        for c in form.required() {
            assert!(
                f["map"].get(&c.name).is_some(),
                "{key}: `{}` is not mapped",
                c.name
            );
        }
    }
}

fn ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t']) && !l.trim().is_empty())
        .filter(|l| !l.starts_with("table.refusal.")) // the refusal words are checked against `problems.toml` in `problems.rs`
        .filter_map(|l| l.split_once(" = "))
        .inspect(|(id, word)| assert!(!word.trim().is_empty(), "empty text for {id}"))
        .map(|(id, _)| id.to_owned())
        .collect()
}

#[test]
fn the_words_pair_up_and_cover_every_label_of_the_commands() {
    let mut labels = BTreeSet::from(["table".to_owned()]);
    for c in commands() {
        labels.extend(c["label"].as_str().map(str::to_owned));
        for p in c["params"].as_array().unwrap() {
            for key in ["group", "hint", "label"] {
                labels.extend(p[key].as_str().map(str::to_owned));
            }
        }
    }
    for (language, text) in [("en", EN), ("de", DE)] {
        let words = ids(text);
        assert_eq!(
            labels.difference(&words).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: missing"
        );
        assert_eq!(
            words.difference(&labels).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: left over"
        );
    }
}

#[test]
fn the_arguments_a_command_takes_are_the_parameters_of_the_file() {
    let names = |k: &str| -> Vec<String> {
        let c = commands()
            .into_iter()
            .find(|c| c["capability"] == k)
            .unwrap();
        c["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["path"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names("table.record.list"), ["kind", "cursor", "limit"]);
    assert_eq!(names("table.record.get"), ["kind", "id"]);
    assert_eq!(names("table.record.add"), ["kind", "value.<field>"]);
    assert_eq!(names("table.record.edit"), ["kind", "id", "field", "value"]);
    assert_eq!(names("table.record.delete"), ["kind", "id"]);
    assert_eq!(names("table.kind.list"), Vec::<String>::new());
    assert_eq!(names("table.kind.get"), ["kind"]);
    assert_eq!(commands().len(), 7);
}

#[test]
fn the_sample_is_books_with_ten_records_and_a_weight_column() {
    let sample = Sample::standard().unwrap();
    assert_eq!(sample.len(), 10);
    assert_eq!(sample.kinds().len(), 1);
    let books = sample.kinds().iter().next().unwrap();
    let columns: Vec<&str> = books
        .columns()
        .iter()
        .map(fs_table_module::FieldName::as_str)
        .collect();
    assert_eq!(columns, ["title", "pages", "weight"]);
}

#[test]
fn the_defaults_are_data_and_read() {
    let limits = Limits::standard();
    assert_eq!(limits.page.of(0), 100);
    assert_eq!(limits.page.of(9_999), 500);
    assert!(limits.value.admits("short"));
}

#[test]
fn the_dimensions_are_data_read_through_the_unit_table() {
    use fs_kernel_types::{CheckedName as _, DimensionName, UcumTable};
    let registry =
        fs_table_service::read_dimensions(fs_table_service::DIMENSIONS, &UcumTable).unwrap();
    let mass = registry
        .get(&DimensionName::parse("mass").unwrap())
        .unwrap();
    assert!(mass.units().count() >= 2);
    // a unit of another dimension in the data is refused at load, not later
    let bad = "[[dimensions]]\nname = \"mass\"\nscale = \"linear\"\nrounding = \"half-even\"\nunits = [\"m\"]\n";
    assert!(fs_table_service::read_dimensions(bad, &UcumTable).is_err());
    let bad_word = bad
        .replace("half-even", "sideways")
        .replace("\"m\"", "\"g\"");
    assert!(fs_table_service::read_dimensions(&bad_word, &UcumTable).is_err());
}
