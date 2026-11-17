//! Check how `-Zdls` lowers statics.
//!
//! Mutable statics (`static mut` and statics whose type is not `Freeze`) are placed in dynamically
//! linked storage by LLVM, so they must never be `dso_local` (which would allow access without the
//! GOT), even under `-Zdirect-access-external-data=yes`. Constant statics, statics in reserved
//! dot-prefixed or LLVM-prefixed `#[link_section]` sections, and statics with `#[no_dls]` stay
//! `dso_local`, whereas writable statics in other custom `#[link_section]` sections use
//! dynamically linked storage unless marked `#[no_dls]`.
//@ only-linux
//@ only-x86_64
//@ needs-dynamic-linking
//@ aux-build:dls_aux.rs
//@ revisions: DLS NODLS
//@ compile-flags: -Crelocation-model=pic -Zdirect-access-external-data=yes
//@ [DLS] compile-flags: -Zdls=yes
//@ [NODLS] compile-flags: -Zdls=no

#![crate_type = "lib"]
#![feature(no_dls, sync_unsafe_cell, thread_local)]

extern crate dls_aux;

use std::cell::SyncUnsafeCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use dls_aux::{EXTERN_COUNTER, EXTERN_FROZEN};

// The opt-out attribute is lowered for LLVM even without `-Zdls`, so that it is
// respected if LTO merges this module with one that uses dynamically linked storage.
// CHECK-DAG: @NO_DLS = dso_local {{(local_unnamed_addr )?}}global {{.*}} #[[NO_DLS_ATTRS:[0-9]+]]
#[no_mangle]
#[unsafe(no_dls)]
pub static NO_DLS: AtomicUsize = AtomicUsize::new(0);

// `Freeze` statics are constant and never use dynamically linked storage.
// DLS-DAG: @FROZEN = dso_local {{(local_unnamed_addr )?}}constant {{.*}} #[[NO_DLS_ATTRS]]
// NODLS-DAG: @FROZEN = dso_local {{(local_unnamed_addr )?}}constant {{[^#]*$}}
#[no_mangle]
pub static FROZEN: u32 = 1;

// DLS-DAG: @ATOMIC = {{(local_unnamed_addr )?}}global
// NODLS-DAG: @ATOMIC = dso_local {{(local_unnamed_addr )?}}global
#[no_mangle]
pub static ATOMIC: AtomicUsize = AtomicUsize::new(0);

// DLS-DAG: @ONCE = {{(local_unnamed_addr )?}}global
// NODLS-DAG: @ONCE = dso_local {{(local_unnamed_addr )?}}global
#[no_mangle]
pub static ONCE: OnceLock<u32> = OnceLock::new();

// DLS-DAG: @CELL = {{(local_unnamed_addr )?}}global
// NODLS-DAG: @CELL = dso_local {{(local_unnamed_addr )?}}global
#[no_mangle]
pub static CELL: SyncUnsafeCell<u32> = SyncUnsafeCell::new(0);

// DLS-DAG: @MUTABLE = {{(local_unnamed_addr )?}}global
// NODLS-DAG: @MUTABLE = dso_local {{(local_unnamed_addr )?}}global
#[no_mangle]
pub static mut MUTABLE: u32 = 0;

// Statics in reserved dot-prefixed sections stay where they were put.
// DLS-DAG: @LINK_SECTION = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section ".data.dls_test"{{.*}} #[[NO_DLS_ATTRS]]
// NODLS-DAG: @LINK_SECTION = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section ".data.dls_test"{{[^#]*$}}
#[no_mangle]
#[unsafe(link_section = ".data.dls_test")]
pub static LINK_SECTION: AtomicUsize = AtomicUsize::new(0);

// Statics in sections with reserved LLVM instrumentation and metadata prefixes (such as `__llvm`
// and `llvm_`) also stay where they were put.
// DLS-DAG: @LLVM_SECTION = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section "__llvm_dls_test"{{.*}} #[[NO_DLS_ATTRS]]
// NODLS-DAG: @LLVM_SECTION = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section "__llvm_dls_test"{{[^#]*$}}
#[no_mangle]
#[unsafe(link_section = "__llvm_dls_test")]
pub static LLVM_SECTION: AtomicUsize = AtomicUsize::new(0);

// DLS-DAG: @LLVM_UNDERSCORE_SECTION = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section "llvm_dls_test"{{.*}} #[[NO_DLS_ATTRS]]
// NODLS-DAG: @LLVM_UNDERSCORE_SECTION = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section "llvm_dls_test"{{[^#]*$}}
#[no_mangle]
#[unsafe(link_section = "llvm_dls_test")]
pub static LLVM_UNDERSCORE_SECTION: AtomicUsize = AtomicUsize::new(0);

// Writable statics in custom C-identifier sections receive `SHF_DLS` under `-Zdls`
// unless opted out with `#[unsafe(no_dls)]`.
// DLS-DAG: @CUSTOM_SECTION = {{(local_unnamed_addr )?}}global {{.*}}, section "custom_dls_sec"
// NODLS-DAG: @CUSTOM_SECTION = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section "custom_dls_sec"
#[no_mangle]
#[unsafe(link_section = "custom_dls_sec")]
pub static CUSTOM_SECTION: AtomicUsize = AtomicUsize::new(0);

// CHECK-DAG: @CUSTOM_SECTION_NO_DLS = dso_local {{(local_unnamed_addr )?}}global {{.*}}, section "custom_dls_sec"{{.*}} #[[NO_DLS_ATTRS]]
#[no_mangle]
#[unsafe(link_section = "custom_dls_sec")]
#[unsafe(no_dls)]
pub static CUSTOM_SECTION_NO_DLS: AtomicUsize = AtomicUsize::new(0);

// A mutable allocation created by a static's initializer becomes a nested static, which is
// placed in dynamically linked storage unless the outer static opted out.
// DLS-DAG: @[[NESTED:_R[^ ]*NESTED_POINTER0]] = {{(local_unnamed_addr )?}}global [3 x i8] {{[^#]*$}}
// NODLS-DAG: @[[NESTED:_R[^ ]*NESTED_POINTER0]] = dso_local {{(local_unnamed_addr )?}}global [3 x i8] {{[^#]*$}}
// DLS-DAG: @NESTED_POINTER = {{(local_unnamed_addr )?}}global ptr @[[NESTED]]
// NODLS-DAG: @NESTED_POINTER = dso_local {{(local_unnamed_addr )?}}global ptr @[[NESTED]]
#[no_mangle]
pub static mut NESTED_POINTER: &mut [u8; 3] = &mut [1, 2, 3];

// CHECK-DAG: @[[NESTED_OPT_OUT:_R[^ ]*NESTED_OPT_OUT0]] = dso_local {{(local_unnamed_addr )?}}global [3 x i8] {{.*}} #[[NO_DLS_ATTRS]]
// CHECK-DAG: @NESTED_OPT_OUT = dso_local {{(local_unnamed_addr )?}}global ptr @[[NESTED_OPT_OUT]], {{.*}} #[[NO_DLS_ATTRS]]
#[no_mangle]
#[unsafe(no_dls)]
pub static mut NESTED_OPT_OUT: &mut [u8; 3] = &mut [1, 2, 3];

// Thread-local statics are never in dynamically linked storage.
// CHECK-DAG: @THREAD_LOCAL = dso_local thread_local {{(local_unnamed_addr )?}}global
#[no_mangle]
#[thread_local]
pub static THREAD_LOCAL: AtomicUsize = AtomicUsize::new(0);

// Foreign statics may be defined in dynamically linked storage by another language.
// DLS-DAG: @FOREIGN_COUNTER = external global
// NODLS-DAG: @FOREIGN_COUNTER = external dso_local global
unsafe extern "C" {
    safe static FOREIGN_COUNTER: AtomicUsize;
}

#[no_mangle]
pub fn bump_foreign() -> usize {
    FOREIGN_COUNTER.fetch_add(1, Ordering::Relaxed)
}

// Mutable statics from other crates may also be in dynamically linked storage.
// DLS-DAG: @EXTERN_COUNTER = external global
// NODLS-DAG: @EXTERN_COUNTER = external dso_local global
#[no_mangle]
pub fn bump() -> usize {
    EXTERN_COUNTER.fetch_add(1, Ordering::Relaxed)
}

// Immutable (`Freeze`) statics from other crates are never in dynamically linked storage;
// under `-Zdls` their external declaration carries `"no-dls"` so LLVM knows they stay `dso_local`.
// DLS-DAG: @EXTERN_FROZEN = external dso_local {{(local_unnamed_addr )?}}global [16 x i8] #[[NO_DLS_ATTRS]]
// NODLS-DAG: @EXTERN_FROZEN = external dso_local {{(local_unnamed_addr )?}}global [16 x i8]{{ *$}}
#[no_mangle]
pub fn read_extern_frozen(i: usize) -> u32 {
    EXTERN_FROZEN[i & 3]
}

// CHECK: attributes #[[NO_DLS_ATTRS]] = { "no-dls" }

// DLS: !{i32 1, !"dls", i32 1}
// NODLS-NOT: !"dls"
