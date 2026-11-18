#![feature(no_core)]
#![no_core]

extern crate minicore;

pub static mut RLIB_INIT: usize = 11;
pub static mut RLIB_ZERO: usize = 0;

#[unsafe(link_section = "custom_dls_sec")]
pub static mut RLIB_CUSTOM: usize = 22;

static TARGET_A: usize = 101;
static TARGET_B: usize = 202;
static mut RLIB_PTRS: (*const usize, *const usize, *const usize, *const usize) =
    (&raw const TARGET_A, &raw const TARGET_B, &raw const TARGET_A, &raw const TARGET_B);

#[inline(never)]
pub fn step_rlib(out: *mut usize, next: *const usize) {
    unsafe {
        let p0 = RLIB_PTRS.0;
        RLIB_PTRS.0 = RLIB_PTRS.1;
        RLIB_PTRS.1 = RLIB_PTRS.2;
        RLIB_PTRS.2 = RLIB_PTRS.3;
        RLIB_PTRS.3 = next;

        let prev_init = RLIB_INIT;
        RLIB_INIT = RLIB_ZERO;
        RLIB_ZERO = RLIB_CUSTOM;
        RLIB_CUSTOM = *p0;
        *out = prev_init;
    }
}
