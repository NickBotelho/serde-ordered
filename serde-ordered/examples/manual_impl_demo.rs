#![allow(dead_code)]

use serde::de::{self, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Serialize, Deserialize, Default, Debug)]
struct Foo {
    pub buz: i32,
    pub biz: Option<String>,
    pub bar: Bar,
    pub bop: u64,
}

#[derive(Serialize, Deserialize, Default, Debug)]
struct Bar {
    pub buf: i32,
    pub bif: String,
}

#[derive(Debug)]
struct SlimFoo {
    pub biz: Option<String>,
    pub bar: SlimBar,
}

#[derive(Debug)]
struct SlimBar {
    pub bif: String,
}

impl<'de> Deserialize<'de> for SlimBar {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        const FIELDS: &[&str] = &["bif"];
        deserializer.deserialize_struct("SlimBar", FIELDS, SlimBarVisitor)
    }
}

struct SlimBarVisitor;

impl<'de> Visitor<'de> for SlimBarVisitor {
    type Value = SlimBar;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("SlimBar encoded as an ordered array or map")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        const BIF_ORDER: usize = 1;
        let mut index = 0;
        let mut bif: Option<String> = None;

        loop {
            let handled = match index {
                BIF_ORDER => match seq.next_element::<String>()? {
                    Some(value) => {
                        bif = Some(value);
                        true
                    }
                    None => false,
                },
                _ => match seq.next_element::<IgnoredAny>()? {
                    Some(_) => true,
                    None => false,
                },
            };

            if !handled {
                break;
            }
            index += 1;
        }

        let bif = bif.ok_or_else(|| de::Error::custom("Missing SlimBar::bif"))?;
        Ok(SlimBar { bif })
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut bif: Option<String> = None;

        while let Some(key) = map.next_key::<SlimBarField>()? {
            match key {
                SlimBarField::Bif => {
                    if bif.is_some() {
                        return Err(de::Error::duplicate_field("bif"));
                    }
                    bif = Some(map.next_value()?);
                }
                SlimBarField::Ignore => {
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }

        let bif = bif.ok_or_else(|| de::Error::missing_field("bif"))?;
        Ok(SlimBar { bif })
    }
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "lowercase")]
///With this enum we can call map.next_key::<SlimBarField>()? and get a cheap variant (SlimBarField::Bif or SlimBarField::Ignore) instead of a heap-allocated String,
///making map deserialization faster and letting us skip unknown keys cleanly through the Ignore variant.
enum SlimBarField {
    Bif,
    #[serde(other)]
    Ignore,
}

impl<'de> Deserialize<'de> for SlimFoo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        const FIELDS: &[&str] = &["biz", "bar"];
        deserializer.deserialize_struct("SlimFoo", FIELDS, SlimFooVisitor)
    }
}

struct SlimFooVisitor;

impl<'de> Visitor<'de> for SlimFooVisitor {
    type Value = SlimFoo;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("SlimFoo encoded as an ordered array or map")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        const BIZ_ORDER: usize = 1;
        const BAR_ORDER: usize = 2;

        let mut index = 0;
        let mut biz: Option<Option<String>> = None;
        let mut bar: Option<SlimBar> = None;

        loop {
            let handled = match index {
                BIZ_ORDER => match seq.next_element::<Option<String>>()? {
                    Some(value) => {
                        biz = Some(value);
                        true
                    }
                    None => false,
                },
                BAR_ORDER => match seq.next_element::<SlimBar>()? {
                    Some(value) => {
                        bar = Some(value);
                        true
                    }
                    None => false,
                },
                _ => match seq.next_element::<IgnoredAny>()? {
                    Some(_) => true,
                    None => false,
                },
            };

            if !handled {
                break;
            }
            index += 1;
        }

        let biz = biz.ok_or_else(|| de::Error::custom("Missing ordered entry for biz"))?;
        let bar = bar.ok_or_else(|| de::Error::custom("Missing ordered entry for bar"))?;
        Ok(SlimFoo { biz, bar })
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut biz: Option<Option<String>> = None;
        let mut bar: Option<SlimBar> = None;

        while let Some(key) = map.next_key::<SlimFooField>()? {
            match key {
                SlimFooField::Biz => {
                    if biz.is_some() {
                        return Err(de::Error::duplicate_field("biz"));
                    }
                    biz = Some(map.next_value()?);
                }
                SlimFooField::Bar => {
                    if bar.is_some() {
                        return Err(de::Error::duplicate_field("bar"));
                    }
                    bar = Some(map.next_value()?);
                }
                SlimFooField::Ignore => {
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }

        let biz = biz.ok_or_else(|| de::Error::missing_field("biz"))?;
        let bar = bar.ok_or_else(|| de::Error::missing_field("bar"))?;
        Ok(SlimFoo { biz, bar })
    }
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "lowercase")]
enum SlimFooField {
    Biz,
    Bar,
    #[serde(other)]
    Ignore,
}

fn main() {
    let mut foo = Foo::default();
    foo.biz = Some("biz".to_string());
    foo.bar.bif = "99".into();
    foo.bar.buf = 27;
    foo.buz = 1;
    foo.bop = 88;

    println!("Source Foo: {foo:?}");

    let positional_bytes = rmp_serde::to_vec(&foo).expect("serialize positional");
    let positional_slim: SlimFoo =
        rmp_serde::from_slice(&positional_bytes).expect("positional decode");
    println!("SlimFoo from rmp_serde::to_vec -> {positional_slim:?}");

    let named_bytes = rmp_serde::to_vec_named(&foo).expect("serialize named");
    let named_slim: SlimFoo = rmp_serde::from_slice(&named_bytes).expect("named decode");
    println!("SlimFoo from rmp_serde::to_vec_named -> {named_slim:?}");

    let json = r#"[42, null, [0, "100"]]"#;
    let json_slim: SlimFoo = serde_json::from_str(json).expect("json decode");
    println!("SlimFoo from JSON array literal -> {json_slim:?}");
}
