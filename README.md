Macros for all your token pasting needs
=======================================

[<img alt="github" src="https://img.shields.io/badge/github-patricksmithlaravel/paste-8da0cb?style=for-the-badge&labelColor=555555&logo=github" height="20">](https://github.com/patricksmithlaravel/paste)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/patricksmithlaravel/paste/ci.yml?branch=master&style=for-the-badge" height="20">](https://github.com/patricksmithlaravel/paste/actions?query=branch%3Amaster)

This is a maintained fork of [dtolnay/paste], which is archived. It receives bug
fixes only, listed in [CHANGELOG.md](CHANGELOG.md). It is not published on
crates.io.

[dtolnay/paste]: https://github.com/dtolnay/paste

The nightly-only [`concat_idents!`] macro in the Rust standard library is
notoriously underpowered in that its concatenated identifiers can only refer to
existing items, they can never be used to define something new.

[`concat_idents!`]: https://doc.rust-lang.org/std/macro.concat_idents.html

This crate provides a flexible way to paste together identifiers in a macro,
including using pasted identifiers to define new items.

```toml
[dependencies]
paste = "1.0"

[patch.crates-io]
paste = { git = "https://github.com/patricksmithlaravel/paste", rev = "<commit>" }
```

Replace `<commit>` by the full hash of the commit that a release tag of this
repository points to. For the tag `1.0.16`, this command prints it:

```console
git ls-remote https://github.com/patricksmithlaravel/paste 'refs/tags/1.0.16^{}'
```

The patch belongs in the Cargo.toml of the workspace root, and also applies to dependencies which use
`paste`. Tools based on the RustSec advisory database may continue to report
[RUSTSEC-2024-0436], because it is about the name `paste` on crates.io.

[RUSTSEC-2024-0436]: https://rustsec.org/advisories/RUSTSEC-2024-0436.html

This approach works with any Rust compiler 1.54+.

<br>

## Pasting identifiers

Within the `paste!` macro, identifiers inside `[<`...`>]` are pasted together to
form a single identifier.

```rust
use paste::paste;

paste! {
    // Defines a const called `QRST`.
    const [<Q R S T>]: &str = "success!";
}

fn main() {
    assert_eq!(
        paste! { [<Q R S T>].len() },
        8,
    );
}
```

<br>

## More elaborate example

The next example shows a macro that generates accessor methods for some struct
fields. It demonstrates how you might find it useful to bundle a paste
invocation inside of a macro\_rules macro.

```rust
use paste::paste;

macro_rules! make_a_struct_and_getters {
    ($name:ident { $($field:ident),* }) => {
        // Define a struct. This expands to:
        //
        //     pub struct S {
        //         a: String,
        //         b: String,
        //         c: String,
        //     }
        pub struct $name {
            $(
                $field: String,
            )*
        }

        // Build an impl block with getters. This expands to:
        //
        //     impl S {
        //         pub fn get_a(&self) -> &str { &self.a }
        //         pub fn get_b(&self) -> &str { &self.b }
        //         pub fn get_c(&self) -> &str { &self.c }
        //     }
        paste! {
            impl $name {
                $(
                    pub fn [<get_ $field>](&self) -> &str {
                        &self.$field
                    }
                )*
            }
        }
    }
}

make_a_struct_and_getters!(S { a, b, c });

fn call_some_getters(s: &S) -> bool {
    s.get_a() == s.get_b() && s.get_c().is_empty()
}
```

<br>

## Case conversion

Use `$var:lower` or `$var:upper` in the segment list to convert an interpolated
segment to lower- or uppercase as part of the paste. For example, `[<ld_
$reg:lower _expr>]` would paste to `ld_bc_expr` if invoked with $reg=`Bc`.

Use `$var:snake` to convert CamelCase input to snake\_case.
Use `$var:camel` to convert snake\_case to CamelCase.
These compose, so for example `$var:snake:upper` would give you SCREAMING\_CASE.

The precise Unicode conversions are as defined by [`str::to_lowercase`] and
[`str::to_uppercase`].

[`str::to_lowercase`]: https://doc.rust-lang.org/std/primitive.str.html#method.to_lowercase
[`str::to_uppercase`]: https://doc.rust-lang.org/std/primitive.str.html#method.to_uppercase

<br>

## Pasting documentation strings

Within the `paste!` macro, arguments to a #\[doc ...\] attribute are implicitly
concatenated together to form a coherent documentation string.

```rust
use paste::paste;

macro_rules! method_new {
    ($ret:ident) => {
        paste! {
            #[doc = "Create a new `" $ret "` object."]
            pub fn new() -> $ret { todo!() }
        }
    };
}

pub struct Paste {}

method_new!(Paste);  // expands to #[doc = "Create a new `Paste` object"]
```

<br>

## Known limitations

- **Expression fragments lose their grouping.** When `paste!` pastes something,
  rustc ignores the invisible grouping around `$e:expr` fragments of a
  surrounding macro\_rules macro. With `$e` being `1 + 1`, the expression
  `2 * $e` inside of `paste!` evaluates to 3. This is a limitation of procedural
  macros in rustc ([dtolnay/paste#94]). Workaround: write `($e)` in the macro
  body.

- **Environment variables are not tracked.** In `[<Lib env!("NAME")>]`, Cargo
  does not know about the use of the variable, so changing it does not cause a
  rebuild. Workaround: print `cargo:rerun-if-env-changed=NAME` in the build
  script of your crate.

- **Raw identifiers lose their `r#`.** `[<r#type>]` becomes the keyword `type`,
  as does `[<ty pe>]` ([dtolnay/paste#74]). Workaround: add a segment so that
  the result is not a keyword, for example `[<r#type _>]`.

- **Case conversion is simple.** `:snake` inserts an underscore in front of every
  uppercase letter, so `HTTPServer:snake` becomes `h_t_t_p_server`. `:camel`
  results in PascalCase, and drops leading, trailing, and repeated underscores.
  Workaround: write the name as `HttpServer`, or pass the converted name to your
  macro as a separate argument.

- **A modifier applies to the preceding segment only.** `[<foo Bar:upper>]`
  becomes `fooBAR`. Workaround: repeat the modifier after each segment.

- **Pasting of attribute values is not limited to `doc`.** Anything of the form
  `#[name = "a" "b"]` or `#[name(key = "a" ident)]` is concatenated into a
  single string literal if there is more than one token, all of them being
  identifiers, string literals, numbers, lifetimes, or modifiers. Workaround:
  apply an attribute which needs the separate tokens outside of `paste!`.

- **Dashes become underscores.** In string and character literals and in the
  value of `env!`, inside of `[<`...`>]`, any `-` is replaced by `_`. A numeric
  literal containing `-`, like `1e-5`, is an error.

[dtolnay/paste#74]: https://github.com/dtolnay/paste/issues/74
[dtolnay/paste#94]: https://github.com/dtolnay/paste/issues/94

<br>

#### License

<sup>
Licensed under either of <a href="LICENSE-APACHE">Apache License, Version
2.0</a> or <a href="LICENSE-MIT">MIT license</a> at your option.
</sup>

<br>

<sub>
Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
</sub>
