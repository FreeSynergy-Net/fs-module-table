//! The refusals of the table service as rows of the kit: what the door answers for what the module cannot take, with nothing changed.
//!
//! Pattern: Scenario test - the same real `Guarded<TableCore>` as `service.rs`; every row names the refusal word it expects.
#![cfg(unix)]

mod common;

use common::{invoke, me, page_with, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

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
async fn a_value_longer_than_the_module_takes_is_refused_and_nothing_changes() {
    connected!(s, {
        let long = "x".repeat(100_000);
        let args = [
            ("kind", "Books"),
            ("field", "title"),
            ("value", long.as_str()),
        ];
        let said = invoke(s, "table.record.edit", "Books/record-1", &args, "1").await;
        assert!(said.failed, "{said:?}");
        assert_eq!(said.kind, "form-source-too-large");
        let open = page_with(s, RECORD, "Books/record-1", "", 0).await.unwrap();
        assert_eq!(open.rows[0].3, "1", "the revision did not move");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn an_unknown_record_and_an_unknown_kind_are_refused() {
    connected!(s, {
        let args = [("kind", "Books"), ("field", "title"), ("value", "x")];
        let said = invoke(s, "table.record.edit", "Books/nobody", &args, "1").await;
        assert!(said.failed, "{said:?}");
        assert_eq!(said.kind, "form-source-unknown-record");
        let args = [("kind", "Nothing"), ("field", "title"), ("value", "x")];
        let said = invoke(s, "table.record.add", "", &args, "").await;
        assert!(said.failed, "{said:?}");
        assert_eq!(said.kind, "form-source-bad-arguments");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_command_the_module_does_not_have_is_refused() {
    connected!(s, {
        let said = invoke(s, "table.kind.create", "", &[], "").await;
        assert!(said.failed, "{said:?}");
        assert_eq!(said.kind, "form-source-unknown-command");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_record_deleted_twice_is_refused_the_second_time() {
    connected!(s, {
        let args = [("kind", "Books")];
        let first = invoke(s, "table.record.delete", "Books/record-1", &args, "1").await;
        assert!(!first.failed, "{first:?}");
        let second = invoke(s, "table.record.delete", "Books/record-1", &args, "1").await;
        assert!(second.failed, "{second:?}");
        assert_eq!(second.kind, "form-source-unknown-record");
    });
}
