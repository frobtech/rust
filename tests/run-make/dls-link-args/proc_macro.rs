extern crate proc_macro;

use proc_macro::TokenStream;

static mut COUNTER: u32 = 0;

#[proc_macro]
pub fn count(_input: TokenStream) -> TokenStream {
    unsafe { COUNTER += 1 };
    TokenStream::new()
}
