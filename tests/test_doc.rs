#![allow(clippy::let_underscore_untyped)]

use paste::paste;

#[test]
fn test_paste_doc() {
    macro_rules! m {
        ($ret:ident) => {
            paste! {
                #[doc = "Create a new [`" $ret "`] object."]
                fn new() -> $ret { todo!() }
            }
        };
    }

    struct Paste;
    m!(Paste);

    let _ = new;
}

macro_rules! get_doc {
    (#[doc = $literal:tt]) => {
        $literal
    };
}

#[test]
fn test_escaping() {
    let doc = paste! {
        get_doc!(#[doc = "s\"" r#"r#""#])
    };

    let expected = "s\"r#\"";
    assert_eq!(doc, expected);
}

#[test]
fn test_literals() {
    let doc = paste! {
        get_doc!(#[doc = "int=" 0x1 " bool=" true " float=" 0.01])
    };

    let expected = "int=0x1 bool=true float=0.01";
    assert_eq!(doc, expected);
}

#[test]
fn test_case() {
    let doc = paste! {
        get_doc!(#[doc = "HTTP " get:upper "!"])
    };

    let expected = "HTTP GET!";
    assert_eq!(doc, expected);
}

// https://github.com/dtolnay/paste/issues/63
#[test]
fn test_stringify() {
    macro_rules! create {
        ($doc:expr) => {
            paste! {
                #[doc = $doc]
                pub struct Struct;
            }
        };
    }

    macro_rules! forward {
        ($name:ident) => {
            create!(stringify!($name));
        };
    }

    forward!(documentation);

    let _ = Struct;
}

#[test]
fn test_leading_lifetime() {
    let doc = paste! {
        get_doc!(#[doc = 'a " is a lifetime"])
    };
    assert_eq!(doc, "'a is a lifetime");
}

#[test]
fn test_case_with_escapes() {
    let doc = paste! {
        get_doc!(#[doc = "line\n\ttab \u{e9}\x41 \"q\" \\n":upper "\n"])
    };
    assert_eq!(doc, "LINE\n\tTAB \u{c9}A \"Q\" \\N\n");

    let doc = paste! {
        get_doc!(#[doc = "a_b\x41":camel "!"])
    };
    assert_eq!(doc, "ABA!");

    let doc = paste! {
        get_doc!(#[doc = "A\x42C\u{44}":snake:upper "!"])
    };
    assert_eq!(doc, "A_B_C_D!");

    let doc = paste! {
        get_doc!(#[doc = r"\N \u{E9}":lower r#" "Q" "#:lower])
    };
    assert_eq!(doc, r#"\n \u{e9} "q" "#);
}

#[test]
fn test_line_continuation() {
    let doc = paste! {
        get_doc!(#[doc = "one \
                          two\
                          " " three" " \
                          four"])
    };
    assert_eq!(doc, "one two three four");
}

// The way in which a string is written stays the same.
#[test]
fn test_repr() {
    let repr = paste! {
        stringify!(#[doc = "it's \x41 \u{e9} \u{1f600}\n" "\"\\" r#"it's "é""# "é"])
    };
    assert_eq!(
        repr.replace(' ', ""),
        r#"#[doc="it's\x41\u{e9}\u{1f600}\n\"\\it\'s\"\u{e9}\"é"]"#,
    );
}
