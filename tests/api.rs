//! Public-API tests. Placeholders: replace with tests of the crate's real API.
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]
#![cfg_attr(coverage_nightly, coverage(off))]

use pretty_assertions::assert_eq;
use proptest::prelude::*;

#[test]
fn add_zero() {
    assert_eq!({{crate_name}}::add(7, 0), 7);
}

proptest! {
    #[test]
    fn add_commutes(a in 0..=u64::from(u32::MAX), b in 0..=u64::from(u32::MAX)) {
        prop_assert_eq!({{crate_name}}::add(a, b), {{crate_name}}::add(b, a));
    }
}
