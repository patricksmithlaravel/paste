use paste::paste;

fn f() -> &'static str {
    paste! { [<1 2>] }
}

fn main() {}
