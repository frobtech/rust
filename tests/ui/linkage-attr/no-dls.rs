//! Check target and safety validation of `#[unsafe(no_dls)]`.
#![feature(no_dls)]
#![crate_type = "lib"]

use std::sync::atomic::AtomicUsize;

#[unsafe(no_dls)]
pub static COUNTER: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_dls)]
pub static mut MUTABLE: u32 = 0;

#[unsafe(no_dls)]
static IMMUTABLE: u32 = 0;

#[no_dls] //~ ERROR unsafe attribute used without unsafe
pub static MISSING_UNSAFE: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_dls = "yes")] //~ ERROR malformed `no_dls` attribute input
pub static WITH_ARGUMENT: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_dls)] //~ ERROR attribute cannot be used on functions
pub fn function() {}

#[unsafe(no_dls)] //~ ERROR attribute cannot be used on constants
pub const CONSTANT: u32 = 0;

#[unsafe(no_dls)] //~ ERROR attribute cannot be used on structs
pub struct Struct;

extern "C" {
    #[unsafe(no_dls)] //~ ERROR attribute cannot be used on foreign statics
    static FOREIGN: u32;
}
