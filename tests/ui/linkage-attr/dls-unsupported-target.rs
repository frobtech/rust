//! Check that `-Zdls` warns and is ignored on unsupported targets.
//@ check-pass
//@ revisions: powerpc64 wasm x32 ilp32
//@ [powerpc64] compile-flags: --target powerpc64le-unknown-linux-gnu
//@ [powerpc64] needs-llvm-components: powerpc
//@ [wasm] compile-flags: --target wasm32-unknown-unknown
//@ [wasm] needs-llvm-components: webassembly
//@ [x32] compile-flags: --target x86_64-unknown-linux-gnux32
//@ [x32] needs-llvm-components: x86
//@ [ilp32] compile-flags: --target aarch64-unknown-linux-gnu_ilp32
//@ [ilp32] needs-llvm-components: aarch64
//@ compile-flags: -Zdls=yes --crate-type=lib

#![feature(no_core)]
#![no_core]

//[powerpc64]~? WARN `-Z dls` is not supported for target powerpc64le-unknown-linux-gnu and will be ignored
//[wasm]~? WARN `-Z dls` is not supported for target wasm32-unknown-unknown and will be ignored
//[x32]~? WARN `-Z dls` is not supported for target x86_64-unknown-linux-gnux32 and will be ignored
//[ilp32]~? WARN `-Z dls` is not supported for target aarch64-unknown-linux-gnu_ilp32 and will be ignored
