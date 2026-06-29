use serde_ordered_derive::DeserializeOrdered;

#[derive(DeserializeOrdered)]
struct NonIntegerOrder {
    #[order("zero")]
    value: u8,
}

fn main() {}
