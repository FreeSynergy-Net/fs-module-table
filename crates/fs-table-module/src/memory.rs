//! The records in memory.
//!
//! Pattern: Repository (in memory) - the first store and the one the tests use; it makes the same promises as any other.

use std::sync::Mutex;

use async_trait::async_trait;
use fs_kernel_types::{BasicRules, KindName, Revision, Utc};

use crate::{
    Change, ChangeCursor, ChangeKind, ChangePage, OneField, PageRequest, Record, RecordDraft,
    RecordId, RecordKind, RecordPage, RecordPort, StoreProblem,
};

/// Records in a `Vec`, in the order they were made, and the log of their changes.
pub struct MemoryRecords {
    rules: BasicRules,
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    made: u64,
    all: Vec<Record>,
    log: Vec<Change>,
}

impl Inner {
    fn note(&mut self, record: &Record, what: ChangeKind, at: Utc) {
        let n = u64::try_from(self.log.len()).map_or(u64::MAX, |n| n + 1);
        self.log.push(Change {
            at_cursor: ChangeCursor::after(n),
            kind: record.kind.clone(),
            record: record.id.clone(),
            what,
            revision: record.revision,
            at,
        });
    }

    fn position(&self, kind: &KindName, id: &RecordId) -> Result<usize, StoreProblem> {
        self.all
            .iter()
            .position(|r| r.id == *id && r.kind == *kind)
            .ok_or_else(|| StoreProblem::NotFound(id.clone()))
    }
}

impl MemoryRecords {
    /// An empty store checking with the standard rules (a field that declares a dimension is refused until [`Self::with_rules`] brings the registry).
    #[must_use]
    pub fn new() -> Self {
        Self::with_rules(BasicRules::standard())
    }

    /// An empty store checking with `rules` (for example with the dimension registry).
    #[must_use]
    pub fn with_rules(rules: BasicRules) -> Self {
        Self {
            rules,
            inner: Mutex::new(Inner::default()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Default for MemoryRecords {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RecordPort for MemoryRecords {
    async fn list(&self, kind: &KindName, page: PageRequest) -> Result<RecordPage, StoreProblem> {
        let inner = self.lock();
        let of_kind = || inner.all.iter().filter(|r| r.kind == *kind);
        Ok(RecordPage {
            items: of_kind().skip(page.skip).take(page.take).cloned().collect(),
            total: of_kind().count(),
        })
    }

    async fn get(&self, kind: &KindName, id: &RecordId) -> Result<Record, StoreProblem> {
        let inner = self.lock();
        let at = inner.position(kind, id)?;
        Ok(inner.all[at].clone())
    }

    async fn add(
        &self,
        kind: &RecordKind,
        draft: RecordDraft,
        at: Utc,
    ) -> Result<Record, StoreProblem> {
        let values = kind
            .admit(&self.rules, &draft)
            .map_err(StoreProblem::Refused)?;
        let mut inner = self.lock();
        inner.made += 1;
        let record = Record {
            id: RecordId::made(inner.made),
            kind: kind.name().clone(),
            values,
            revision: Revision(1),
            updated: at,
        };
        inner.all.push(record.clone());
        inner.note(&record, ChangeKind::Added, at);
        Ok(record)
    }

    async fn edit(
        &self,
        kind: &RecordKind,
        id: &RecordId,
        expect: Revision,
        one: OneField,
        at: Utc,
    ) -> Result<Record, StoreProblem> {
        let mut inner = self.lock();
        let index = inner.position(kind.name(), id)?;
        let value = kind
            .admit_field(&self.rules, &one.field, &one.value)
            .map_err(|issue| StoreProblem::Refused(vec![issue]))?;
        let current = inner.all[index].revision;
        if current != expect {
            return Err(StoreProblem::Conflict { current });
        }
        let found = &mut inner.all[index];
        match value {
            Some(v) => {
                found.values.insert(one.field, vec![v]);
            }
            None => {
                found.values.remove(&one.field);
            }
        }
        found.revision = Revision(current.0 + 1);
        found.updated = at;
        let record = found.clone();
        inner.note(&record, ChangeKind::Edited, at);
        Ok(record)
    }

    async fn delete(
        &self,
        kind: &KindName,
        id: &RecordId,
        expect: Revision,
        at: Utc,
    ) -> Result<(), StoreProblem> {
        let mut inner = self.lock();
        let index = inner.position(kind, id)?;
        let current = inner.all[index].revision;
        if current != expect {
            return Err(StoreProblem::Conflict { current });
        }
        let gone = inner.all.remove(index);
        inner.note(&gone, ChangeKind::Deleted, at);
        Ok(())
    }

    async fn changes(
        &self,
        kind: &KindName,
        since: ChangeCursor,
        take: usize,
    ) -> Result<ChangePage, StoreProblem> {
        let inner = self.lock();
        let items: Vec<Change> = inner
            .log
            .iter()
            .filter(|c| c.at_cursor > since && c.kind == *kind)
            .take(take)
            .cloned()
            .collect();
        let next = items.last().map_or(since, |c| c.at_cursor);
        Ok(ChangePage { items, next })
    }
}
