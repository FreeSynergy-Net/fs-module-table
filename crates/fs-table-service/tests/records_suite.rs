//! The read standard `Records`: the conformance suite of `fs-kernel-types-records` (22 rules) run over `TableRecords` with a
//! fixture that seeds each situation through the port and tells the rights of the person per record.
//!
//! Pattern: Fixture over a real store - the memory store behind `RecordPort` holds the records; `FixtureAccess` is the
//! `RecordAccess` that makes a record hidden, locked or unreadable for the situation.

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use fs_kernel_types::{CommandDescription, CommandKind, TypeDescription, Utc};
use fs_kernel_types_conformance::{Options, run};
use fs_kernel_types_records::suite::{Arrange, Facts, RecordsFixture, RecordsSuite};
use fs_kernel_types_records::{LockKind, RecordLock, Records, RecordsCode};
use fs_table_module::{
    FieldName, MemoryRecords, OneField, PageRequest, RawField, RawKind, RawValue, Record,
    RecordDraft, RecordKind, RecordPort,
};
use fs_table_service::{KindSet, RecordAccess, RowRights, TableRecords};

const KIND: &str = "Notes";
const LOCKER: &str = "urn:uuid:00000000-0000-7000-8000-0000000000aa";

/// Runs a future of the memory store, which never waits.
fn now<T>(future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the memory store waited"),
    }
}

fn field(name: &str, basic: &str) -> RawField {
    RawField {
        name: name.into(),
        basic: basic.into(),
        ..RawField::default()
    }
}

fn notes() -> RecordKind {
    let mut state = field("state", "choice");
    state.choices = vec!["todo".into(), "doing".into(), "done".into()];
    let mut title = field("title", "text");
    title.required = true;
    RecordKind::parse(&RawKind {
        name: KIND.into(),
        extends: Vec::new(),
        fields: vec![
            title,
            state,
            field("secret", "text"),
            field("body", "multilineText"),
        ],
    })
    .unwrap()
}

/// The rights of the situation, per record id.
#[derive(Default)]
struct FixtureAccess {
    rights: Mutex<BTreeMap<String, RowRights>>,
}

impl RecordAccess for FixtureAccess {
    fn over(&self, _kind: &RecordKind, record: &Record) -> RowRights {
        let rights = self.rights.lock().unwrap();
        rights
            .get(record.id.as_str())
            .cloned()
            .unwrap_or_else(|| RowRights::reading_all(&[]))
    }

    fn over_kind(&self, _kind: &RecordKind) -> Vec<String> {
        vec!["create".into(), "import".into()]
    }
}

struct TableFixture {
    kind: RecordKind,
    port: Arc<MemoryRecords>,
    access: Arc<FixtureAccess>,
    records: TableRecords,
    last: Option<Record>,
}

impl TableFixture {
    fn new() -> Self {
        let kind = notes();
        let port = Arc::new(MemoryRecords::new());
        let access = Arc::new(FixtureAccess::default());
        let records = TableRecords::new(
            port.clone(),
            KindSet::new().with(kind.clone()),
            access.clone(),
        );
        Self {
            kind,
            port,
            access,
            records,
            last: None,
        }
    }

    fn clear(&mut self) {
        let all = now(self.port.list(
            self.kind.name(),
            PageRequest {
                skip: 0,
                take: usize::MAX,
            },
        ))
        .unwrap();
        for record in all.items {
            now(self.port.delete(
                self.kind.name(),
                &record.id,
                record.revision,
                Utc::from_millis(1),
            ))
            .unwrap();
        }
        self.access.rights.lock().unwrap().clear();
        self.last = None;
    }

    fn put(&mut self, title: &str, state: &str, secret: Option<&str>) -> String {
        let mut draft = RecordDraft::new()
            .with(FieldName::parse("title").unwrap(), RawValue::typed(title))
            .with(FieldName::parse("state").unwrap(), RawValue::typed(state));
        if let Some(s) = secret {
            draft = draft.with(FieldName::parse("secret").unwrap(), RawValue::typed(s));
        }
        let record = now(self.port.add(&self.kind, draft, Utc::from_millis(1))).unwrap();
        let id = record.id.as_str().to_owned();
        self.last = Some(record);
        id
    }

    fn rights(&self, id: &str, rights: RowRights) {
        self.access.rights.lock().unwrap().insert(id.into(), rights);
    }
}

fn lock() -> RecordLock {
    RecordLock {
        kind: LockKind::Claimed,
        by: Some(LOCKER.into()),
        until_ms: Some(1_800_000_000_000),
        reason: None,
    }
}

impl RecordsFixture for TableFixture {
    fn records(&self) -> &dyn Records {
        &self.records
    }

    fn types(&self) -> Vec<TypeDescription> {
        let mut d = self.kind.description().clone();
        d = d
            .command(CommandDescription::new(
                "edit",
                CommandKind::Change,
                "note.edit",
            ))
            .command(
                CommandDescription::new("archive", CommandKind::Change, "note.archive")
                    .unsupported(),
            )
            .command(CommandDescription::new(
                "delete",
                CommandKind::Delete,
                "note.delete",
            ))
            .command(CommandDescription::new(
                "create",
                CommandKind::Create,
                "note.create",
            ))
            .command(
                CommandDescription::new("import", CommandKind::Other, "note.import").unsupported(),
            )
            .command(CommandDescription::new(
                "export",
                CommandKind::Other,
                "note.export",
            ));
        vec![d]
    }

    fn arrange(&mut self, situation: Arrange) -> Option<Facts> {
        self.clear();
        let titles = ["alpha", "beta", "gamma", "delta", "epsilon"];
        let mut values = Vec::new();
        let mut ids: Vec<String> = match situation {
            Arrange::Five => titles
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    values.push((*t).to_owned());
                    self.put(t, if i % 2 == 0 { "todo" } else { "doing" }, None)
                })
                .collect(),
            Arrange::Ties => (0..3).map(|_| self.put("same", "todo", None)).collect(),
            Arrange::Hidden => {
                let id = self.put("open", "todo", Some("s3cr3t"));
                self.rights(&id, RowRights::reading_all(&[]).hiding("secret"));
                vec![id]
            }
            Arrange::Locked => {
                let id = self.put("held", "doing", None);
                self.rights(&id, RowRights::reading_all(&[]).locked(lock()));
                vec![id]
            }
            Arrange::Unreadable => {
                let hidden = self.put("not yours", "todo", None);
                self.rights(&hidden, RowRights::unreadable());
                vec![hidden, self.put("yours", "todo", None)]
            }
            Arrange::Rights => {
                let free = self.put("mine", "todo", None);
                let held = self.put("held", "doing", None);
                self.rights(&free, RowRights::reading_all(&["edit", "archive"]));
                self.rights(
                    &held,
                    RowRights::reading_all(&["edit", "archive"]).locked(lock()),
                );
                vec![free, held]
            }
            _ => return None,
        };
        if situation == Arrange::Ties {
            ids.sort();
        }
        Some(Facts {
            data_type: KIND.into(),
            scope: None,
            ids,
            text: "title".into(),
            probe: if situation == Arrange::Hidden {
                "s3cr3t"
            } else {
                "alpha"
            }
            .into(),
            hidden: "secret".into(),
            grouping: "state".into(),
            values,
            right_command: "archive".into(),
            type_command: "import".into(),
            no_right_command: "delete".into(),
            no_right_type_command: "export".into(),
        })
    }

    fn touch(&mut self) -> bool {
        let Some(record) = self.last.clone() else {
            return false;
        };
        let one = OneField {
            field: FieldName::parse("title").unwrap(),
            value: RawValue::typed("changed by someone else"),
        };
        now(self.port.edit(
            &self.kind,
            &record.id,
            record.revision,
            one,
            Utc::from_millis(2),
        ))
        .is_ok()
    }
}

/// All rules of the read standard hold for the table module, none skipped.
#[tokio::test(flavor = "current_thread")]
async fn the_standard_suite_is_conformant() {
    let r = run(&RecordsSuite, &mut TableFixture::new(), &Options::default()).await;
    assert!(r.is_conformant(), "{:?}", r.failures);
    assert_eq!(r.checked, 22);
    assert_eq!(r.skipped.len(), 0, "{:?}", r.skipped);
}

/// Unknown kind is `unknown-type`, not an empty answer.
#[tokio::test(flavor = "current_thread")]
async fn an_unknown_kind_is_a_code() {
    let fixture = TableFixture::new();
    let got = fixture.records.shape("Nothing").await;
    assert_eq!(got.unwrap_err().code(), RecordsCode::UnknownType);
}
