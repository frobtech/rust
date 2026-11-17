//! Check that `-Zdls` rejects non-boolean values.
//@ compile-flags: -Zdls=maybe
#![crate_type = "lib"]

//~? ERROR incorrect value `maybe` for unstable option `dls`
