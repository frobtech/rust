# `dls`

This feature is an experiment and does not have a tracking issue yet.

------------------------

Option `-Z dls` requests that mutable statics be placed in ELF
*dynamically linked storage*: sections flagged `SHF_DLS` (`.dlsdata` and
`.dlsbss`, or a writable custom `#[unsafe(link_section = "...")]` section whose
name does not start with `.` or a reserved compiler instrumentation prefix),
which the static linker gathers into a `PT_DLS` segment.
Rather than mapping each module's writable data at a fixed offset from its
code, the dynamic linker copies the `PT_DLS` initialization image of
every loaded module into a shared arena, so that many small modules need not
each pay for their own writable pages.

Supported values for this option are:

- `yes` - Place eligible mutable statics in dynamically linked storage.
- `no` - Use ordinary `.data` and `.bss` sections (the default).

Dynamically linked storage is only supported on ELF targets with dynamic
linking for the x86, x86-64 (LP64), AArch64 (LP64), Arm, and RISC-V
architectures; the option is ignored, with a warning, elsewhere. It only
affects code generated for shared objects (`-C relocation-model=pic`).

Because globals in dynamically linked storage have no fixed offset from code,
`-Z dls=yes` accesses eligible definitions and declarations (including `extern`
statics and cross-crate mutable statics) through the GOT even when
`-Z direct-access-external-data=yes` is enabled. Under LTO (Fat LTO, ThinLTO,
or linker-plugin LTO), definitions from crates compiled without `-Z dls` keep
their ordinary section placement (via LLVM's `"no-dls-placement"` attribute),
while merged or imported code accesses eligible mutable globals through the GOT.

Individual statics can be excluded with the
[`no_dls`](../language-features/no-dls.md)
attribute.
