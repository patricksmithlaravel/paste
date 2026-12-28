use paste::paste;

paste! {
    const A: f64 = [<1e-5>];
}

paste! {
    fn [<x 1e-5>]() {}
}

fn main() {}
