use std::sync::atomic::AtomicUsize;

#[no_mangle]
pub static EXTERN_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[no_mangle]
pub static EXTERN_FROZEN: [u32; 4] = [1, 2, 3, 4];
