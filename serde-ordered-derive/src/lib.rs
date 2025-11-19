use std::collections::HashSet;

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{parse_macro_input, Type, Data, DeriveInput, Field, Fields, LitInt, Result, Ident};

struct FieldOrder {
    pub order: usize,
    pub field_name: Ident,
    pub dtype: Type
}

///A procedural macro for deserializing ordered arrays into keyed structs using Serde.
#[proc_macro_derive(DeserializeOrdered, attributes(order))]
pub fn derive_order(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let fields = match &input.data {
        Data::Struct(data_struct) => match &data_struct.fields {
            Fields::Named(named_field) => &named_field.named,
            _ => return syn::Error::new_spanned(
                &input,
                "DeserializeOrdered only supports structs with named fields",
            ).to_compile_error().into(),
        },
        _ => return syn::Error::new_spanned(
            &input,
            "DeserializeOrdered can only be derived for structs",
        ).to_compile_error().into(),
    };

    let mut field_orders = vec![];

    for field in fields {
        let field_name = field.ident.as_ref().unwrap();

        // Extract #[order(x)] attribute
        let order = match get_order_from_field(field) {
            Ok(order) => order,
            Err(err) => return err.to_compile_error().into(),
        };

        field_orders.push(FieldOrder {
            order,
            field_name: field_name.clone(),
            dtype: field.ty.clone(),
        });
    }

    // Check if every field has an order and that all orders are unique
    let total_fields = fields.len();
    if field_orders.len() != total_fields {
        return syn::Error::new_spanned(
            &input,
            "DeserializeOrdered requires all fields do have #[serde(order = x)]",
        ).to_compile_error().into();
    }

    //Check for duplicate orders
    let orders_set = field_orders.iter().map(|fo| fo.order).collect::<HashSet<_>>();
    if orders_set.len() != total_fields {
        return syn::Error::new_spanned(
            &input,
            "DeserializeOrdered requires all fields to have unique orders",
        ).to_compile_error().into();
    }

    // Sort fields by order index
    field_orders.sort_by_key(|order| order.order);
    let field_names: Vec<_> = field_orders.iter().map(|fo| fo.field_name.to_owned()).collect();
    let field_types: Vec<_> = field_orders.iter().map(|fo| fo.dtype.to_owned()).collect();
    let field_orders_only: Vec<_> = field_orders.iter().map(|fo| fo.order).collect();

    let field_enum = Ident::new("__SerdeOrderedField", Span::call_site());
    let field_enum_variants: Vec<Ident> = field_orders
        .iter()
        .enumerate()
        .map(|(index, _)| Ident::new(&format!("__Field{}", index), Span::call_site()))
        .collect();
    
    // Generate deserialization logic
    let deserialization = quote! {
        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                use serde::de::{IgnoredAny, MapAccess, SeqAccess, Unexpected, Visitor};
                use std::fmt;

                const FIELDS: &'static [&'static str] = &[#(stringify!(#field_names)),*];

                #[allow(non_camel_case_types)]
                enum #field_enum {
                    #(#field_enum_variants),*,
                    __Ignore,
                }

                impl<'de> serde::Deserialize<'de> for #field_enum {
                    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                    where
                        D: serde::Deserializer<'de>,
                    {
                        struct FieldVisitor;

                        impl<'de> Visitor<'de> for FieldVisitor {
                            type Value = #field_enum;

                            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                                formatter.write_str("field identifier")
                            }

                            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
                            where
                                E: serde::de::Error,
                            {
                                match value {
                                    #(stringify!(#field_names) => Ok(#field_enum::#field_enum_variants),)*
                                    _ => Ok(#field_enum::__Ignore),
                                }
                            }

                            fn visit_bytes<E>(self, value: &[u8]) -> Result<Self::Value, E>
                            where
                                E: serde::de::Error,
                            {
                                match std::str::from_utf8(value) {
                                    Ok(s) => self.visit_str(s),
                                    Err(_) => Err(E::invalid_value(Unexpected::Bytes(value), &"field identifier")),
                                }
                            }
                        }

                        deserializer.deserialize_identifier(FieldVisitor)
                    }
                }

                struct OrderedVisitor;

                impl<'de> Visitor<'de> for OrderedVisitor {
                    type Value = #name;

                    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                        formatter.write_str("a struct represented as a sequence or map with ordered fields")
                    }

                    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
                    where
                        A: SeqAccess<'de>,
                    {
                        let mut index: usize = 0;

                        #(
                            let mut #field_names: Option<#field_types> = None;
                        )*

                        loop {
                            let handled = match index {
                                #(
                                    #field_orders_only => match seq.next_element::<#field_types>()? {
                                        Some(value) => {
                                            #field_names = Some(value);
                                            true
                                        }
                                        None => false,
                                    },
                                )*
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

                        #(
                            let #field_names: #field_types = match #field_names {
                                Some(result) => result,
                                None => return Err(serde::de::Error::custom(concat!("Order for ", stringify!(#field_names), " was missing from the sequence"))),
                            };
                        )*

                        Ok(#name { #(#field_names),* })
                    }

                    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
                    where
                        A: MapAccess<'de>,
                    {
                        #(
                            let mut #field_names: Option<#field_types> = None;
                        )*

                        while let Some(key) = map.next_key::<#field_enum>()? {
                            match key {
                                #(
                                    #field_enum::#field_enum_variants => {
                                        if #field_names.is_some() {
                                            return Err(serde::de::Error::duplicate_field(stringify!(#field_names)));
                                        }
                                        #field_names = Some(map.next_value()?);
                                    },
                                )*
                                #field_enum::__Ignore => {
                                    let _: IgnoredAny = map.next_value()?;
                                }
                            }
                        }

                        #(
                            let #field_names: #field_types = match #field_names {
                                Some(result) => result,
                                None => return Err(serde::de::Error::missing_field(stringify!(#field_names))),
                            };
                        )*

                        Ok(#name { #(#field_names),* })
                    }
                }

                deserializer.deserialize_struct(stringify!(#name), FIELDS, OrderedVisitor)
            }
        }
    };

    TokenStream::from(deserialization)
}

//Grabs the order from #[order = ...]
fn get_order_from_field(field: &Field) -> Result<usize> {
    for attribute in &field.attrs {
        if attribute.path().is_ident("order") {
            let order: LitInt = attribute.parse_args()?;
            return Ok(order.base10_parse::<usize>()?);
        }
    }

    Err(syn::Error::new_spanned(
        field,
        "No `order` attribute found, which is required for DeserializeOrdered",
    ))
}
