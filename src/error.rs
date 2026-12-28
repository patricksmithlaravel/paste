use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};
use std::iter::FromIterator;

pub type Result<T> = std::result::Result<T, Error>;

pub struct Error {
    begin: Span,
    end: Span,
    msg: String,
}

impl Error {
    pub fn new(span: Span, msg: &str) -> Self {
        Self::new2(span, span, msg)
    }

    pub fn new2(begin: Span, end: Span, msg: &str) -> Self {
        Error {
            begin,
            end,
            msg: msg.to_owned(),
        }
    }

    pub fn to_compile_error(&self) -> TokenStream {
        // In the 2015 edition `::core` would only be looked up in the root of the
        // caller's crate. The edition comes from the span, so use spans that
        // have the edition of this crate.
        let begin = Span::call_site().located_at(self.begin);
        let end = Span::call_site().located_at(self.end);

        let punct = |ch, spacing| {
            let mut punct = Punct::new(ch, spacing);
            punct.set_span(begin);
            TokenTree::Punct(punct)
        };

        // ::core::compile_error! { $msg }
        TokenStream::from_iter(vec![
            punct(':', Spacing::Joint),
            punct(':', Spacing::Alone),
            TokenTree::Ident(Ident::new("core", begin)),
            punct(':', Spacing::Joint),
            punct(':', Spacing::Alone),
            TokenTree::Ident(Ident::new("compile_error", begin)),
            punct('!', Spacing::Alone),
            TokenTree::Group({
                let mut group = Group::new(Delimiter::Brace, {
                    TokenStream::from_iter(vec![TokenTree::Literal({
                        let mut string = Literal::string(&self.msg);
                        string.set_span(end);
                        string
                    })])
                });
                group.set_span(end);
                group
            }),
        ])
    }
}
