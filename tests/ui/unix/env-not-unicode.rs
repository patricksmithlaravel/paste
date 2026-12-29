use paste::paste;

paste! {
    fn [<a env!("PASTE_NOT_UNICODE") b>]() {}
}

fn main() {}
