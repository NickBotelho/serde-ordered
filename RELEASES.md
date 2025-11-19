# Releases

## v0.3.2

- **Macro performance rewrite.** The `DeserializeOrdered` macro now mirrors Serde’s stock derive: sequences call `next_element::<FieldType>()` directly for the matching order and skip unrelated slots with `IgnoredAny`, and map deserialization uses a generated field enum for fast key lookup. This removes the intermediate `serde_value::Value` allocations and halves the benchmark times for JSON/MessagePack.
- **Dependency cleanup.** Dropped the `serde_value` dependency entirely; the crate now relies solely on Serde + the derive crate, so downstream consumers pull in fewer transitive crates.
- **Manual reference example.** Added `examples/manual_impl_demo.rs`, which shows the hand-written visitor logic that the macro emits, making it easier to understand or customize behavior if needed.

## v0.3.1

- Added map support to the derive macro so `DeserializeOrdered` structs can be deserialized from keyed payloads (JSON objects / MessagePack maps) in addition to sequences.
