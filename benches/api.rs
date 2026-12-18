//! Benchmarks of the public API. Placeholder: replace with benchmarks of the crate's real API.

use divan::black_box;

fn main() {
    divan::main();
}

#[divan::bench]
fn add() -> u64 {
    {{crate_name}}::add(black_box(2), black_box(3))
}
