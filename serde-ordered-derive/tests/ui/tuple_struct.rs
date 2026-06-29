use serde_ordered_derive::DeserializeOrdered;

#[derive(DeserializeOrdered)]
struct TupleStruct(#[order(0)] u8);

fn main() {}
