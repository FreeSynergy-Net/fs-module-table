# Checklist: fs-module-table

- [ ] T1-a done in the crate: command keys, `RecordKind`, `FieldValue`, the port `RecordPort` and the memory store. Next: the store over the object model (fs-objects v5; TB-0 says whether run-time kinds fit), commands as handlers behind the door, the module contract (`ModuleRead` page/get/changes, `ModuleCore`) on the 0.7.0 names.
- [x] (14.12.2026) T1-b: the service `fs-table-service` (ModuleRead/ModuleCore, table.record.list/get/add/edit/delete, table.kind.list/get, rows and single-record forms, per-field refusals, `catalog/` commands, forms, defaults and sample data, texts en/de, memory store behind `RecordPort`); still open: release workflow and packaging as a module.
- [ ] Release workflow and packaging as a module (`metainfo.xml`, `.fs-rules.toml`, `catalog/types.bin`).
- [x] (14.12.2026) `fs_kernel_types_records::Records` as `TableRecords` (fs-table-service: find/get/shape/groups/generation/changes over `RecordPort`, rights from a `RecordAccess`, the standard's `MemoryRecords` as query engine) and its conformance suite (22 rules, none skipped) as `tests/records_suite.rs`. Open: the suite's own mutants (26) are written for its bench and are not run on this fixture; `RecordAccess` has only `OwnerAccess` (owner-only door), per-person rights wait for the shared table.
- [ ] Serve `Records` through the service (tag condition, advisor 3d): blocked, there is no serving seam in the released kernel crates (fs-kernel-interfaces, fs-kernel-rpc, fs-kernel-service-shell expose no `Records` interface, schema or door slot; only `RecordKinds` of fs-kernel-rights exists). Owner: c3 (contracts) adds the seam; then wire `TableRecords<OwnerAccess>` over the same `RecordPort` instance as the commands in `build()` and add an end-to-end test through the door (find + get, sees a record just added with `table.record.add`). Until then the tag says: Records implemented in the library, not served yet.
- [ ] Kinds are held in memory (`KindSet`, from the sample data): kind storage over the object model waits for the TB-0 decision.
- [x] (2026-12-15) Handler objects instead of the `match` over the seven command keys in `apply`: `handlers.rs`, one object per command in a `Handlers` registry (the idiom of the survey and decision modules, `fs_interfaces::object::Handler`); `apply` is a lookup.
- [ ] Per-field refusal is the detail `field=code;...` of `invalid` (422) (`FieldFinding`); a typed wire field for it needs the contract.
- [ ] Kind names live in the namespace of their owner: the store (not this crate yet) prefixes or scopes the name by owner; N2 of the cut (a person's "Book" never merges with a later system kind).
- [ ] Kit rows: the module kit plus the `fs-records` conformance suite (done) plus rows for the refusals: too-large, unknown record/kind/command and delete twice are done (2026-12-15, `tests/refusals.rs`); open: system kind name, `extends` only `Object`, `check_record` per field (T2).
- [ ] Limits (fields per kind, records per page, text length) come from the settings profile of the module as data; none is in this crate.
- [x] (14.12.2026) The dimension registry for `measure` columns: `catalog/dimensions.toml` (data: name, scale, rounding, allowed UCUM codes) is read through the UCUM unit table (`UcumTable`, fs-kernel-types feature `ucum`) into `BasicRules::with_dimensions` (`standard_rules()`); the sample kind "Books" has an optional `weight` (measure, mass) shown as a column and checked on add/edit (typed per-field refusal). Open: the shared catalog entry of the dimensions (UN-3, c3) replaces this module file; `Rounding` has no word parser in fs-kernel-types (the six words are listed in `dimensions.rs`; ask c3); the module crate alone is not given the registry (only the service builds it).
- [ ] T2 (later): `kind.create`, `kind.field.add`, `kind.field.rename`, `table.view.save`; the kind `Table` (extends `CreativeWork`).
- [x] (14.12.2026) Records (`fs_kernel_types_records`) + its suite (tag gate G1).
- [ ] Additive typed issue list on `Refusal` (`Vec<RecordIssue>`) replaces `finding.rs` `field=code;` detail (tag gate G2; ask c3).
- [ ] Switch `RecordPort` to the fs-objects v5 `fields` adapter when c3's fs_field step lands (advisor 3d: records are v5 objects rows, fs_field typed rows, WholeValue/PartValue, put with expect Revision).
- [ ] `table.refusal.<problem>` texts: the entries are in `texts/` from the ONE table `catalog/problems.toml`, checked by `tests/problems.rs` against the codes of `RecordProblem`/`TypeProblem`/`ValueProblem`; open: show them on the cell from the refusal (needs the typed issue list above).
- [x] (2026-12-15) The `[patch]` block in the root `Cargo.toml` is gone: interfaces, rpc 0.7.0, person 0.7.0 and fs-kernel-types 0.1.13 come from the registry; rust-version 1.95; the code `dimension-unknown` is `quantity.dimension-unknown` in types 0.1.13 (problems.toml and texts follow).

Prepared with the help of an AI assistant (Claude).
- [ ] Registry: both crates are `publish = ["freesynergy"]`, but fs-crates has no allowed-sources line for fs-module-table (fs-table-module first, then fs-table-service); open a fs-crates PR with the lines, or set the service to `publish = false` (3d N1, 16.12.2026)
- [ ] 21.12. Arithmetic: exact decimal or float evaluation, chosen and documented · Test rows: 0.1 plus 0.2, sum of ten times 0.1, rounding of 2.675 to two places (decision needed)
- [ ] 21.12. Commands for kinds and records · list, get, paged record list, add, edit one field, delete; changing a field's type on a kind with records is refused with what would break
- [ ] 21.12. CSV import adapter as first slice · Bounded CSV parser with delimiter sniffing; a CSV import visible in the table program first
- [ ] 21.12. Development patch block in the workspace manifest · The development patch block goes away once the types library 0.1.12 is published
- [ ] 21.12. Dimension registry for measure columns · The store gets the dimension registry from data; without it a measure field with a dimension is refused
- [ ] 21.12. Feasibility check of run-time kinds · check that the object store can hold records of a kind known only at run time, and that the formula and CSV crates fit licence and version rules
- [ ] 21.12. Formula text is the truth; computed values are a cache marked with the engine and version · Changed values are shown as changed, never silently replaced
- [ ] 21.12. Kind names scoped to their owner · Kind names live in the namespace of their owner; the store prefixes or scopes the name so a person's "Book" never merges with a later system kind
- [ ] 21.12. Kit rows for the module · Module kit, records conformance suite and refusal rows
- [ ] 21.12. Limits as data · fields per kind, records per page and text length are data in the module's settings profile
- [ ] 21.12. Measure column in the table · Add a measure column type
- [ ] 21.12. Names taken for table traits · Names RecordKinds and Records are taken in other crates; the table module uses KindStore internally and RecordKind and Table as value types
- [ ] 21.12. ODS and XLSX read adapters · Read only; we write open formats only
- [ ] 21.12. Person kinds cannot take system names · a person's kind can never use a system kind's name or extend anything but object in the first slice
- [ ] 21.12. Person-defined record kinds as objects · a person defines a kind with typed fields; stored as an object extending object only; records checked on every write by the released field checks
- [ ] 21.12. README says slice T1-a · Out of date; checklist marks T1-b done
- [ ] 21.12. Record checks stay in the record kind object · Required fields, choices and dimension checks live in the record kind object in the module, not in the store
- [ ] 21.12. Record storage shape for person-defined kinds · Verdict: a record is one object row with its envelope, no own record table; a kind description is an object too; the table module's kinds are the second user of the generic base (decision needed)
- [ ] 21.12. Records not served yet · table records say not served yet until the seam card for 0.7.1 lands
- [ ] 21.12. Records query engine · Filter, sort, group, search, per-person rights, locks and hidden fields for the records conformance suite
- [ ] 21.12. Records test suite (G1) · Test suite for the records of the table module
- [ ] 21.12. Refusal texts from one problem table · Entries in texts from catalog/problems.toml, checked by a test; show them on the cell once the typed issue list exists
- [ ] 21.12. Release workflow and packaging for the table module · Release workflow and packaging as a module (metainfo, rules file, catalog types file)
- [ ] 21.12. Switch RecordPort to the fs-objects v5 fields adapter · Records become v5 object rows with typed fields and expected revision
- [ ] 21.12. T2: kind create, field add and rename, view save · Also the kind Table extending CreativeWork
- [ ] 21.12. Table charts and pivot · Charts through the plotters crate; pivot tables built over our own rows
- [ ] 21.12. Table crate allowed-sources line and registry line card · a card in the table checklist, landed with the metainfo branch, allow lines for the table crates still open
- [ ] 21.12. Table dev pin and tag order · Dev pin to a landed types commit; no table module tag before the types tag with the entries base and unit work
- [ ] 21.12. Table file formats CSV, ODS and XLSX · Read and write (where the source gives the choice) these spreadsheet formats through adapters; the gap table says XLSX read only
- [ ] 21.12. Table formulas through an existing engine · Spreadsheet formulas come later; the engine is an existing crate (gridcraft formula engine is the candidate) behind our own trait, never our own formula language
- [ ] 21.12. Table module and table data program · A table kind extends collection with columns from the module sheet's field declarations; the table module is missing and the data program is docs only; formulas later via an existing engine as a primitive
- [ ] 21.12. Table pin to the 0.7.0 interfaces and person registry versions · pin-070 commit waits for landing; later the patch for the person module is gone (started)
- [ ] 21.12. Table store port over the object store on a verdict · Verdict on the table store shape: no CRUD trait, reads through the module contract and the read standard, writes as commands with expected revision, one internal store port (decision needed)
- [ ] 21.12. Typed values for check_record and check_value · The two checks take bare strings; they should take typed values (found in the first table slice T1-a)

## Rewrite to a sheet (C8, 28.12.2026; legacy replacement list B4, S order 28.12.)
Rule: a program or module with own Rust is replaced, not rebuilt (CLAUDE.md §4). The module becomes `commands.toml` (kinds as data on the object host, typed columns by the basic types of fs-types) plus texts; the crates `fs-table-module` and `fs-table-service` are deleted in the landing, no shim. The module name is the plural `tables` (user rule); the repo name `fs-module-table` changes in a rename wave (card T-S5).
- [ ] T-S1 (this slice, `commands.toml`): kinds `record-kind` (RecordKind with the part `columns`: name, basic type, dimension, required, choices; max 64) `table` (Table over one RecordKind) and the base `table-record`. Kit rows at the host (not built here): a person's kind named like a system kind is refused (r2); a column with an unknown basic word is refused; a `dimension` on a non-measure column is refused; `max` 64 on the part `columns`; delete asks and expects the revision.
- [ ] T-S2 (decided by A2, 28.12.: option c by the mechanism of a): the base kind `table-record` is in the sheet; a person's RecordKind object IS the data sheet of a kind that extends it (columns = fields, typed basics) and the host registers it at run time (owner-scoped, checked like any sheet, no code). Open: the host card (register a kind from an object), the kit rows (a record of the person's kind is checked per column; a column type change on a kind with records is refused with what would break), and the sheet word for "extends" once the reader has it (today only the base is written).
- [ ] T-S3: column order, widths, sort and filter as a view profile of a Table (not part of the kind; TD2/rev 2): its own kind or a field group of Table; waits for the view-profile key of the host.
- [ ] T-S4: the dimension registry of `measure` columns (`catalog/dimensions.toml`) becomes the shared catalog entry of dimensions (UN-3); until then the file stays as the data source; CSV/ODS import and export are format packages, not this module.
- [ ] T-S5: rename of the repo to `fs-module-tables` with the crates of the old line gone; consumers (fs-data program description, fs-crates allowed-sources lines) switch in the same wave.
- [ ] T-S6 (landing): move `sheet/` (commands.toml, texts) to the root, delete `crates/`, `Cargo.toml`, `Cargo.lock`, the old command/forms/defaults/problems catalog files and the old texts in ONE commit with the sheet and the pins; the release workflow checks a data module (no Cargo.toml) like the clock module.
- [ ] T-L1 (A4 row 11798, landing condition): `Table.recordKind` and every reference column point only at objects the principal may see; one that is not visible is refused like an absent id (kit row); a reference column needs a `target` kind field.
- [ ] T-L2 (A4, landing condition): a column name never takes a host-added or reserved name (id, object, position, label ...); kit row.
- [ ] T-c1 (A4 card): bounds for the `choices` and the labels of a column (count and length, from the settings profile as data).
- [ ] T-c2 (A4 card): the run-time kind of T-S2 inherits `ai_access = "no"` and owner-only rights from `table-record` and can never widen them.
