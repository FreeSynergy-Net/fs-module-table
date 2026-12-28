# Changelog

Version = tag.

## Unreleased

- Slice T-S1 of the rewrite to a sheet: `sheet/commands.toml` (kinds `record-kind` with the part `columns`, `table`, `table-record`; module name `tables`) and its texts; the Rust crates stay until the landing (cards T-S2..T-S6 in CHECKLIST.md). Written with the help of Claude Sonnet 5.5 (Anthropic).

## 0.0.4

Working version, only lightly tested, may change.

- Release callers use the tool sha d2a5b2da (signature purpose). No change of behaviour. Written with the help of Claude Sonnet 5.5 (Anthropic).

## 0.0.3

Working version, only lightly tested, may change.

- Packaging fix: `metainfo.xml` (the AppStream addon file the module package needs); v0.0.2 produced no assets and is not used. No change of behaviour. Written with the help of Claude (Anthropic).

## 0.0.2

Working version, only lightly tested, may change.

- Packaging fix: `catalog/settings.toml` (an empty settings list, `version = "0.1"`), which the package step of the release needs; v0.0.1 produced no assets and is not used. No change of behaviour. Written with the help of Claude (Anthropic).

## 0.0.1

- First version, a working version: only lightly tested, may change.

- Slice T1-a: the crate `fs-table-module` (command keys, `RecordKind` with typed refusals, `FieldValue`, the port `RecordPort` with paged list, get, add, edit one field with the expected revision, delete and a changes feed, and the memory store `MemoryRecords`), development patch to fs-kernel-types main 8f25e487. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Gate G1: `TableRecords` implements the read standard `fs_kernel_types_records::Records` (find, get, shape, groups, generation, changes) over the port, with `RecordAccess` (`OwnerAccess`) telling the rights of the asking person; the standard's conformance suite (22 rules) runs over it in `tests/records_suite.rs`. Records is implemented in the library, not served yet: no released kernel crate exposes the `Records` standard over the wire or `ModuleRead` (no schema, no door seam), so the service does not claim it. Dev patch adds `fs-kernel-types-records` and `fs-kernel-types-conformance` at 8f25e487. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice T1-d: the dimension registry as data (`catalog/dimensions.toml`, read through the UCUM unit table behind `BasicRules::with_dimensions`; the exact factors are never listed in code) and the optional `weight` (measure, dimension mass) of the sample kind "Books": a column in the rows, checked on add and edit, a unit of another dimension or an unknown unit refused on its field. Written with the help of Claude Sonnet 5.5 (Anthropic).
