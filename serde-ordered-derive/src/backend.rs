use std::collections::HashSet;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{GenericParam, Ident, Lifetime, LifetimeParam, parse_quote};

use crate::frontend::{FieldOrder, OrderedDeserialization};

pub fn generate(deserialization: OrderedDeserialization) -> syn::Result<TokenStream> {
    let OrderedDeserialization {
        ident,
        generics,
        struct_to_deserialize,
        fields_to_deserialize,
    } = deserialization;

    let mut field_orders = fields_to_deserialize;
    ensure_unique_orders(&field_orders, &struct_to_deserialize)?;

    field_orders.sort();

    let field_names: Vec<_> = field_orders
        .iter()
        .map(|fo| fo.field_name.clone())
        .collect();
    let field_types: Vec<_> = field_orders.iter().map(|fo| fo.dtype.clone()).collect();
    let field_orders_only: Vec<_> = field_orders.iter().map(|fo| fo.order).collect();

    let field_enum = Ident::new("__SerdeOrderedField", Span::call_site());
    let field_enum_variants: Vec<Ident> = field_orders
        .iter()
        .enumerate()
        .map(|(index, _)| Ident::new(&format!("__Field{}", index), Span::call_site()))
        .collect();
    let de_lifetime = Lifetime::new("'__serde_ordered_de", Span::call_site());
    let mut impl_generics = generics.clone();
    impl_generics.params.insert(
        0,
        GenericParam::Lifetime(LifetimeParam::new(de_lifetime.clone())),
    );
    {
        let where_clause = impl_generics.make_where_clause();
        for field_type in &field_types {
            where_clause
                .predicates
                .push(parse_quote!(#field_type: serde::Deserialize<#de_lifetime>));
        }
    }
    let (impl_generics, _, where_clause) = impl_generics.split_for_impl();
    let (visitor_generics, ty_generics, visitor_where_clause) = generics.split_for_impl();

    let tokens = quote! {
        impl #impl_generics serde::Deserialize<#de_lifetime> for #ident #ty_generics #where_clause {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<#de_lifetime>,
            {
                use serde::de::{IgnoredAny, MapAccess, SeqAccess, Unexpected, Visitor};
                use std::fmt;

                const FIELDS: &'static [&'static str] = &[#(stringify!(#field_names)),*];

                #[allow(non_camel_case_types)]
                enum #field_enum {
                    #(#field_enum_variants),*,
                    __Ignore,
                }

                impl<#de_lifetime> serde::Deserialize<#de_lifetime> for #field_enum {
                    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                    where
                        D: serde::Deserializer<#de_lifetime>,
                    {
                        struct FieldVisitor;

                        impl<#de_lifetime> Visitor<#de_lifetime> for FieldVisitor {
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

                struct OrderedVisitor #visitor_generics #visitor_where_clause {
                    marker: ::core::marker::PhantomData<fn() -> #ident #ty_generics>,
                }

                impl #impl_generics Visitor<#de_lifetime> for OrderedVisitor #ty_generics #where_clause {
                    type Value = #ident #ty_generics;

                    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                        formatter.write_str("a struct represented as a sequence or map with ordered fields")
                    }

                    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
                    where
                        A: SeqAccess<#de_lifetime>,
                    {
                        let mut index: usize = 0;

                        #(
                            let mut #field_names: Option<#field_types> = None;
                        )*

                        loop {
                            let handled = match index {
                                #(
                                    #field_orders_only => match seq.next_element::<#field_types>()? {
                                        Some(__serde_ordered_value) => {
                                            #field_names = Some(__serde_ordered_value);
                                            true
                                        }
                                        None => false,
                                    },
                                )*
                                _ => (seq.next_element::<IgnoredAny>()?).is_some(),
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

                        Ok(#ident { #(#field_names),* })
                    }

                    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
                    where
                        A: MapAccess<#de_lifetime>,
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

                        Ok(#ident { #(#field_names),* })
                    }
                }

                deserializer.deserialize_struct(
                    stringify!(#ident),
                    FIELDS,
                    OrderedVisitor {
                        marker: ::core::marker::PhantomData,
                    },
                )
            }
        }
    };

    Ok(tokens)
}

fn ensure_unique_orders(
    field_orders: &[FieldOrder],
    data_struct: &syn::DataStruct,
) -> syn::Result<()> {
    let mut orders = HashSet::new();
    for field in field_orders {
        if !orders.insert(field.order) {
            return Err(syn::Error::new_spanned(
                &data_struct.fields,
                "DeserializeOrdered requires all fields to have unique orders",
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> OrderedDeserialization {
        syn::parse_str::<OrderedDeserialization>(input).expect("test input should parse")
    }

    #[test]
    fn duplicate_orders_error() {
        let ordered = parse(
            r#"
            struct Example {
                #[order(0)]
                a: u8,
                #[order(0)]
                b: u8,
            }
        "#,
        );

        let err = generate(ordered).expect_err("duplicate orders must fail");
        assert!(
            err.to_string()
                .contains("DeserializeOrdered requires all fields to have unique orders")
        );
    }

    #[test]
    fn generates_tokens_for_simple_struct() {
        let ordered = parse(
            r#"
            struct Example {
                #[order(1)]
                b: String,
                #[order(0)]
                a: u8,
            }
        "#,
        );

        let tokens = generate(ordered).expect("generation should succeed");
        let rendered = tokens.to_string();
        assert!(rendered.contains(
            "impl < '__serde_ordered_de > serde :: Deserialize < '__serde_ordered_de > for Example"
        ));
    }
}
