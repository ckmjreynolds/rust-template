//! {{description}}
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

use std::process::ExitCode;

fn main() -> ExitCode {
    println!("Hello, world!");
    ExitCode::SUCCESS
}
