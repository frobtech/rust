# `no_dls`

This feature is an experiment and does not have a tracking issue yet.

------

The `#[unsafe(no_dls)]` attribute excludes a `static` from
ELF dynamically linked storage when compiling with
[`-Z dls`](../compiler-flags/dls.md), so that it is
placed in the module's ordinary writable data segment instead. This is
needed for statics that must stay at a fixed offset from the module's code,
such as those referenced PC-relatively from `asm!` or `global_asm!`, or
located by a linker script.

```rust
#![feature(no_dls)]

use std::sync::atomic::{AtomicUsize, Ordering};

#[unsafe(no_dls)]
static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn main() {
    COUNTER.fetch_add(1, Ordering::Relaxed);
}
```

The attribute is only permitted on `static` items defined in Rust (`extern`
statics declared in `unsafe extern` blocks are rejected; their placement is
determined by the defining translation unit), and it has no effect without
`-Z dls`. A writable static with an explicit `#[unsafe(link_section = "...")]`
also receives `SHF_DLS` unless the section name starts with `.` (such as
`.data.foo` or `.init_array`) or a reserved compiler instrumentation prefix, or
the static is marked `#[unsafe(no_dls)]`. Mutable allocations created in a
static's initializer are placed in `.dlsdata` unless the static has
`#[unsafe(no_dls)]`.
