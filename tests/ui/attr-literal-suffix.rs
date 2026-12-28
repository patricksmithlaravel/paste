use paste::paste;

paste! {
    #[doc = "abc"suffix "def"]
    struct A;
}

paste! {
    #[doc = "abc"é "def"]
    struct B;
}

paste! {
    #[doc = r#"abc"#suffix "def"]
    struct C;
}

fn main() {}
