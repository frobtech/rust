#![no_std]

extern crate dlsdep;

#[no_mangle]
pub static mut NONDLS_GLOBAL: u32 = 42;

pub fn bump_nondls_inlinable() -> u32 {
    unsafe {
        NONDLS_GLOBAL += 3;
        NONDLS_GLOBAL
    }
}

#[no_mangle]
pub extern "C" fn nondls_imports_dls() -> u32 {
    unsafe {
        NONDLS_GLOBAL += 1;
        NONDLS_GLOBAL + dlsdep::bump_dls_dep()
    }
}
