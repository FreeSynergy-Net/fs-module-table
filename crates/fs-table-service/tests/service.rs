//! The table service end to end: the sample table, a cell edit with its revision, the refusal per field, add and delete, a bot at the door.
//!
//! Pattern: Scenario test - a real `Guarded<TableCore>` over the memory store with the sample data, called over the socket like a frontend.
#![cfg(unix)]

mod common;

use common::{field, invoke, me, page_with, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{AllBots, OsUserIsPerson};
use fs_table_service::FieldFinding;
use tokio::task::LocalSet;

const ROWS: &str = "rows@1.0.0";
const RECORD: &str = "single-record@1.2.0";

macro_rules! connected {
    ($s:ident, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

#[tokio::test(flavor = "current_thread")]
async fn the_sample_table_shows_ten_books_with_their_columns() {
    connected!(s, {
        let list = page_with(s, ROWS, "Books", "", 0).await.unwrap();
        assert_eq!(list.total, Some(10));
        assert_eq!(list.rows.len(), 10);
        assert_eq!(list.may, ["table.record.add"]);
        let first = &list.rows[0];
        assert_eq!(first.0, "Books/record-1");
        assert_eq!(field(first, "label"), "Pride and Prejudice");
        assert_eq!(field(first, "field.title"), "Pride and Prejudice");
        assert_eq!(field(first, "field.pages"), "432");
        assert_eq!(field(first, "field.weight"), "450 ucum:g");
        assert_eq!(field(&list.rows[4], "field.weight"), "");
        assert_eq!(first.1, ["table.record.edit", "table.record.delete"]);
        assert_eq!(first.3, "1");
        let kinds = page_with(s, ROWS, "kinds", "", 0).await.unwrap();
        assert_eq!(kinds.total, Some(1));
        assert_eq!(field(&kinds.rows[0], "field.pages"), "integer");
        let one = invoke(s, "table.kind.get", "", &[("kind", "Books")], "").await;
        assert_eq!(
            (one.text.as_str(), one.record.as_str()),
            ("kind-found", "Books")
        );
        let none = invoke(s, "table.kind.get", "", &[("kind", "Films")], "").await;
        assert_eq!(none.kind, "form-source-unknown-kind");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_cell_edit_saves_with_the_revision_and_a_stale_one_is_a_conflict() {
    connected!(s, {
        let args = [("kind", "Books"), ("field", "pages"), ("value", "433")];
        let edited = invoke(s, "table.record.edit", "Books/record-1", &args, "1").await;
        assert!(!edited.failed, "{edited:?}");
        assert_eq!(edited.text, "record-edited");
        let open = page_with(s, RECORD, "Books/record-1", "", 0).await.unwrap();
        assert_eq!(field(&open.rows[0], "field.pages"), "433");
        assert_eq!(open.rows[0].3, "2");
        let stale = invoke(s, "table.record.edit", "Books/record-1", &args, "1").await;
        assert_eq!(stale.kind, "form-source-conflict");
        let none = invoke(s, "table.record.edit", "Books/record-1", &args, "").await;
        assert!(none.failed, "{none:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_value_the_kind_does_not_admit_is_refused_on_its_field() {
    connected!(s, {
        let bad = invoke(
            s,
            "table.record.edit",
            "Books/record-1",
            &[("field", "pages"), ("value", "many"), ("kind", "Books")],
            "1",
        )
        .await;
        assert_eq!(bad.kind, "form-source-invalid");
        let found = FieldFinding::read(&bad.detail);
        assert_eq!(found.len(), 1, "{bad:?}");
        assert_eq!(found[0].field(), "pages");
        assert_ne!(found[0].code(), "");
        // clearing the required title is refused too; nothing was changed
        let clear = invoke(
            s,
            "table.record.edit",
            "Books/record-1",
            &[("field", "title"), ("value", " ")],
            "1",
        )
        .await;
        assert_eq!(FieldFinding::read(&clear.detail)[0].code(), "missing");
        let open = page_with(s, RECORD, "Books/record-1", "", 0).await.unwrap();
        assert_eq!(open.rows[0].3, "1");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_row_is_added_and_deleted_and_the_findings_name_every_field() {
    connected!(s, {
        let refused = invoke(
            s,
            "table.record.add",
            "",
            &[("kind", "Books"), ("value.pages", "x")],
            "",
        )
        .await;
        let found = FieldFinding::read(&refused.detail);
        let fields: Vec<&str> = found.iter().map(FieldFinding::field).collect();
        assert!(
            fields.contains(&"title") && fields.contains(&"pages"),
            "{refused:?}"
        );
        assert_eq!(
            page_with(s, ROWS, "Books", "", 0).await.unwrap().total,
            Some(10)
        );

        let made = invoke(
            s,
            "table.record.add",
            "",
            &[
                ("kind", "Books"),
                ("value.title", " Emma "),
                ("value.pages", "474"),
            ],
            "",
        )
        .await;
        assert!(!made.failed, "{made:?}");
        assert_eq!(made.record, "Books/record-11");
        let list = page_with(s, ROWS, "Books", "", 0).await.unwrap();
        assert_eq!(list.total, Some(11));
        let gone = invoke(s, "table.record.delete", &made.record, &[], "1").await;
        assert!(!gone.failed, "{gone:?}");
        assert_eq!(
            page_with(s, ROWS, "Books", "", 0).await.unwrap().total,
            Some(10)
        );
        let again = invoke(s, "table.record.get", &made.record, &[], "").await;
        assert_eq!(again.kind, "form-source-unknown-record");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_list_is_paged_by_the_cursor() {
    connected!(s, {
        let first = page_with(s, ROWS, "Books", "", 4).await.unwrap();
        assert_eq!(first.rows.len(), 4);
        assert_eq!(first.next, "4");
        let last = page_with(s, ROWS, "Books", "8", 4).await.unwrap();
        assert_eq!((last.rows.len(), last.next.as_str()), (2, ""));
        let count = invoke(
            s,
            "table.record.list",
            "",
            &[("kind", "Books"), ("limit", "4")],
            "",
        )
        .await;
        assert_eq!(
            (count.text.as_str(), count.record.as_str()),
            ("record-list:4:more", "4")
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_is_refused_at_the_door() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let made = invoke(
                &c.client,
                "table.record.add",
                "",
                &[("kind", "Books"), ("value.title", "X")],
                "",
            )
            .await;
            assert!(
                made.failed && made.kind == "form-source-forbidden",
                "{made:?}"
            );
            assert!(page_with(&c.client, ROWS, "Books", "", 0).await.is_err());
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_weight_is_a_measure_of_the_mass_dimension() {
    connected!(s, {
        let ok = invoke(
            s,
            "table.record.edit",
            "Books/record-1",
            &[
                ("field", "weight"),
                ("value", " 450  ucum:kg "),
                ("kind", "Books"),
            ],
            "1",
        )
        .await;
        assert!(!ok.failed, "{ok:?}");
        let list = page_with(s, ROWS, "Books", "", 0).await.unwrap();
        assert_eq!(field(&list.rows[0], "field.weight"), "450 ucum:kg");
        // a length, a currency and a unit nobody knows are refused on the field, typed
        for (value, code) in [
            ("3 ucum:m", "quantity.wrong-dimension"),
            ("3 iso4217:EUR", "quantity.wrong-dimension"),
            ("3 ucum:nonesuch", "quantity.wrong-dimension"),
        ] {
            let bad = invoke(
                s,
                "table.record.edit",
                "Books/record-1",
                &[("field", "weight"), ("value", value), ("kind", "Books")],
                "2",
            )
            .await;
            assert_eq!(bad.kind, "form-source-invalid", "{value}");
            let found = FieldFinding::read(&bad.detail);
            assert_eq!(found.len(), 1, "{value}: {bad:?}");
            assert_eq!(
                (found[0].field(), found[0].code()),
                ("weight", code),
                "{value}"
            );
        }
        // not even a measure
        let bare = invoke(
            s,
            "table.record.edit",
            "Books/record-1",
            &[("field", "weight"), ("value", "heavy"), ("kind", "Books")],
            "2",
        )
        .await;
        assert_eq!(bare.kind, "form-source-invalid");
        // add checks the weight too; clearing an optional weight is fine
        let add = invoke(
            s,
            "table.record.add",
            "",
            &[
                ("kind", "Books"),
                ("value.title", "X"),
                ("value.weight", "3 ucum:m"),
            ],
            "",
        )
        .await;
        assert_eq!(add.kind, "form-source-invalid");
        let clear = invoke(
            s,
            "table.record.edit",
            "Books/record-1",
            &[("field", "weight"), ("value", " "), ("kind", "Books")],
            "2",
        )
        .await;
        assert!(!clear.failed, "{clear:?}");
    });
}
