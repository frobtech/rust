//! Check that `-Zdls` accepts boolean values.
//@ revisions: bare yes no
//@ check-pass
//@[bare] compile-flags: -Zdls
//@[yes] compile-flags: -Zdls=yes
//@[no] compile-flags: -Zdls=no
#![crate_type = "lib"]

pub static mut COUNTER: u32 = 0;
