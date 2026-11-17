//! Check that `#[unsafe(no_dls)]` is reported by the `unsafe_code` lint.
#![feature(no_dls)]
#![deny(unsafe_code)]
#![crate_type = "lib"]

use std::sync::atomic::AtomicUsize;

#[unsafe(no_dls)] //~ ERROR usage of the unsafe `no_dls` attribute
pub static COUNTER: AtomicUsize = AtomicUsize::new(0);
