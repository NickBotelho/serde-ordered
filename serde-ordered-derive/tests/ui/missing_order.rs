use serde_ordered_derive::DeserializeOrdered;

#[derive(DeserializeOrdered)]
struct MissingOrder {
    value: u8,
}

fn main() {}
