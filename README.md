# serde-ordered

`serde-ordered` provides a derive macro for deserializing selected fields from ordered
Serde sequences into named Rust structs.

It is useful when an upstream format encodes a large record as an array, but the
consumer only needs a stable subset of fields.

## Installation

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde-ordered = "0.3.2"
```

The generated code expects `serde` to be available under the dependency name
`serde`.

## Usage

```rust
use serde_ordered::DeserializeOrdered;

#[derive(DeserializeOrdered)]
struct SlimFoo {
    #[order(1)]
    pub biz: Option<String>,

    #[order(2)]
    pub bar: SlimBar,
}

#[derive(DeserializeOrdered)]
struct SlimBar {
    #[order(1)]
    pub bif: String,
}
```

`SlimFoo` can deserialize from a sequence such as:

```json
[1, null, [100, "100"], 123456789]
```

It can also deserialize from a map with matching field names.

## Limitations

- Only named-field structs are supported.
- Every field in the slim struct must have one `#[order(N)]` attribute.
- Order values must be unique.
- `N` must be a non-negative integer that fits in `usize`.
- Consumers must depend on `serde` under the name `serde`.

## Development

Run the full workspace checks from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
```

## License

Licensed under either of:

- MIT
- Apache-2.0
