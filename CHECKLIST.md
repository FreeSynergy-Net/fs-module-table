# Checklist: fs-module-table

- [ ] T1-a done in the crate: command keys, `RecordKind`, `FieldValue`, the port `RecordPort` and the memory store. Next: the store over the object model (fs-objects v5; TB-0 says whether run-time kinds fit), commands as handlers behind the door, the module contract (`ModuleRead` page/get/changes, `ModuleCore`) on the 0.7.0 names.
- [x] (14.12.2026) T1-b: the service `fs-table-service` (ModuleRead/ModuleCore, table.record.list/get/add/edit/delete, table.kind.list/get, rows and single-record forms, per-field refusals, `catalog/` commands, forms, defaults and sample data, texts en/de, memory store behind `RecordPort`); still open: release workflow and packaging as a module.
- [ ] Release workflow and packaging as a module (`metainfo.xml`, `.fs-rules.toml`, `catalog/types.bin`).
- [x] (14.12.2026) `fs_kernel_types_records::Records` as `TableRecords` (fs-table-service: find/get/shape/groups/generation/changes over `RecordPort`, rights from a `RecordAccess`, the standard's `MemoryRecords` as query engine) and its conformance suite (22 rules, none skipped) as `tests/records_suite.rs`. Open: the suite's own mutants (26) are written for its bench and are not run on this fixture; `RecordAccess` has only `OwnerAccess` (owner-only door), per-person rights wait for the shared table.
- [ ] Kinds are held in memory (`KindSet`, from the sample data): kind storage over the object model waits for the TB-0 decision.
- [ ] Handler objects instead of the `match` over the seven command keys in `apply` (as the document module's open card).
- [ ] Per-field refusal is the detail `field=code;...` of `invalid` (422) (`FieldFinding`); a typed wire field for it needs the contract.
- [ ] Kind names live in the namespace of their owner: the store (not this crate yet) prefixes or scopes the name by owner; N2 of the cut (a person's "Book" never merges with a later system kind).
- [ ] Kit rows: the module kit plus the `fs-records` conformance suite plus rows for the refusals (system kind name, `extends` only `Object`, `check_record` per field).
- [ ] Limits (fields per kind, records per page, text length) come from the settings profile of the module as data; none is in this crate.
- [x] (14.12.2026) The dimension registry for `measure` columns: `catalog/dimensions.toml` (data: name, scale, rounding, allowed UCUM codes) is read through the UCUM unit table (`UcumTable`, fs-kernel-types feature `ucum`) into `BasicRules::with_dimensions` (`standard_rules()`); the sample kind "Books" has an optional `weight` (measure, mass) shown as a column and checked on add/edit (typed per-field refusal). Open: the shared catalog entry of the dimensions (UN-3, c3) replaces this module file; `Rounding` has no word parser in fs-kernel-types (the six words are listed in `dimensions.rs`; ask c3); the module crate alone is not given the registry (only the service builds it).
- [ ] T2 (later): `kind.create`, `kind.field.add`, `kind.field.rename`, `table.view.save`; the kind `Table` (extends `CreativeWork`).
- [x] (14.12.2026) Records (`fs_kernel_types_records`) + its suite (tag gate G1).
- [ ] Additive typed issue list on `Refusal` (`Vec<RecordIssue>`) replaces `finding.rs` `field=code;` detail (tag gate G2; ask c3).
- [ ] Switch `RecordPort` to the fs-objects v5 `fields` adapter when c3's fs_field step lands (advisor 3d: records are v5 objects rows, fs_field typed rows, WholeValue/PartValue, put with expect Revision).
- [ ] `table.refusal.<problem>` texts: the entries are in `texts/` from the ONE table `catalog/problems.toml`, checked by `tests/problems.rs` against the codes of `RecordProblem`/`TypeProblem`/`ValueProblem`; open: show them on the cell from the refusal (needs the typed issue list above).
- [ ] The `[patch]` block in the root `Cargo.toml` goes away when `fs-kernel-types` 0.1.12 is published.

Prepared with the help of an AI assistant (Claude).
