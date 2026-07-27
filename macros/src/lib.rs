#[macro_use]
extern crate quote;
mod day_main;
mod day_test;
mod derive_from_repr;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error};

#[proc_macro_derive(FromRepr, attributes(display, default))]
pub fn from_repr_enum(input: TokenStream) -> TokenStream {
    derive_from_repr::generate_from(syn::parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

#[proc_macro]
pub fn day_test(input: TokenStream) -> TokenStream {
    day_test::generate_from(syn::parse_macro_input!(input as day_test::DayTestArgs))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

#[proc_macro]
pub fn day_main(input: TokenStream) -> TokenStream {
    day_main::generate_from(syn::parse_macro_input!(input as day_main::DayMainArgs))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}
