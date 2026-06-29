use criterion::{Criterion, black_box, criterion_group, criterion_main};
use serde::{Deserialize, Serialize};
use serde_ordered::DeserializeOrdered;
use std::sync::OnceLock;

//   Benchmark                   Time Range
//   --------------------------  ------------------------
//   slim_json_sequence          82.832 ns – 84.242 ns
//   slim_json_map               139.76 ns – 142.22 ns
//   slim_messagepack_sequence   84.265 ns – 85.446 ns
//   slim_messagepack_map        123.19 ns – 125.17 ns
//   full_json_sequence          83.060 ns – 84.570 ns
//   full_json_map               142.93 ns – 145.17 ns
//   full_messagepack_sequence   75.965 ns – 77.373 ns
//   full_messagepack_map        122.28 ns – 124.73 ns

#[derive(Deserialize, Serialize, Default)]
struct Foo {
    buz: i32,
    biz: Option<String>,
    bar: Bar,
    bop: u64,
}

#[derive(Deserialize, Serialize, Default)]
struct Bar {
    buf: i32,
    bif: String,
}

#[derive(DeserializeOrdered)]
struct SlimFoo {
    #[order(1)]
    biz: Option<String>,
    #[order(2)]
    bar: SlimBar,
}

#[derive(DeserializeOrdered)]
struct SlimBar {
    #[order(1)]
    bif: String,
}

fn slim_json_sequence(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("slim_json_sequence", |b| {
        b.iter(|| {
            let decoded: SlimFoo =
                serde_json::from_str(black_box(JSON_SEQUENCE)).expect("json sequence deserializes");
            black_box(decoded);
        })
    });
}

fn slim_json_map(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("slim_json_map", |b| {
        b.iter(|| {
            let decoded: SlimFoo =
                serde_json::from_str(black_box(JSON_MAP)).expect("json map deserializes");
            black_box(decoded);
        })
    });
}

fn slim_messagepack_sequence(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("slim_messagepack_sequence", |b| {
        b.iter(|| {
            let decoded: SlimFoo = rmp_serde::from_slice(black_box(messagepack_sequence()))
                .expect("rmp sequence deserializes");
            black_box(decoded);
        })
    });
}

fn slim_messagepack_map(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("slim_messagepack_map", |b| {
        b.iter(|| {
            let decoded: SlimFoo =
                rmp_serde::from_slice(black_box(messagepack_map())).expect("rmp map deserializes");
            black_box(decoded);
        })
    });
}

fn full_json_sequence(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("full_json_sequence", |b| {
        b.iter(|| {
            let decoded: Foo = serde_json::from_str(black_box(JSON_SEQUENCE))
                .expect("json map deserializes into Foo");
            black_box(decoded);
        })
    });
}

fn full_json_map(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("full_json_map", |b| {
        b.iter(|| {
            let decoded: Foo =
                serde_json::from_str(black_box(JSON_MAP)).expect("json map deserializes into Foo");
            black_box(decoded);
        })
    });
}

fn full_messagepack_sequence(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("full_messagepack_sequence", |b| {
        b.iter(|| {
            let decoded: Foo = rmp_serde::from_slice(black_box(messagepack_sequence()))
                .expect("messagepack map deserializes into Foo");
            black_box(decoded);
        })
    });
}

fn full_messagepack_map(c: &mut Criterion) {
    verify_fixtures();
    c.bench_function("full_messagepack_map", |b| {
        b.iter(|| {
            let decoded: Foo = rmp_serde::from_slice(black_box(messagepack_map()))
                .expect("messagepack map deserializes into Foo");
            black_box(decoded);
        })
    });
}

criterion_group!(
    deserialize_benches,
    slim_json_sequence,
    slim_json_map,
    slim_messagepack_sequence,
    slim_messagepack_map,
    full_json_sequence,
    full_json_map,
    full_messagepack_sequence,
    full_messagepack_map
);

criterion_main!(deserialize_benches);

const JSON_SEQUENCE: &str = r#"[1, null, [100, "100"], 123456789]"#;
const JSON_MAP: &str =
    r#"{"buz":42,"biz":"helloworld","bar":{"buf":7,"bif":"example"},"bop":123456789}"#;

static MESSAGEPACK_SEQUENCE: OnceLock<Vec<u8>> = OnceLock::new();
static MESSAGEPACK_MAP: OnceLock<Vec<u8>> = OnceLock::new();

fn sample_foo() -> Foo {
    Foo {
        biz: Some("biz".to_string()),
        bar: Bar {
            bif: "99".into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn messagepack_sequence() -> &'static [u8] {
    MESSAGEPACK_SEQUENCE
        .get_or_init(|| rmp_serde::to_vec(&sample_foo()).expect("sequence serialization"))
}

fn messagepack_map() -> &'static [u8] {
    MESSAGEPACK_MAP
        .get_or_init(|| rmp_serde::to_vec_named(&sample_foo()).expect("map serialization"))
}

fn verify_fixtures() {
    let seq = serde_json::from_str::<SlimFoo>(JSON_SEQUENCE).expect("json sequence should parse");
    let map = serde_json::from_str::<SlimFoo>(JSON_MAP).expect("json map should parse");
    assert!(seq.biz.is_none());
    assert_eq!(map.biz.as_deref(), Some("helloworld"));
    assert_eq!(map.bar.bif, "example");
    let foo_map =
        serde_json::from_str::<Foo>(JSON_MAP).expect("json map should parse into full Foo");
    assert_eq!(foo_map.biz.as_deref(), Some("helloworld"));
    let rmp_seq = rmp_serde::from_slice::<SlimFoo>(messagepack_sequence()).expect("rmp seq ok");
    let rmp_map = rmp_serde::from_slice::<SlimFoo>(messagepack_map()).expect("rmp map ok");
    assert_eq!(rmp_seq.biz.as_deref(), Some("biz"));
    assert_eq!(rmp_map.bar.bif, "99");
    let foo_rmp = rmp_serde::from_slice::<Foo>(messagepack_map())
        .expect("messagepack map -> Foo should work");
    assert_eq!(foo_rmp.biz.as_deref(), Some("biz"));
}
