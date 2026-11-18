# `dls-pie`

This feature is an experiment and does not have a tracking issue yet.

------------------------

Option `-Z dls-pie` extends [`-Z dls`](dls.md) so that position-independent
executables (`PIE`) also place their own eligible mutable statics in ELF
dynamically linked storage (`SHF_DLS` sections `.dlsdata` and `.dlsbss`) and
link with `-z dls` to retain a `PT_DLS` segment when dynamically linked.

Supported values for this option are:

- `yes` - Place eligible mutable statics of dynamic PIE executables in
  dynamically linked storage, and pass `-z dls` when linking a dynamic PIE
  executable. Because LLVM's PIE mode assumes module globals reside at fixed
  offsets from the executable, this omits the LLVM `PIE Level` module flag and
  compiles the executable as shared-object PIC (`PIC Level`), which also uses
  shared-object addressing modes such as general-dynamic TLS unless overridden
  by `-Z tls-model`. This also implies `-Z dls=yes` unless `-Z dls=no` is
  explicitly specified.
- `no` - Leave executable statics in ordinary `.data` and `.bss` sections and
  omit `-z dls` when linking executables so the linker defaults to `-z nodls`
  (the default).

Static PIE executables (`-C target-feature=+crt-static`) have no dynamic linker
at runtime, so they keep ordinary `.data` and `.bss` codegen and omit `-z dls`
so library dynamically linked storage is merged back into ordinary data.
