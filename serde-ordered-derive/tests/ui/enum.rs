use serde_ordered_derive::DeserializeOrdered;

#[derive(DeserializeOrdered)]
enum NotStruct {
    Value,
}

fn main() {}
