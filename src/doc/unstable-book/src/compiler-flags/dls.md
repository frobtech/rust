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
architectures; the option is ignored, with a warning, elsewhere. By default it
only affects code generated for shared objects (`-C relocation-model=pic`); see
[`-Z dls-pie`](dls-pie.md) to also enable it for dynamic PIE executables
(which compiles the executable as shared-object PIC, including general-dynamic
TLS unless overridden by `-Z tls-model`).

Because globals in dynamically linked storage have no fixed offset from code,
`-Z dls=yes` accesses eligible definitions and declarations (including `extern`
statics and cross-crate mutable statics) through the GOT even when
`-Z direct-access-external-data=yes` is enabled. Under LTO (Fat LTO, ThinLTO,
or linker-plugin LTO), definitions from crates compiled without `-Z dls` keep
their ordinary section placement (via LLVM's `"no-dls-placement"` attribute),
while merged or imported code accesses eligible mutable globals through the GOT.

When linking, `-Z dls=yes` passes `-z dls` to the linker for shared objects
(`cdylib`, `dylib`, `proc-macro`, and `sdylib` crates) so that their
dynamically linked storage is kept in a `PT_DLS` segment. Executables omit
`-z dls`, leaving the linker at its `-z nodls` default to merge dynamically
linked storage back into ordinary `.data` and `.bss` so the same compiled
libraries, including the standard library, can be linked into both shared
objects and executables without passing `-z nodls` to linkers that do not
recognize it.

Individual statics can be excluded with the
[`no_dls`](../language-features/no-dls.md)
attribute.
