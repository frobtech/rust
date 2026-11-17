pub mod counter {
    pub(crate) static mut COUNTER: u32 = 0;

    pub(crate) static FROZEN: [u32; 4] = [1, 2, 3, 4];
}

pub mod user {
    #[inline(never)]
    pub fn bump(i: usize) -> u32 {
        unsafe {
            crate::counter::COUNTER += 1;
            crate::counter::COUNTER.wrapping_add(crate::counter::FROZEN[i & 3])
        }
    }
}
