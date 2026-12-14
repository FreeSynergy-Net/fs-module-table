//! The read standard `Records` for the kinds of the table module.
//!
//! Pattern: Adapter (Repository, read side) - the records of a kind are read through the port `RecordPort`, the person's rights
//! come from a `RecordAccess`, and the query engine (filter, sort, page, group, search) is the one of `fs_kernel_types_records`,
//! not a copy of it: each call builds the readable rows of the kind and lets the standard's `MemoryRecords` answer. The state of
//! a query and the generation are the position in the change log of the store, so they move with every write of anyone.

use std::sync::Arc;

use fs_kernel_types_records::coded::Coded;
use fs_kernel_types_records::{
    GroupSet, Limits, MemoryRecords, Pending, QueryChanges, RecordPage, RecordQuery, Records,
    RecordsCode, Row, Shape, keys,
};
use fs_table_module::{ChangeCursor, PageRequest, Record, RecordKind, RecordPort};

use crate::access::RecordAccess;
use crate::kinds::KindSet;
use crate::table_shape::shape_of;

/// How many records one read of the store takes.
const READ_BATCH: usize = 500;

/// The records of the kinds of the module, as the asking person.
pub struct TableRecords {
    port: Arc<dyn RecordPort>,
    kinds: KindSet,
    access: Arc<dyn RecordAccess>,
    limits: Limits,
}

/// The readable rows of one kind now, and the state they were read at.
struct Snapshot {
    rows: MemoryRecords,
    state: u64,
}

impl TableRecords {
    /// The records of `kinds` in `port`, with the rights `access` tells.
    #[must_use]
    pub fn new(port: Arc<dyn RecordPort>, kinds: KindSet, access: Arc<dyn RecordAccess>) -> Self {
        Self {
            port,
            kinds,
            access,
            limits: Limits::default(),
        }
    }

    /// Other limits.
    #[must_use]
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    fn kind(&self, data_type: &str) -> Result<&RecordKind, Coded<RecordsCode>> {
        self.kinds
            .named(data_type)
            .ok_or_else(|| Coded::new(RecordsCode::UnknownType).with_text(keys::TYPE, data_type))
    }

    fn unavailable(_why: &fs_table_module::StoreProblem) -> Coded<RecordsCode> {
        Coded::new(RecordsCode::Unavailable).with_text(keys::CAUSE, "store")
    }

    /// The number of the last change of the log: it differs after every write.
    async fn state_of(&self, kind: &RecordKind) -> Result<u64, Coded<RecordsCode>> {
        let mut at = ChangeCursor::START;
        loop {
            let page = self
                .port
                .changes(kind.name(), at, READ_BATCH)
                .await
                .map_err(|why| Self::unavailable(&why))?;
            if page.items.is_empty() {
                return Ok(at.number());
            }
            at = page.next;
        }
    }

    async fn all_records(&self, kind: &RecordKind) -> Result<Vec<Record>, Coded<RecordsCode>> {
        let mut all = Vec::new();
        loop {
            let page = self
                .port
                .list(
                    kind.name(),
                    PageRequest {
                        skip: all.len(),
                        take: READ_BATCH,
                    },
                )
                .await
                .map_err(|why| Self::unavailable(&why))?;
            let got = page.items.len();
            all.extend(page.items);
            if got == 0 || all.len() >= page.total {
                return Ok(all);
            }
        }
    }

    async fn snapshot(&self, data_type: &str) -> Result<Snapshot, Coded<RecordsCode>> {
        let kind = self.kind(data_type)?;
        let state = self.state_of(kind).await?;
        let shape = shape_of(kind, self.access.over_kind(kind));
        let rows = MemoryRecords::new(kind.description().clone(), shape, Vec::new())
            .with_limits(self.limits);
        for record in self.all_records(kind).await? {
            let rights = self.access.over(kind, &record);
            let mut row = Row::new(record.id.as_str());
            for (field, values) in &record.values {
                let texts = values.iter().map(|v| v.canonical().to_owned()).collect();
                row.values.insert(field.as_str().to_owned(), texts);
            }
            row.readable = rights.is_readable();
            row.hidden = rights.hidden().to_vec();
            row.lock = rights.lock().cloned();
            row.may = rights.may().to_vec();
            rows.push(row);
        }
        Ok(Snapshot { rows, state })
    }

    fn state_text(state: u64) -> String {
        format!("g:{state}")
    }
}

impl Records for TableRecords {
    fn limits(&self) -> Limits {
        self.limits
    }

    fn shape(&self, data_type: &str) -> Pending<'_, Shape> {
        let data_type = data_type.to_owned();
        Box::pin(async move {
            let kind = self.kind(&data_type)?;
            Ok(shape_of(kind, self.access.over_kind(kind)))
        })
    }

    fn find(&self, query: &RecordQuery) -> Pending<'_, RecordPage> {
        let query = query.clone();
        Box::pin(async move {
            let snap = self.snapshot(&query.data_type).await?;
            let mut page = snap.rows.find(&query).await?;
            page.state = Self::state_text(snap.state);
            Ok(page)
        })
    }

    fn get(
        &self,
        data_type: &str,
        id: &str,
        fields: &[Vec<String>],
    ) -> Pending<'_, Option<fs_kernel_types_records::RecordView>> {
        let (data_type, id, fields) = (data_type.to_owned(), id.to_owned(), fields.to_vec());
        Box::pin(async move {
            let snap = self.snapshot(&data_type).await?;
            snap.rows.get(&data_type, &id, &fields).await
        })
    }

    fn groups(
        &self,
        data_type: &str,
        grouping: &str,
        scope: Option<&str>,
    ) -> Pending<'_, GroupSet> {
        let (data_type, grouping, scope) = (
            data_type.to_owned(),
            grouping.to_owned(),
            scope.map(str::to_owned),
        );
        Box::pin(async move {
            let snap = self.snapshot(&data_type).await?;
            let mut set = snap
                .rows
                .groups(&data_type, &grouping, scope.as_deref())
                .await?;
            set.revision = snap.state;
            Ok(set)
        })
    }

    fn generation(&self, data_type: &str, _scope: Option<&str>) -> Pending<'_, u64> {
        let data_type = data_type.to_owned();
        Box::pin(async move { self.state_of(self.kind(&data_type)?).await })
    }

    fn changes(&self, query: &RecordQuery, since_state: &str) -> Pending<'_, QueryChanges> {
        let (query, since) = (query.clone(), since_state.to_owned());
        Box::pin(async move {
            let page = self.find(&query).await?;
            if page.state != since {
                return Err(Coded::new(RecordsCode::CannotCalculateChanges));
            }
            Ok(QueryChanges {
                old_state: since,
                new_state: page.state,
                removed: Vec::new(),
                added: Vec::new(),
                total: page.total,
            })
        })
    }
}
