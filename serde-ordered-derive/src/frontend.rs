use syn::{
    Data, DataStruct, DeriveInput, Field, Generics, Ident, LitInt, Result,
    parse::{Parse, ParseStream},
};

pub struct OrderedDeserialization {
    pub ident: Ident,
    pub generics: Generics,
    pub struct_to_deserialize: DataStruct,
    pub fields_to_deserialize: Vec<FieldOrder>,
}

impl Parse for OrderedDeserialization {
    fn parse(input: ParseStream) -> Result<Self> {
        let di: DeriveInput = input.parse()?;

        let data_struct: DataStruct = match di.data {
            Data::Struct(s) => s,
            _ => {
                return Err(syn::Error::new_spanned(
                    di,
                    "DeserializeOrdered can only be derived for structs",
                ));
            }
        };

        let fields_to_deserialize = match &data_struct.fields {
            syn::Fields::Named(fields) => fields
                .named
                .iter()
                .cloned()
                .map(FieldOrder::try_from_field)
                .collect::<Result<Vec<_>>>()?,
            syn::Fields::Unnamed(_) => {
                return Err(syn::Error::new_spanned(
                    &data_struct.fields,
                    "DeserializeOrdered only supports structs with named fields",
                ));
            }
            syn::Fields::Unit => {
                return Err(syn::Error::new_spanned(
                    &data_struct.fields,
                    "DeserializeOrdered requires named fields with #[order(N)] attributes",
                ));
            }
        };

        Ok(Self {
            ident: di.ident,
            generics: di.generics,
            struct_to_deserialize: data_struct,
            fields_to_deserialize,
        })
    }
}
#[derive(Clone)]
pub struct FieldOrder {
    pub order: usize,
    pub field_name: Ident,
    pub dtype: syn::Type,
}

impl PartialEq for FieldOrder {
    fn eq(&self, other: &Self) -> bool {
        self.order == other.order
    }
}

impl Eq for FieldOrder {}

impl PartialOrd for FieldOrder {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FieldOrder {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order.cmp(&other.order)
    }
}

impl FieldOrder {
    pub fn try_from_field(field: Field) -> syn::Result<Self> {
        let order_attr = field
            .attrs
            .iter()
            .find(|a| a.path().is_ident("order"))
            .ok_or_else(|| {
                syn::Error::new_spanned(
                    &field,
                    "#[order(N)] attribute must be present on all fields",
                )
            })?;

        let lit: LitInt = order_attr.parse_args()?;
        let order = lit.base10_parse::<usize>()?;
        let field_name = field.ident.clone().ok_or_else(|| {
            syn::Error::new_spanned(
                &field,
                "DeserializeOrdered only supports structs with named fields",
            )
        })?;

        Ok(Self {
            order,
            field_name,
            dtype: field.ty,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> Result<OrderedDeserialization> {
        syn::parse_str::<OrderedDeserialization>(input)
    }

    #[test]
    fn parses_fields_and_orders() {
        let ordered = parse(
            r#"
            struct Example {
                #[order(0)]
                a: u8,
                #[order(1)]
                b: String,
            }
        "#,
        )
        .expect("parses struct with order attributes");

        assert_eq!(ordered.fields_to_deserialize.len(), 2);
        assert_eq!(ordered.fields_to_deserialize[0].order, 0);
        assert_eq!(ordered.fields_to_deserialize[1].order, 1);
        assert_eq!(ordered.fields_to_deserialize[0].field_name.to_string(), "a");
    }

    #[test]
    fn unit_struct_is_error() {
        let err = parse(
            r#"
            struct Empty;
        "#,
        )
        .err()
        .expect("unit struct should fail");

        assert!(
            err.to_string()
                .contains("DeserializeOrdered requires named fields")
        );
    }

    #[test]
    fn missing_order_attribute_is_error() {
        let err = parse(
            r#"
            struct Example {
                value: usize,
            }
        "#,
        )
        .err()
        .expect("parse should fail without order attribute");

        assert!(
            err.to_string()
                .contains("#[order(N)] attribute must be present on all fields")
        );
    }

    #[test]
    fn non_contiguous_orders_parse_successfully() {
        let ordered = parse(
            r#"
            struct Example {
                #[order(0)]
                a: u8,
                #[order(5)]
                b: u8,
            }
        "#,
        )
        .expect("non-contiguous orders should parse");

        let orders: Vec<_> = ordered
            .fields_to_deserialize
            .iter()
            .map(|f| f.order)
            .collect();
        assert_eq!(orders, vec![0, 5]);
    }
}
