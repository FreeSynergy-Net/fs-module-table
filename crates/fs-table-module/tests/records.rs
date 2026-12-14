//! The kind parser and the memory store behind the port `RecordPort`.
//!
//! Pattern: Specification (tests).

use fs_kernel_types::{BasicType, RecordProblem, Revision, TypeProblem, Utc};
use fs_table_module::{
    ChangeCursor, ChangeKind, FieldName, KindProblem, MemoryRecords, OneField, PageRequest,
    RawField, RawKind, RawValue, RecordDraft, RecordKind, RecordPort, StoreProblem,
};

fn field(name: &str, basic: &str, required: bool) -> RawField {
    RawField {
        name: name.to_owned(),
        basic: basic.to_owned(),
        required,
        ..RawField::default()
    }
}

fn books_raw() -> RawKind {
    RawKind {
        name: "Books".to_owned(),
        extends: vec![],
        fields: vec![
            field("title", "text", true),
            field("pages", "integer", false),
        ],
    }
}

fn books() -> RecordKind {
    RecordKind::parse(&books_raw()).expect("a valid kind")
}

fn name(text: &str) -> FieldName {
    FieldName::parse(text).expect("a field name")
}

fn draft(title: &str, pages: &str) -> RecordDraft {
    RecordDraft::new()
        .with(name("title"), RawValue::typed(title))
        .with(name("pages"), RawValue::typed(pages))
}

fn now() -> Utc {
    Utc::from_millis(1_000)
}

#[test]
fn a_kind_refuses_system_names_other_parents_and_bad_fields() {
    let mut raw = books_raw();
    raw.name = "Document".to_owned();
    assert!(matches!(
        RecordKind::parse(&raw),
        Err(KindProblem::SystemName(_))
    ));
    let mut raw = books_raw();
    raw.extends = vec!["CreativeWork".to_owned()];
    assert_eq!(RecordKind::parse(&raw), Err(KindProblem::ExtendsOther));
    let mut raw = books_raw();
    raw.extends = vec!["Object".to_owned()];
    assert!(RecordKind::parse(&raw).is_ok());
    let mut raw = books_raw();
    raw.fields[1].basic = "numberish".to_owned();
    assert_eq!(
        RecordKind::parse(&raw),
        Err(KindProblem::UnknownBasicType { index: 1 })
    );
    let mut raw = books_raw();
    raw.fields[0].name = "Bad Name".to_owned();
    assert_eq!(
        RecordKind::parse(&raw),
        Err(KindProblem::BadFieldName {
            index: 0,
            why: TypeProblem::Character
        })
    );
    raw = books_raw();
    raw.fields.push(field("title", "text", false));
    assert!(matches!(
        RecordKind::parse(&raw),
        Err(KindProblem::DuplicateField(_))
    ));
}

#[tokio::test]
async fn add_edit_delete_and_the_changes_feed() {
    let (kind, store) = (books(), MemoryRecords::new());
    let added = store
        .add(&kind, draft("Dune", "612"), now())
        .await
        .expect("added");
    assert_eq!(added.revision, Revision(1));
    let edited = store
        .edit(
            &kind,
            &added.id,
            Revision(1),
            OneField {
                field: name("pages"),
                value: RawValue::typed("700"),
            },
            now(),
        )
        .await
        .expect("edited");
    assert_eq!(edited.revision, Revision(2));
    let pages = &edited.values[&name("pages")][0];
    assert_eq!(
        (pages.canonical(), pages.basic()),
        ("700", BasicType::Integer)
    );
    let page = store
        .list(kind.name(), PageRequest { skip: 0, take: 10 })
        .await
        .expect("list");
    assert_eq!(page.total, 1);
    store
        .delete(kind.name(), &added.id, Revision(2), now())
        .await
        .expect("deleted");
    assert!(matches!(
        store.get(kind.name(), &added.id).await,
        Err(StoreProblem::NotFound(_))
    ));
    let feed = store
        .changes(kind.name(), ChangeCursor::START, 10)
        .await
        .expect("changes");
    let seen: Vec<ChangeKind> = feed.items.iter().map(|c| c.what).collect();
    assert_eq!(
        seen,
        [ChangeKind::Added, ChangeKind::Edited, ChangeKind::Deleted]
    );
    let after = store
        .changes(kind.name(), feed.next, 10)
        .await
        .expect("changes");
    assert_eq!(after.items.len(), 0);
}

#[tokio::test]
async fn a_bad_whole_number_is_refused_per_field() {
    let (kind, store) = (books(), MemoryRecords::new());
    let Err(StoreProblem::Refused(issues)) = store.add(&kind, draft("Dune", "many"), now()).await
    else {
        panic!("a text is no whole number");
    };
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].field, "pages");
    assert!(matches!(issues[0].problem, RecordProblem::Value(_)));
    let Err(StoreProblem::Refused(missing)) = store.add(&kind, draft("", "5"), now()).await else {
        panic!("title is required");
    };
    assert_eq!(missing[0].problem, RecordProblem::Missing);
}

#[tokio::test]
async fn a_stale_revision_is_a_conflict_and_changes_nothing() {
    let (kind, store) = (books(), MemoryRecords::new());
    let added = store
        .add(&kind, draft("Dune", "612"), now())
        .await
        .expect("added");
    let one = |v: &str| OneField {
        field: name("title"),
        value: RawValue::typed(v),
    };
    store
        .edit(&kind, &added.id, Revision(1), one("Dune II"), now())
        .await
        .expect("first edit");
    let stale = store
        .edit(&kind, &added.id, Revision(1), one("Other"), now())
        .await;
    assert_eq!(
        stale,
        Err(StoreProblem::Conflict {
            current: Revision(2)
        })
    );
    let now_stored = store.get(kind.name(), &added.id).await.expect("get");
    assert_eq!(now_stored.values[&name("title")][0].canonical(), "Dune II");
}

#[tokio::test]
async fn a_measure_field_with_a_dimension_is_refused_without_a_registry() {
    let mut raw = books_raw();
    raw.fields.push(RawField {
        dimension: Some("mass".to_owned()),
        ..field("weight", "measure", false)
    });
    let kind = RecordKind::parse(&raw).expect("a kind with a dimension");
    let store = MemoryRecords::new();
    let with_weight = draft("Dune", "612").with(name("weight"), RawValue::typed("500 ucum:g"));
    let Err(StoreProblem::Refused(issues)) = store.add(&kind, with_weight, now()).await else {
        panic!("fail closed: no dimension registry");
    };
    assert_eq!(issues[0].problem, RecordProblem::DimensionUnknown);
}
