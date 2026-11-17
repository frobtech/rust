#![crate_type = "lib"]

use std::sync::atomic::AtomicUsize;

#[unsafe(no_dls)] //~ ERROR the `no_dls` attribute is an experimental feature
pub static COUNTER: AtomicUsize = AtomicUsize::new(0);
