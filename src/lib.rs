//! {{description}}
#![cfg_attr(all(coverage_nightly, test), feature(coverage_attribute))]

/// Adds two numbers. Placeholder: replace with the crate's real API.
///
/// ```
/// assert_eq!({{crate_name}}::add(2, 2), 4);
/// ```
#[must_use]
pub const fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    // Internals are tested here; tests that need only the public API go in `tests/`.
    #[test]
    fn adds() {
        assert_eq!(add(2, 3), 5);
    }
}
