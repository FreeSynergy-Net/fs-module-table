//! The ONE way the table module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the owner (ready, never asked for here) and who on a connection is a person come from the composition
//! root; no owner makes no module. Interim: the records live in memory (`MemoryRecords`) and the sample data of `catalog/` is put in
//! at the start; the store over the object model replaces the memory store behind the same port.

use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::{PersonRef, Utc};
use fs_rpc::{Ports, Start};
use fs_table_module::{MemoryRecords, RecordPort};

use crate::core::TableCore;
use crate::dimensions::standard_rules;
use crate::kinds::KindSet;
use crate::limits::Limits;
use crate::sample::Sample;
use crate::service::TableService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-table-service";

fn now() -> Utc {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    Utc::from_millis(ms)
}

/// The module over memory records seeded with the sample data of the package. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made then), the ports cannot be made, or the sample data does not load.
pub async fn build(start: &Start) -> io::Result<TableService<MemoryRecords>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let sample = Sample::standard().map_err(io::Error::other)?;
    let records = MemoryRecords::with_rules(standard_rules().map_err(io::Error::other)?);
    sample
        .seed(&records, now())
        .await
        .map_err(io::Error::other)?;
    Ok(build_over(
        records,
        sample.kinds().clone(),
        me,
        ports,
        Limits::standard(),
    ))
}

/// The module over a store of records (memory, or the object store of a later step) behind the door, with the rules of `me`.
#[must_use]
pub fn build_over<P: RecordPort + 'static>(
    records: P,
    kinds: KindSet,
    me: PersonRef,
    ports: Ports,
    limits: Limits,
) -> TableService<P> {
    let core = TableCore::new(records, kinds, limits, Box::new(OwnerOnly::new(me)));
    TableService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
