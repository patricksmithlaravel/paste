// The .stderr files hold the exact output of one nightly compiler, the one that is
// pinned in the job "UI tests" of .github/workflows/ci.yml. Other nightlies may
// print the same errors differently, which makes this test fail without a defect in
// the crate. To skip it, run `cargo test -- --exact --skip ui`.
//
// To move to a newer nightly, change the date in the workflow, then run
//
//     TRYBUILD=overwrite cargo +nightly-YYYY-MM-DD test --test compiletest
//
// with the same date and review the diff of the .stderr files. Only the
// presentation of the errors should change.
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
