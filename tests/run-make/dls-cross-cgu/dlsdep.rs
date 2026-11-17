#![no_std]

static mut DLS_DEP_PRIVATE: u32 = 5;

pub fn bump_dls_dep() -> u32 {
    unsafe {
        DLS_DEP_PRIVATE += 1;
        DLS_DEP_PRIVATE
    }
}
