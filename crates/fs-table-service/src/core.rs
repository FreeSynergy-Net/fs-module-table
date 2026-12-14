//! The table module as a `ModuleCore` for `fs_rpc::Guarded`: the forms `rows` and `single-record`, and the commands `table.record.list`,
//! `table.record.get`, `table.record.add`, `table.record.edit`, `table.record.delete`, `table.kind.list`, `table.kind.get`, and nothing else.
//!
//! Pattern: Adapter - binds `FormSource` (`page`, `invoke`) to the port `RecordPort` (generic, so the memory store runs the very same
//! core and the object-model store can stand in its place). The order check -> change -> report stands once in `Guarded<TableCore>`.
//! Deviation: nothing can be taken back yet (the trash over the activity log): `changes` is empty and `command_of` names nothing, so
//! the door answers `unknown-change` to every revert; the change log of the port is kept for the day the feed can carry it. Rights are
//! asked by `Guarded` and, once more before any read of the store, by `page`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef, kinds,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_module::{CommandKind, declaration, read_commands};
use fs_kernel_types::Utc;
use fs_table_module::RecordPort;

use crate::catalog::COMMANDS;
use crate::forms::{
    COMMAND_KIND_GET, COMMAND_KIND_LIST, COMMAND_RECORD_ADD, COMMAND_RECORD_DELETE,
    COMMAND_RECORD_EDIT, COMMAND_RECORD_GET, COMMAND_RECORD_LIST, LEVEL, PROVIDER, Served, refuse,
    served,
};
use crate::kinds::KindSet;
use crate::limits::Limits;

/// The table module over one store of records, the kinds it holds, the limits it keeps and the rules that say who may.
pub struct TableCore<P> {
    pub(crate) records: P,
    pub(crate) kinds: KindSet,
    pub(crate) limits: Limits,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
}

/// What `catalog/commands.json` declares.
fn declared() -> Declaration {
    // The list, the new record and the kind list are about the set, a look-up, an edit and a delete about one record.
    let commands = read_commands(COMMANDS, |key| match key {
        COMMAND_RECORD_GET | COMMAND_RECORD_EDIT | COMMAND_RECORD_DELETE => CommandKind::Record,
        _ => CommandKind::Set,
    })
    .expect("the embedded commands.json reads");
    declaration(&commands).expect("the embedded commands.json declares every command completely")
}

impl<P: RecordPort + 'static> TableCore<P> {
    /// The module over `records` and `kinds` with these `limits`; `rules` say who may.
    #[must_use]
    pub fn new(records: P, kinds: KindSet, limits: Limits, rules: Box<dyn RightsRules>) -> Self {
        Self {
            records,
            kinds,
            limits,
            rules,
            declared: declared(),
        }
    }
}

impl<P: RecordPort + 'static> ModuleRead for TableCore<P> {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let Some(form) = served(&q.form) else {
            return Err(refuse(
                kinds::UNKNOWN_FORM,
                "this module draws rows@1.0.0 and single-record@1.2.0",
            ));
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        match form {
            Served::Rows => self.rows_page(&q).await,
            Served::Record => self.record_page(&q.scope).await,
        }
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            kinds::UNSUPPORTED,
            "this module has no image or file field",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the record.
    }
}

impl<P: RecordPort + 'static> ModuleCore for TableCore<P> {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let c = &sent.command().what;
        match c.command.as_str() {
            COMMAND_RECORD_LIST => self.record_list(c).await,
            COMMAND_RECORD_GET => self.record_get(c).await,
            COMMAND_RECORD_ADD => self.record_add(c, sent.at()).await,
            COMMAND_RECORD_EDIT => self.record_edit(c, sent.at()).await,
            COMMAND_RECORD_DELETE => self.record_delete(c, sent.at()).await,
            COMMAND_KIND_LIST => self.kind_list(c),
            COMMAND_KIND_GET => self.kind_get(c),
            other => Err(refuse(
                kinds::UNKNOWN_COMMAND,
                format!("no command {other:?}"),
            )),
        }
    }

    /// No command of this module can be taken back yet. The door gets no further than `command_of`, which names nothing.
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            kinds::NOT_REVERTIBLE,
            "taking back comes with the trash over the activity log",
        ))
    }

    /// No change is recorded with its command (`changes` is empty): `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
