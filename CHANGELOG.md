# Changelog

Version = tag.

## Unreleased

- Slice T1-a: the crate `fs-table-module` (command keys, `RecordKind` with typed refusals, `FieldValue`, the port `RecordPort` with paged list, get, add, edit one field with the expected revision, delete and a changes feed, and the memory store `MemoryRecords`), development patch to fs-kernel-types main 8f25e487. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Gate G1: `TableRecords` implements the read standard `fs_kernel_types_records::Records` (find, get, shape, groups, generation, changes) over the port, with `RecordAccess` (`OwnerAccess`) telling the rights of the asking person; the standard's conformance suite (22 rules) runs over it in `tests/records_suite.rs`. Dev patch adds `fs-kernel-types-records` and `fs-kernel-types-conformance` at 8f25e487. Written with the help of Claude Sonnet 5.5 (Anthropic).
