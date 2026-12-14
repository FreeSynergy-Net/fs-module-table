//! What the table module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one [`build`]: the doors are made from the start value of the shell (its
//! owner and ports). The wait for the person "me" is the shell's (`serve_late`), not the module's.

use std::io;

use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_rpc::{ServerIdentity, Start};
use fs_table_module::MemoryRecords;

use crate::compose::{NAME, build};
use crate::forms::PROGRAM;
use crate::service::TableService;

/// The table module as a service. It never starts without its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct TableModule;

impl ModuleService for TableModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROGRAM)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the form source of the module table (forms rows, single-record; commands table.record.list, table.record.get, table.record.add, table.record.edit, table.record.delete, table.kind.list, table.kind.get); the actor is the connection.",
        )
    }
}

impl DoorStart for TableModule {
    type Doors = TableService<MemoryRecords>;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        build(start).await
    }
}
