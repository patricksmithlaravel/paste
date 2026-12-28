use paste::paste;
use paste_test_suite::with_c_string;

with_c_string! {
    paste! {
        #[doc = "abc" C_STRING]
        struct A;
    }
}

with_c_string! {
    paste! {
        fn [<x C_STRING z>]() {}
    }
}

fn main() {}
