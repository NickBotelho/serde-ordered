mod backend;
mod frontend;

use proc_macro::TokenStream;
use syn::parse_macro_input;

use crate::frontend::OrderedDeserialization;

///A procedural macro for deserializing ordered arrays into keyed structs using Serde.
#[proc_macro_derive(DeserializeOrdered, attributes(order))]
pub fn derive_order(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as OrderedDeserialization);

    match backend::generate(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
