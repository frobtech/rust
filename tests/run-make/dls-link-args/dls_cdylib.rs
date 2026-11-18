#![feature(no_core)]
#![no_core]
#![no_main]

extern crate dls_rlib;
extern crate minicore;

pub static mut CDYLIB_INIT: usize = 33;
pub static mut CDYLIB_ZERO: usize = 0;

// A pointer to non-exported dynamically linked storage needs a relative relocation biased by
// the dynamic linker's arena base (`DT_DLS_RELR`). Neither static is exported (not even from a
// `dylib`), and the pointer is updated at runtime so that it cannot be optimized into a constant.
static mut CDYLIB_LOCAL: usize = 55;
static mut CDYLIB_LOCAL_PTR: *mut usize = &raw mut CDYLIB_LOCAL;

static LOCAL_A: usize = 303;
static LOCAL_B: usize = 404;
static mut CDYLIB_PTRS: (*const usize, *const usize, *const usize, *const usize) =
    (&raw const LOCAL_A, &raw const LOCAL_B, &raw const LOCAL_A, &raw const LOCAL_B);

#[no_mangle]
pub extern "C" fn run_cdylib(out: *mut usize, next: *const usize) -> usize {
    unsafe {
        let p0 = CDYLIB_PTRS.0;
        CDYLIB_PTRS.0 = CDYLIB_PTRS.1;
        CDYLIB_PTRS.1 = CDYLIB_PTRS.2;
        CDYLIB_PTRS.2 = CDYLIB_PTRS.3;
        CDYLIB_PTRS.3 = next;

        let prev = CDYLIB_INIT;
        *CDYLIB_LOCAL_PTR = prev;
        CDYLIB_LOCAL_PTR = out;
        CDYLIB_INIT = CDYLIB_ZERO;
        CDYLIB_ZERO = *p0;
        dls_rlib::step_rlib(out, p0);
        prev
    }
}
