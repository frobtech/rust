//! Check that `-Zdls` adds the `dls` module flag when generating
//! position-independent code for shared objects, and for dynamic PIE
//! executables only when `-Zdls-pie` is also enabled.
//@ only-linux
//@ only-x86_64
//@ needs-dynamic-linking
//@ revisions: DYLIB CDYLIB RLIB DISABLED UNSET FUCHSIA_UNSET FUCHSIA_DISABLED
//@ revisions: BIN BIN_PIE BIN_REL_PIE BIN_STATIC_PIE BIN_NOPIC PIE NOPIC MIXED_LIB
//@ [DYLIB] compile-flags: --crate-type=dylib -Crelocation-model=pic -Zdls=yes
//@ [CDYLIB] compile-flags: --crate-type=cdylib -Crelocation-model=pic -Zdls=yes
//@ [RLIB] compile-flags: --crate-type=rlib -Crelocation-model=pic -Zdls=yes
//@ [DISABLED] compile-flags: --crate-type=rlib -Crelocation-model=pic -Zdls=no
//@ [UNSET] compile-flags: --crate-type=rlib -Crelocation-model=pic
//@ [FUCHSIA_UNSET] add-minicore
//@ [FUCHSIA_UNSET] compile-flags: --crate-type=rlib --target=x86_64-unknown-fuchsia
//@ [FUCHSIA_UNSET] compile-flags: -Crelocation-model=pic
//@ [FUCHSIA_UNSET] needs-llvm-components: x86
//@ [FUCHSIA_DISABLED] add-minicore
//@ [FUCHSIA_DISABLED] compile-flags: --crate-type=rlib --target=x86_64-unknown-fuchsia
//@ [FUCHSIA_DISABLED] compile-flags: -Crelocation-model=pic -Zdls=no
//@ [FUCHSIA_DISABLED] needs-llvm-components: x86
//@ [BIN] compile-flags: --crate-type=bin -Crelocation-model=pic -Zdls=yes
//@ [BIN_PIE] compile-flags: --crate-type=bin -Crelocation-model=pic -Zdls=yes -Zdls-pie=yes
//@ [BIN_REL_PIE] compile-flags: --crate-type=bin -Crelocation-model=pie -Zdls-pie=yes
//@ [BIN_STATIC_PIE] compile-flags: --crate-type=bin -Crelocation-model=pic
//@ [BIN_STATIC_PIE] compile-flags: -Ctarget-feature=+crt-static -Zdls=yes -Zdls-pie=yes
//@ [BIN_NOPIC] compile-flags: --crate-type=bin -Crelocation-model=static -Zdls=yes -Zdls-pie=yes
//@ [PIE] compile-flags: --crate-type=rlib -Crelocation-model=pie -Zdls=yes
//@ [NOPIC] compile-flags: --crate-type=rlib -Crelocation-model=static -Zdls=yes
//@ [MIXED_LIB] compile-flags: --crate-type=rlib --crate-type=cdylib
//@ [MIXED_LIB] compile-flags: -Crelocation-model=pic -Zdls=yes

#![cfg_attr(target_os = "fuchsia", feature(no_core), no_core)]

#[cfg(target_os = "fuchsia")]
extern crate minicore;
#[cfg(target_os = "fuchsia")]
use minicore::*;

#[no_mangle]
pub static mut COUNTER: u32 = 0;

pub fn main() {}

// DYLIB: !{i32 1, !"dls", i32 1}
// CDYLIB: !{i32 1, !"dls", i32 1}
// RLIB: !{i32 1, !"dls", i32 1}
// DISABLED-NOT: !"dls"
// UNSET-NOT: !"dls"
// FUCHSIA_UNSET-NOT: !"dls"
// FUCHSIA_DISABLED-NOT: !"dls"
// BIN-NOT: !"dls"
// BIN_PIE-NOT: !"PIE Level"
// BIN_PIE: !{i32 1, !"dls", i32 1}
// BIN_PIE-NOT: !"PIE Level"
// BIN_REL_PIE-NOT: !"PIE Level"
// BIN_REL_PIE: !{i32 1, !"dls", i32 1}
// BIN_REL_PIE-NOT: !"PIE Level"
// BIN_STATIC_PIE-NOT: !"dls"
// BIN_NOPIC-NOT: !"dls"
// PIE-NOT: !"dls"
// NOPIC-NOT: !"dls"
// MIXED_LIB-NOT: !"PIE Level"
// MIXED_LIB: !{i32 1, !"dls", i32 1}
// MIXED_LIB-NOT: !"PIE Level"
