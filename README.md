# fs-module-table

The module `table`: records of a kind a person defines ("Books": title text, pages integer), the data side of the program `fs-data`.

**State: slice T1-a.** One library crate, `fs-table-module`: the keys of the seven commands (`table.record.list`, `.get`, `.add`, `.edit`, `.delete`, `table.kind.list`, `table.kind.get`), the `RecordKind` (a kind description of cut A shape, parsed at the edge with typed refusals; it refuses a system kind name and any parent other than `Object`), the checked values of a record (`FieldValue`, a measure carries its dimension), and the module-internal port `RecordPort` (paged list, get, add, edit one field with the expected revision, delete, a changes feed) with a memory store. Every write is checked by the description of the kind (`check_record`, `check_value` of `fs-kernel-types`). The store over the object model, the service and the forms are not there yet.

The `[patch]` block in the root `Cargo.toml` is development only and goes before any release.

Dual licensed `MIT OR Apache-2.0`. Written with the help of an AI assistant (Claude).
