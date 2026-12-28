#[rustversion::attr(not(nightly), ignore = "requires nightly")]
#[cfg_attr(miri, ignore = "incompatible with miri")]
#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");

    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        // Inherited by the rustc that expands the test case.
        std::env::set_var("PASTE_NOT_UNICODE", OsStr::from_bytes(b"\xff"));
        t.compile_fail("tests/ui/unix/*.rs");
    }
}
