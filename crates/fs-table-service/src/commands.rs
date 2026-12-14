//! The seven commands of the module: `table.record.list`, `table.record.get`, `table.record.add`, `table.record.edit`, `table.record.delete`, `table.kind.list`, `table.kind.get`.
//!
//! Pattern: Command (one method per command over the port `RecordPort`) - the text values of the wire checked into the values of the
//! module once (`RawValue`, `FieldName`, `RecordId`), a failure of the port as a `Refusal`. The kind TELLS whether a value is admitted
//! (Tell, don't ask): a refusal carries one finding per field ([`crate::FieldFinding`]). The actor is the connection, never an
//! argument; whether the caller may is asked by `Guarded` (the rules of the owner) before `apply`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::{Applied, Invocation, Refusal, kinds};
use fs_kernel_types::{CheckedName as _, Utc};
use fs_table_module::{FieldName, OneField, PageRequest, RawValue, RecordDraft, RecordPort};

use crate::args::{
    EDIT_ARGS, KIND_ARGS, LIST_ARGS, TARGET_ARGS, VALUE_PREFIX, bad, collect, collect_add, target,
};
use crate::core::TableCore;
use crate::errors::refusal_of;
use crate::forms::refuse;
use crate::revision::revision_of;
use crate::rows::id_of;

fn done(record: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    record.clone_into(&mut done.record);
    text.clone_into(&mut done.text);
    done
}

fn no_record(c: &Invocation) -> Result<(), Refusal> {
    if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
        return Err(bad(&c.command, "is about the set: `record` must be empty"));
    }
    Ok(())
}

fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expect.is_some() {
        return Err(refuse(
            kinds::UNSUPPORTED,
            format!(
                "{} has no compare-and-set: `expect` is not taken",
                c.command
            ),
        ));
    }
    Ok(())
}

fn seen(c: &Invocation) -> Result<fs_kernel_types::Revision, Refusal> {
    c.expected_revision()
        .as_ref()
        .and_then(revision_of)
        .ok_or_else(|| {
            refuse(
                kinds::BAD_ARGUMENTS,
                format!(
                    "{} needs the revision the caller saw in `expect`",
                    c.command
                ),
            )
        })
}

impl<P: RecordPort + 'static> TableCore<P> {
    fn typed(&self, text: &str, what: &str) -> Result<RawValue, Refusal> {
        if self.limits.value.admits(text) {
            Ok(RawValue::typed(text))
        } else {
            Err(refuse(
                kinds::TOO_LARGE,
                format!("{what}: longer than the module takes"),
            ))
        }
    }

    pub(crate) async fn record_list(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &LIST_ARGS)?;
        no_expect(c)?;
        let kind = self
            .kinds
            .resolve(got.get("kind").map_or("", String::as_str))?;
        let skip = match got
            .get("cursor")
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
        {
            None => 0,
            Some(c) => c
                .parse::<usize>()
                .map_err(|_| bad("cursor", "is the cursor of a page before"))?,
        };
        let asked = match got.get("limit").map(|l| l.trim()).filter(|l| !l.is_empty()) {
            None => 0,
            Some(l) => l.parse::<u32>().map_err(|_| bad("limit", "is a number"))?,
        };
        let page = self
            .records
            .list(
                kind.name(),
                PageRequest {
                    skip,
                    take: self.limits.page.of(asked),
                },
            )
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + page.items.len();
        let more = next < page.total;
        Ok(done(
            &if more {
                next.to_string()
            } else {
                String::new()
            },
            &format!(
                "record-list:{}{}",
                page.items.len(),
                if more { ":more" } else { "" }
            ),
        ))
    }

    pub(crate) async fn record_get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &TARGET_ARGS)?;
        no_expect(c)?;
        let at = target(c, got.get("kind"), got.get("id"))?;
        let kind = self.kinds.resolve(&at.kind)?;
        let found = self
            .records
            .get(kind.name(), &at.id)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(&id_of(&found), "record-found"))
    }

    pub(crate) async fn record_add(&self, c: &Invocation, at: Utc) -> Result<Applied, Refusal> {
        let got = collect_add(&c.args)?;
        no_record(c)?;
        no_expect(c)?;
        let kind = self.kinds.resolve(&got.kind)?;
        let mut draft = RecordDraft::new();
        for (field, text) in &got.values {
            let name = FieldName::parse(field)
                .map_err(|why| bad(&format!("{VALUE_PREFIX}{field}"), why.code()))?;
            draft = draft.with(name, self.typed(text, field)?);
        }
        let made = self
            .records
            .add(kind, draft, at)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(&id_of(&made), "record-added"))
    }

    pub(crate) async fn record_edit(&self, c: &Invocation, at: Utc) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &EDIT_ARGS)?;
        let to = target(c, got.get("kind"), got.get("id"))?;
        let expect = seen(c)?;
        let kind = self.kinds.resolve(&to.kind)?;
        let field = FieldName::parse(got.get("field").map_or("", |f| f.trim()))
            .map_err(|why| bad("field", why.code()))?;
        let value = self.typed(got.get("value").map_or("", String::as_str), "value")?;
        let edited = self
            .records
            .edit(kind, &to.id, expect, OneField { field, value }, at)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(&id_of(&edited), "record-edited"))
    }

    pub(crate) async fn record_delete(&self, c: &Invocation, at: Utc) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &TARGET_ARGS)?;
        let to = target(c, got.get("kind"), got.get("id"))?;
        let expect = seen(c)?;
        let kind = self.kinds.resolve(&to.kind)?;
        self.records
            .delete(kind.name(), &to.id, expect, at)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(
            &format!("{}/{}", kind.name(), to.id),
            "record-deleted",
        ))
    }

    pub(crate) fn kind_list(&self, c: &Invocation) -> Result<Applied, Refusal> {
        collect(&c.args, &[])?;
        no_expect(c)?;
        no_record(c)?;
        Ok(done("", &format!("kind-list:{}", self.kinds.len())))
    }

    pub(crate) fn kind_get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &KIND_ARGS)?;
        no_expect(c)?;
        let kind = self
            .kinds
            .resolve(got.get("kind").map_or("", String::as_str))?;
        Ok(done(kind.name().as_str(), "kind-found"))
    }
}
