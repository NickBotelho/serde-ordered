use serde_ordered_derive::DeserializeOrdered;

#[derive(DeserializeOrdered)]
struct MalformedOrder {
    #[order = 0]
    value: u8,
}

fn main() {}
