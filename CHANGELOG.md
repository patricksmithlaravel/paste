# Changelog

## 1.0.16

First release of this fork of [dtolnay/paste]. It is a drop-in replacement for
1.0.15, except for the input listed below.

### Now an error, previously accepted

- A numeric literal containing `-` inside of `[<`...`>]`. `[<1e-5>]` silently
  became `1e_5`, which is 100000. This includes uses in an identifier, where
  `[<x 1e-5>]` became `x1e_5`; write `[<x "1e-5">]` for that.
- A lifetime which is not the first segment. The apostrophe used to be moved to
  the front, so `[<x '_y>]` became `'x_y`, and `#[doc = "abc" 'b]` became
  `"'abcb"`.
- C string literals in a pasted attribute value. They were taken for raw strings.
- A raw string literal with a suffix, as in `r"abc"suffix`, in a pasted attribute
  value. The suffix was silently dropped.

### Fixed

- Case modifiers on a string literal in an attribute apply to the value of the
  string, not to the letters in its escape sequences. `#[doc = "line\n":upper
  "."]` failed to compile, and `"a_b\x41":camel` gave a wrong result.
- A line continuation (`\` at the end of a line) at the end of a string literal in
  an attribute no longer removes the leading whitespace of the next segment.
- A string literal with a suffix in a pasted attribute value, as in `"abc"suffix`,
  is reported as an unsupported literal. It used to panic, as did some literals
  with a non-ASCII suffix inside of `[<`...`>]`.
- `env!` reports a variable whose value is not valid Unicode as such, not as
  missing.
- `env!` decodes escape sequences in the name of the variable.
- Compiler errors about a pasted numeric literal point to the `[<`...`>]`, not to
  the whole macro call.
- Errors are emitted using `::core::compile_error!`, so they no longer depend on
  what `compile_error!` refers to at the call site. The compiler adds a note that
  the error originates in the macro `paste`.

### Changed

- The minimum supported Rust version is 1.54, previously 1.31. There is no longer
  a build script.
- Known limitations are documented.

[dtolnay/paste]: https://github.com/dtolnay/paste
