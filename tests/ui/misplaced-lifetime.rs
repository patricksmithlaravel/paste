use paste::paste;

paste! {
    fn f<[<x '_y>]>() {}
}

paste! {
    fn f<[<'a 'b>]>() {}
}

paste! {
    #[doc = "abc" 'b "def"]
    struct A;
}

fn main() {}
