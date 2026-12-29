extern crate proc_macro;

use proc_macro::{Group, Literal, TokenStream, TokenTree};
use std::ffi::CStr;

#[proc_macro_attribute]
pub fn paste_test(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut iter = args.clone().into_iter();
    match iter.next() {
        Some(TokenTree::Ident(_)) => {}
        _ => panic!("{}", args),
    }
    match iter.next() {
        Some(TokenTree::Punct(ref punct)) if punct.as_char() == '=' => {}
        _ => panic!("{}", args),
    }
    match iter.next() {
        Some(TokenTree::Literal(ref literal)) if literal.to_string().starts_with('"') => {}
        _ => panic!("{}", args),
    }
    match iter.next() {
        None => {}
        _ => panic!("{}", args),
    }
    input
}

// Replaces every `C_STRING` by a C string literal. That kind of literal can not
// be written directly in the tests because it requires the 2021 edition.
#[proc_macro]
pub fn with_c_string(input: TokenStream) -> TokenStream {
    input
        .into_iter()
        .map(|mut token| {
            let span = token.span();
            token = match token {
                TokenTree::Ident(ref ident) if ident.to_string() == "C_STRING" => {
                    let value = CStr::from_bytes_with_nul(b"y\0").unwrap();
                    TokenTree::Literal(Literal::c_string(value))
                }
                TokenTree::Group(group) => {
                    TokenTree::Group(Group::new(group.delimiter(), with_c_string(group.stream())))
                }
                other => other,
            };
            token.set_span(span);
            token
        })
        .collect()
}
