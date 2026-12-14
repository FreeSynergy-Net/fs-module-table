//! The factory of the capability of one connection.
//!
//! Pattern: Factory - `TableService` hands every connection fs-rpc accepts the `FormSource` of the one `Guarded<TableCore>`
//! (rights asked by the owner-only rules before every change and every read, never by this file). The caller is read by the system
//! (`SO_PEERCRED` on Unix); a connection whose caller the system does not tell is dropped by fs-rpc and reported to `refused`.

use std::rc::Rc;

use fs_rpc::{Caller, CallerError, Guarded, PerConnection, Ports};
use fs_table_module::RecordPort;

use crate::core::TableCore;

/// The service: one store behind one guarded core, one `FormSource` per connection.
pub struct TableService<P: RecordPort + 'static> {
    guarded: Guarded<TableCore<P>>,
    refused: Rc<dyn Fn(&CallerError)>,
}

impl<P: RecordPort + 'static> TableService<P> {
    /// Serve `core` behind the wrapper with the `ports` of a composition root (the one way `FormSource` leaves this module).
    ///
    /// # Panics
    /// Outside a `LocalSet`: `Guarded::new` starts the pump of the change feed as a local task.
    pub fn guarding(
        core: TableCore<P>,
        ports: Ports,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self {
            guarded: Guarded::new(core, ports),
            refused: Rc::new(refused),
        }
    }
}

impl<P: RecordPort + 'static> PerConnection for TableService<P> {
    fn bootstrap(&mut self, caller: &Caller) -> capnp::capability::Client {
        self.guarded.connect(caller).client
    }

    fn refused(&mut self, why: &CallerError) {
        (self.refused)(why);
    }
}
