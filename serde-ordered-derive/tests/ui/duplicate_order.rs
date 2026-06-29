use serde_ordered_derive::DeserializeOrdered;

#[derive(DeserializeOrdered)]
struct DuplicateOrder {
    #[order(0)]
    first: u8,
    #[order(0)]
    second: u8,
}

fn main() {}
