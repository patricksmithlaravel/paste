use crate::error::{Error, Result};
use crate::escape;
use proc_macro::{token_stream, Delimiter, Ident, Span, TokenTree};
use std::env::VarError;
use std::iter::Peekable;

pub(crate) enum Segment {
    String(LitStr),
    Apostrophe(Span),
    Env(LitStr),
    Modifier(Colon, Ident),
}

pub(crate) struct LitStr {
    pub value: String,
    pub span: Span,
}

pub(crate) struct Colon {
    pub span: Span,
}

pub(crate) fn parse(tokens: &mut Peekable<token_stream::IntoIter>) -> Result<Vec<Segment>> {
    let mut segments = Vec::new();
    while match tokens.peek() {
        None => false,
        Some(TokenTree::Punct(punct)) => punct.as_char() != '>',
        Some(_) => true,
    } {
        match tokens.next().unwrap() {
            TokenTree::Ident(ident) => {
                let mut fragment = ident.to_string();
                if fragment.starts_with("r#") {
                    fragment = fragment.split_off(2);
                }
                if fragment == "env"
                    && match tokens.peek() {
                        Some(TokenTree::Punct(punct)) => punct.as_char() == '!',
                        _ => false,
                    }
                {
                    let bang = tokens.next().unwrap(); // `!`
                    let expect_group = tokens.next();
                    let parenthesized = match &expect_group {
                        Some(TokenTree::Group(group))
                            if group.delimiter() == Delimiter::Parenthesis =>
                        {
                            group
                        }
                        Some(wrong) => return Err(Error::new(wrong.span(), "expected `(`")),
                        None => {
                            return Err(Error::new2(
                                ident.span(),
                                bang.span(),
                                "expected `(` after `env!`",
                            ));
                        }
                    };
                    let mut inner = parenthesized.stream().into_iter();
                    let lit = match inner.next() {
                        Some(TokenTree::Literal(lit)) => lit,
                        Some(wrong) => {
                            return Err(Error::new(wrong.span(), "expected string literal"))
                        }
                        None => {
                            return Err(Error::new2(
                                ident.span(),
                                parenthesized.span(),
                                "expected string literal as argument to env! macro",
                            ))
                        }
                    };
                    let lit_string = lit.to_string();
                    let name = lit_string
                        .strip_prefix('"')
                        .and_then(|rest| rest.strip_suffix('"'))
                        .and_then(escape::unescape);
                    match name {
                        Some(name) => segments.push(Segment::Env(LitStr {
                            value: name,
                            span: lit.span(),
                        })),
                        None => return Err(Error::new(lit.span(), "expected string literal")),
                    }
                    if let Some(unexpected) = inner.next() {
                        return Err(Error::new(
                            unexpected.span(),
                            "unexpected token in env! macro",
                        ));
                    }
                } else {
                    segments.push(Segment::String(LitStr {
                        value: fragment,
                        span: ident.span(),
                    }));
                }
            }
            TokenTree::Literal(lit) => {
                segments.push(Segment::String(LitStr {
                    value: lit.to_string(),
                    span: lit.span(),
                }));
            }
            TokenTree::Punct(punct) => match punct.as_char() {
                '_' => segments.push(Segment::String(LitStr {
                    value: "_".to_owned(),
                    span: punct.span(),
                })),
                '\'' => segments.push(Segment::Apostrophe(punct.span())),
                ':' => {
                    let colon_span = punct.span();
                    let colon = Colon { span: colon_span };
                    let ident = match tokens.next() {
                        Some(TokenTree::Ident(ident)) => ident,
                        wrong => {
                            let span = wrong.as_ref().map_or(colon_span, TokenTree::span);
                            return Err(Error::new(span, "expected identifier after `:`"));
                        }
                    };
                    segments.push(Segment::Modifier(colon, ident));
                }
                _ => return Err(Error::new(punct.span(), "unexpected punct")),
            },
            TokenTree::Group(group) => {
                if group.delimiter() == Delimiter::None {
                    let mut inner = group.stream().into_iter().peekable();
                    let nested = parse(&mut inner)?;
                    if let Some(unexpected) = inner.next() {
                        return Err(Error::new(unexpected.span(), "unexpected token"));
                    }
                    segments.extend(nested);
                } else {
                    return Err(Error::new(group.span(), "unexpected token"));
                }
            }
        }
    }
    Ok(segments)
}

// What kind of token the segments are being pasted into.
#[derive(Copy, Clone, PartialEq)]
pub(crate) enum Content {
    // Identifier, lifetime, or number.
    Ident,
    // Text in between the quotes of a string literal. Segments may contain
    // escape sequences.
    StringLiteral,
}

pub(crate) fn paste(segments: &[Segment], content: Content) -> Result<String> {
    let mut evaluated = Vec::new();
    let mut is_lifetime = false;

    for (i, segment) in segments.iter().enumerate() {
        match segment {
            Segment::String(segment) => {
                evaluated.push(segment.value.clone());
            }
            Segment::Apostrophe(span) => {
                if i > 0 {
                    return Err(Error::new(*span, "unexpected lifetime"));
                }
                is_lifetime = true;
            }
            Segment::Env(var) => {
                let resolved = match std::env::var(&var.value) {
                    Ok(resolved) => resolved,
                    Err(VarError::NotPresent) => {
                        return Err(Error::new(
                            var.span,
                            &format!("no such env var: {:?}", var.value),
                        ));
                    }
                    Err(VarError::NotUnicode(_)) => {
                        return Err(Error::new(
                            var.span,
                            &format!("env var is not valid unicode: {:?}", var.value),
                        ));
                    }
                };
                let resolved = resolved.replace('-', "_");
                evaluated.push(resolved);
            }
            Segment::Modifier(colon, ident) => {
                let last = match evaluated.pop() {
                    Some(last) => last,
                    None => {
                        return Err(Error::new2(colon.span, ident.span(), "unexpected modifier"))
                    }
                };
                let modified = match content {
                    Content::Ident => modify(&last, ident),
                    Content::StringLiteral => modify_escaped(&last, ident),
                };
                match modified {
                    Some(modified) => evaluated.push(modified),
                    None => {
                        return Err(Error::new2(
                            colon.span,
                            ident.span(),
                            "unsupported modifier",
                        ));
                    }
                }
            }
        }
    }

    let mut pasted = String::new();
    if is_lifetime {
        pasted.push('\'');
    }
    for segment in evaluated {
        if content == Content::StringLiteral && segment.starts_with(escape::is_skipped) {
            // Do not let a line continuation at the end of the previous segment
            // swallow the leading whitespace of this one.
            let len = escape::trim_trailing_continuation(&pasted).len();
            pasted.truncate(len);
        }
        pasted.push_str(&segment);
    }
    Ok(pasted)
}

// Applies the modifier to the value of a string whose source text is given,
// not to the letters in its escape sequences.
fn modify_escaped(source: &str, modifier: &Ident) -> Option<String> {
    let modified_source = modify(source, modifier)?;
    let value = match escape::unescape(source) {
        Some(value) => value,
        // Malformed escape, which rustc already reports.
        None => return Some(modified_source),
    };
    let modified_value = modify(&value, modifier)?;
    if escape::unescape(&modified_source).as_ref() == Some(&modified_value) {
        // Keep the way in which the original literal was written.
        Some(modified_source)
    } else {
        Some(modified_value.escape_debug().to_string())
    }
}

// Returns None if there is no such modifier.
fn modify(segment: &str, modifier: &Ident) -> Option<String> {
    match modifier.to_string().as_str() {
        "lower" => Some(segment.to_lowercase()),
        "upper" => Some(segment.to_uppercase()),
        "snake" => {
            let mut acc = String::new();
            let mut prev = '_';
            for ch in segment.chars() {
                if ch.is_uppercase() && prev != '_' {
                    acc.push('_');
                }
                acc.push(ch);
                prev = ch;
            }
            Some(acc.to_lowercase())
        }
        "camel" => {
            let mut acc = String::new();
            let mut prev = '_';
            for ch in segment.chars() {
                if ch != '_' {
                    if prev == '_' {
                        for chu in ch.to_uppercase() {
                            acc.push(chu);
                        }
                    } else if prev.is_uppercase() {
                        for chl in ch.to_lowercase() {
                            acc.push(chl);
                        }
                    } else {
                        acc.push(ch);
                    }
                }
                prev = ch;
            }
            Some(acc)
        }
        _ => None,
    }
}
