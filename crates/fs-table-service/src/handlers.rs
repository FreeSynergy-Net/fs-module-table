//! The seven commands of the module as objects in a registry; `apply` is a lookup, not a `match` over the command keys.
//!
//! Pattern: Command (handler) in a Registry - "Replace Conditional with Polymorphism" (`fs_interfaces::object::Handler`, the same
//! shape as the survey and decision modules). A new command is a new object plus one line in [`handlers`]; the other files stay.
//! The handler holds nothing: the state it works on is the [`TableCore`] handed in, and the body stays in `commands.rs`.

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Handlers, Keyed, Refused, Reply, Stamped};
use fs_table_module::RecordPort;

use crate::core::TableCore;
use crate::forms::{
    COMMAND_KIND_GET, COMMAND_KIND_LIST, COMMAND_RECORD_ADD, COMMAND_RECORD_DELETE,
    COMMAND_RECORD_EDIT, COMMAND_RECORD_GET, COMMAND_RECORD_LIST,
};

/// One handler: its key and the body it runs on the core. A macro only for the five lines every handler shares.
macro_rules! handler {
    ($(#[$doc:meta])* $name:ident, $key:expr, |$core:ident, $sent:ident| $body:expr) => {
        $(#[$doc])*
        struct $name;

        impl Keyed for $name {
            fn key(&self) -> &'static str {
                $key
            }
        }

        impl<P: RecordPort + 'static> Handler<TableCore<P>> for $name {
            fn run<'a>(&'a self, $core: &'a TableCore<P>, $sent: &'a Stamped) -> Reply<'a, Applied> {
                Box::pin(async move { $body })
            }
        }
    };
}

handler!(
    /// `table.record.list`
    RecordList,
    COMMAND_RECORD_LIST,
    |core, sent| core.record_list(&sent.command().what).await
);
handler!(
    /// `table.record.get`
    RecordGet,
    COMMAND_RECORD_GET,
    |core, sent| core.record_get(&sent.command().what).await
);
handler!(
    /// `table.record.add`
    RecordAdd,
    COMMAND_RECORD_ADD,
    |core, sent| core.record_add(&sent.command().what, sent.at()).await
);
handler!(
    /// `table.record.edit`
    RecordEdit,
    COMMAND_RECORD_EDIT,
    |core, sent| core.record_edit(&sent.command().what, sent.at()).await
);
handler!(
    /// `table.record.delete`
    RecordDelete,
    COMMAND_RECORD_DELETE,
    |core, sent| core.record_delete(&sent.command().what, sent.at()).await
);
handler!(
    /// `table.kind.list`
    KindList,
    COMMAND_KIND_LIST,
    |core, sent| core.kind_list(&sent.command().what)
);
handler!(
    /// `table.kind.get`
    KindGet,
    COMMAND_KIND_GET,
    |core, sent| core.kind_get(&sent.command().what)
);

/// The commands of this module, by key; the only place that names them.
///
/// # Errors
/// A key is registered twice.
pub fn handlers<P: RecordPort + 'static>() -> Result<Handlers<TableCore<P>>, Refused> {
    let mut all = Handlers::<TableCore<P>>::new();
    let list: [Box<dyn Handler<TableCore<P>>>; 7] = [
        Box::new(RecordList),
        Box::new(RecordGet),
        Box::new(RecordAdd),
        Box::new(RecordEdit),
        Box::new(RecordDelete),
        Box::new(KindList),
        Box::new(KindGet),
    ];
    for h in list {
        all.register(h)?;
    }
    Ok(all)
}
