use std::char;
use std::iter::Peekable;
use std::str::Chars;

/// Decodes the escape sequences in the source text between the quotes of a
/// non-raw string literal. Returns None if there is a malformed escape.
pub(crate) fn unescape(source: &str) -> Option<String> {
    let mut value = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            value.push(ch);
            continue;
        }
        value.push(match chars.next()? {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            '0' => '\0',
            ch @ ('\\' | '\'' | '"') => ch,
            'x' => {
                let high = chars.next()?.to_digit(8)?;
                let low = chars.next()?.to_digit(16)?;
                char::from_u32(high * 16 + low)?
            }
            'u' => unescape_unicode(&mut chars)?,
            '\n' => {
                // Line continuation, skips all leading whitespace of the
                // following lines.
                while chars.peek().map_or(false, |ch| is_skipped(*ch)) {
                    chars.next();
                }
                continue;
            }
            _ => return None,
        });
    }
    Some(value)
}

fn unescape_unicode(chars: &mut Peekable<Chars>) -> Option<char> {
    if chars.next()? != '{' {
        return None;
    }
    let mut code = 0u32;
    loop {
        match chars.next()? {
            '}' => return char::from_u32(code),
            '_' => {}
            digit => code = code.checked_mul(16)? + digit.to_digit(16)?,
        }
    }
}

/// Removes a line continuation that has nothing after it.
pub(crate) fn trim_trailing_continuation(source: &str) -> &str {
    let trimmed = source.trim_end_matches(is_skipped);
    let backslashes = trimmed.len() - trimmed.trim_end_matches('\\').len();
    if trimmed.len() < source.len() && backslashes % 2 == 1 {
        &trimmed[..trimmed.len() - 1]
    } else {
        source
    }
}

/// Whitespace that is skipped after a line continuation.
pub(crate) fn is_skipped(ch: char) -> bool {
    ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r'
}

#[cfg(test)]
mod tests {
    use super::{trim_trailing_continuation, unescape};

    #[test]
    fn test_unescape() {
        let decode = |source| unescape(source).unwrap();
        assert_eq!(decode(""), "");
        assert_eq!(decode("h\u{e9}llo\n"), "h\u{e9}llo\n");
        assert_eq!(decode(r#"\n\r\t\0\\\'\""#), "\n\r\t\0\\'\"");
        assert_eq!(decode(r"\x41\x7f\u{41}\u{1_F600}"), "A\x7fA\u{1F600}");
        assert_eq!(decode("a\\\n \t\r\n  b"), "ab");
        assert_eq!(decode(r"\\n"), r"\n");
    }

    #[test]
    fn test_unescape_malformed() {
        for source in &[
            r"\",
            r"\q",
            r"\x4",
            r"\xff",
            r"\u41",
            r"\u{41",
            r"\u{d800}",
            r"\u{fffffffff}",
        ] {
            assert_eq!(unescape(source), None, "{}", source);
        }
    }

    #[test]
    fn test_trim_trailing_continuation() {
        assert_eq!(trim_trailing_continuation("a \\\n  "), "a ");
        assert_eq!(trim_trailing_continuation("a\\\\\n  "), "a\\\\\n  ");
        assert_eq!(trim_trailing_continuation("a\\\n b "), "a\\\n b ");
        assert_eq!(trim_trailing_continuation("a "), "a ");
        assert_eq!(trim_trailing_continuation("a\\\\"), "a\\\\");
    }
}
