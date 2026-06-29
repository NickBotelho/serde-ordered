use serde_ordered_derive::DeserializeOrdered;

#[derive(Debug, PartialEq, DeserializeOrdered)]
struct Example {
    #[order(0)]
    id: u32,
    #[order(1)]
    name: String,
}

#[derive(Debug, PartialEq, DeserializeOrdered)]
struct GenericExample<T> {
    #[order(0)]
    value: T,
}

#[derive(Debug, PartialEq, DeserializeOrdered)]
struct BorrowedExample<'a> {
    #[order(0)]
    value: &'a str,
}

#[derive(Debug, PartialEq, DeserializeOrdered)]
struct ConstGenericExample<const N: usize> {
    #[order(0)]
    values: [u8; N],
}

#[derive(Debug, PartialEq, DeserializeOrdered)]
struct WhereClauseExample<T>
where
    T: Clone,
{
    #[order(0)]
    value: T,
}

mod hostile_scope {
    #![allow(dead_code)]

    use super::DeserializeOrdered;

    struct IgnoredAny;
    struct MapAccess;
    struct SeqAccess;
    struct Unexpected;
    struct Visitor;
    struct __SerdeOrderedField;

    #[derive(Debug, PartialEq, DeserializeOrdered)]
    pub struct NestedExample {
        #[order(0)]
        pub value: u8,
    }
}

#[test]
fn deserializes_from_sequence() {
    let json = r#"[42, "hello"]"#;
    let parsed: Example = serde_json::from_str(json).expect("sequence deserializes");
    assert_eq!(
        parsed,
        Example {
            id: 42,
            name: "hello".into()
        }
    );
}

#[test]
fn deserializes_from_map() {
    let json = r#"{"name":"world","id":7}"#;
    let parsed: Example = serde_json::from_str(json).expect("map deserializes");
    assert_eq!(
        parsed,
        Example {
            id: 7,
            name: "world".into()
        }
    );
}

#[test]
fn deserializes_generic_struct() {
    let parsed: GenericExample<u32> = serde_json::from_str("[99]").expect("generic deserializes");
    assert_eq!(parsed, GenericExample { value: 99 });
}

#[test]
fn deserializes_borrowed_struct() {
    let parsed: BorrowedExample<'_> =
        serde_json::from_str(r#"["hello"]"#).expect("borrowed deserializes");
    assert_eq!(parsed, BorrowedExample { value: "hello" });
}

#[test]
fn deserializes_const_generic_struct() {
    let parsed: ConstGenericExample<3> =
        serde_json::from_str("[[1,2,3]]").expect("const generic deserializes");
    assert_eq!(parsed, ConstGenericExample { values: [1, 2, 3] });
}

#[test]
fn deserializes_where_clause_struct() {
    let parsed: WhereClauseExample<String> =
        serde_json::from_str(r#"["value"]"#).expect("where-clause struct deserializes");
    assert_eq!(
        parsed,
        WhereClauseExample {
            value: "value".to_owned()
        }
    );
}

#[test]
fn deserializes_in_hostile_scope() {
    let parsed: hostile_scope::NestedExample =
        serde_json::from_str("[7]").expect("nested module deserializes");
    assert_eq!(parsed, hostile_scope::NestedExample { value: 7 });
}
