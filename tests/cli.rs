//! End-to-end tests: run the built binary. Placeholders: replace with tests of the real CLI.
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]
#![cfg_attr(coverage_nightly, coverage(off))]

use std::process::Command;

#[test]
fn runs() {
    let out = Command::new(env!("CARGO_BIN_EXE_{{project-name}}")).output().expect("failed to run the binary");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "Hello, world!\n");
}
