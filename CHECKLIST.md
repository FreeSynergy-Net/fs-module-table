# Checklist: fs-module-table

- [ ] T1-a done in the crate: command keys, `RecordKind`, `FieldValue`, the port `RecordPort` and the memory store. Next: the store over the object model (fs-objects v5; TB-0 says whether run-time kinds fit), commands as handlers behind the door, the module contract (`ModuleRead` page/get/changes, `ModuleCore`) on the 0.7.0 names.
- [ ] T1-b: the service, `catalog/` files (commands, forms), release workflow and packaging as a module.
- [ ] Kind names live in the namespace of their owner: the store (not this crate yet) prefixes or scopes the name by owner; N2 of the cut (a person's "Book" never merges with a later system kind).
- [ ] Kit rows: the module kit plus the `fs-records` conformance suite plus rows for the refusals (system kind name, `extends` only `Object`, `check_record` per field).
- [ ] Limits (fields per kind, records per page, text length) come from the settings profile of the module as data; none is in this crate.
- [ ] The dimension registry for `measure` columns: the store is given `BasicRules::with_dimensions` from data (UN-2); without it a measure field with a dimension is refused.
- [ ] T2 (later): `kind.create`, `kind.field.add`, `kind.field.rename`, `table.view.save`; the kind `Table` (extends `CreativeWork`).
- [ ] The `[patch]` block in the root `Cargo.toml` goes away when `fs-kernel-types` 0.1.12 is published.

Prepared with the help of an AI assistant (Claude).
