//! The pages of the module: the rows of one kind (or of the kinds) and one record.
//!
//! Pattern: Adapter (Projection) - what `page` answers, read from the port `RecordPort` and the kinds; the cursor is the number of
//! records skipped.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::{Page, PageQuery, Refusal, kinds};
use fs_table_module::{PageRequest, RecordId, RecordPort};

use crate::core::TableCore;
use crate::errors::refusal_of;
use crate::forms::{COMMAND_RECORD_ADD, SCOPE_KINDS, refuse};
use crate::rows::{kind_row, row};

impl<P: RecordPort + 'static> TableCore<P> {
    fn cursor(q: &PageQuery) -> Result<usize, Refusal> {
        match q.cursor.trim() {
            "" => Ok(0),
            c => c.parse::<usize>().map_err(|_| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    "cursor: is the cursor of a page before",
                )
            }),
        }
    }

    fn kinds_page(&self) -> Page {
        let mut page = Page::default();
        page.records = self.kinds.iter().map(kind_row).collect();
        page.total = Some(self.kinds.len() as u64);
        page
    }

    pub(crate) async fn rows_page(&self, q: &PageQuery) -> Result<Page, Refusal> {
        if q.scope.is_empty() || q.scope == SCOPE_KINDS {
            return Ok(self.kinds_page());
        }
        let kind = self.kinds.resolve(&q.scope).map_err(|_| {
            refuse(
                kinds::UNKNOWN_SCOPE,
                "the rows of this module have a kind name as scope, or \"kinds\"",
            )
        })?;
        let skip = Self::cursor(q)?;
        let listed = self
            .records
            .list(
                kind.name(),
                PageRequest {
                    skip,
                    take: self.limits.page.of(q.limit),
                },
            )
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + listed.items.len();
        let mut page = Page::default();
        page.records = listed.items.iter().map(|r| row(kind, r)).collect();
        page.total = Some(listed.total as u64);
        if next < listed.total {
            page.next = next.to_string();
        }
        page.may = vec![COMMAND_RECORD_ADD.to_owned()];
        Ok(page)
    }

    pub(crate) async fn record_page(&self, scope: &str) -> Result<Page, Refusal> {
        let (kind, id) = scope.split_once('/').ok_or_else(|| {
            refuse(
                kinds::UNKNOWN_SCOPE,
                "the scope of single-record is Kind/id",
            )
        })?;
        let kind = self.kinds.resolve(kind)?;
        let found = self
            .records
            .get(kind.name(), &RecordId::read(id))
            .await
            .map_err(|e| refusal_of(&e))?;
        let mut page = Page::default();
        page.records = vec![row(kind, &found)];
        page.total = Some(1);
        Ok(page)
    }
}
