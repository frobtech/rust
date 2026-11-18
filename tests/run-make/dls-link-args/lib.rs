#![feature(export_stable)]
#![cfg_attr(target_os = "fuchsia", feature(no_core), no_core)]

#[cfg(target_os = "fuchsia")]
extern crate minicore;
#[cfg(target_os = "fuchsia")]
use minicore::*;

#[no_mangle]
pub static mut COUNTER: u32 = 0;
