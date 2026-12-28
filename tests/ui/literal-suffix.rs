use paste::paste;

paste! {
    fn [<x "a"b>]() {}
}

paste! {
    fn [<x 'a'é>]() {}
}

paste! {
    fn [<x '\u{30}'日>]() {}
}

fn main() {}
