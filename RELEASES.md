# Releases

## v0.3.3

- **Workspace release layout.** Added a root Cargo workspace with shared package metadata and dependency versions, and removed the per-crate lockfiles from version control so the repository can be checked and released as one library workspace.
- **Macro architecture hardening.** Split the derive macro into frontend parsing and backend generation modules, preserving the thin proc-macro entrypoint while making validation and code generation easier to test.
- **Generic struct support.** `DeserializeOrdered` now preserves lifetimes, type parameters, const generics, and where clauses in generated impls, and avoids collisions with caller field names and hostile local scopes.
- **Diagnostics and test coverage.** Added `trybuild` compile-fail coverage for unsupported inputs and malformed `#[order(N)]` attributes, plus pass tests for generic, borrowed, const-generic, where-clause, and nested-module cases.
- **Documentation and verification cleanup.** Reworked the READMEs around the public facade crate, documented current limitations, and cleaned tests/examples/benches so fmt, tests, Clippy, and docs pass from the workspace root.

## v0.3.2

- **Macro performance rewrite.** The `DeserializeOrdered` macro now mirrors Serde’s stock derive: sequences call `next_element::<FieldType>()` directly for the matching order and skip unrelated slots with `IgnoredAny`, and map deserialization uses a generated field enum for fast key lookup. This removes the intermediate `serde_value::Value` allocations and halves the benchmark times for JSON/MessagePack.
- **Dependency cleanup.** Dropped the `serde_value` dependency entirely; the crate now relies solely on Serde + the derive crate, so downstream consumers pull in fewer transitive crates.
- **Manual reference example.** Added `examples/manual_impl_demo.rs`, which shows the hand-written visitor logic that the macro emits, making it easier to understand or customize behavior if needed.

## v0.3.1

- Added map support to the derive macro so `DeserializeOrdered` structs can be deserialized from keyed payloads (JSON objects / MessagePack maps) in addition to sequences.
