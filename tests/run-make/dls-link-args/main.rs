#![cfg_attr(target_os = "fuchsia", feature(no_core), no_core, no_main)]

#[cfg(target_os = "fuchsia")]
extern crate minicore;
#[cfg(target_os = "fuchsia")]
use minicore::*;

#[cfg(not(target_os = "fuchsia"))]
fn main() {}
