#![no_std]

extern crate dlsdep;
extern crate nondls;

use core::panic::PanicInfo;

#[no_mangle]
pub static mut DLS_GLOBAL: u32 = 7;

#[no_mangle]
pub extern "C" fn bump_both() -> u32 {
    unsafe {
        DLS_GLOBAL += 1;
        DLS_GLOBAL
            + nondls::bump_nondls_inlinable()
            + nondls::nondls_imports_dls()
            + dlsdep::bump_dls_dep()
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {}
}
