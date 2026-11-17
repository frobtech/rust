//! Check that under `-Zdls`:
//! 1. A codegen unit referring to a mutable static defined in another codegen unit does not
//!    declare it hidden (which would make it `dso_local` in LLVM IR and allow PC-relative access),
//!    whereas a cross-CGU declaration of an immutable (`Freeze`) static stays `hidden` and carries
//!    `"no-dls"` so LLVM reaches it via a direct PC-relative relocation (`R_X86_64_PC32`) rather
//!    than the GOT.
//! 2. Multi-CGU `thin-local` LTO (`-O -Ccodegen-units=16`), ThinLTO (`-Clto=thin`), and Fat LTO
//!    (`-Clto=fat`) preserve `.dlsdata`/`.dlsbss` (`SHF_DLS`) and GOT-indirect relocations across
//!    cross-crate inlined imports, while keeping definitions from non-DLS crates in ordinary
//!    `.data`/`.bss` via `"no-dls-placement"`.

//@ only-linux
//@ only-x86_64
//@ needs-dynamic-linking

use std::path::PathBuf;

use run_make_support::path_helpers::{has_extension, shallow_find_files};
use run_make_support::{env_var, llvm_dis, llvm_readobj, rfs, rustc};

/// Returns `(declaration_line, full_ll_contents)` pairs for declarations of `name` across CGUs.
fn declarations(dls: &str, name: &str) -> Vec<(String, String)> {
    let dir = format!("out-{dls}-{name}");
    rfs::create_dir(&dir);
    rustc()
        .input("lib.rs")
        .crate_type("rlib")
        .opt_level("0")
        .codegen_units(16)
        .arg("-Crelocation-model=pic")
        .arg(format!("-Zdls={dls}"))
        .emit("llvm-ir")
        .out_dir(&dir)
        .run();
    let mut declarations = Vec::new();
    for file in shallow_find_files(&dir, |path| has_extension(path, "ll")) {
        let content = rfs::read_to_string(&file);
        for line in content.lines() {
            if line.starts_with('@') && line.contains(name) && line.contains(" = external ") {
                declarations.push((line.to_owned(), content.clone()));
            }
        }
    }
    assert!(!declarations.is_empty(), "no declarations of {name} with -Zdls={dls}");
    declarations
}

fn check_thin_local_cgu_objects() {
    let dir = "out-thin-local";
    rfs::create_dir(dir);
    rustc()
        .input("lib.rs")
        .crate_type("rlib")
        .opt_level("2")
        .codegen_units(16)
        .arg("-Crelocation-model=pic")
        .arg("-Zdls=yes")
        .emit("obj")
        .out_dir(dir)
        .run();
    let objs = shallow_find_files(dir, |path| has_extension(path, "o"));
    assert!(!objs.is_empty(), "expected object files from thin-local LTO");
    let mut saw_dls_section = false;
    let mut saw_counter_got_reloc = false;
    let mut saw_frozen_pc32_reloc = false;
    for obj in objs {
        let out = llvm_readobj()
            .input(&obj)
            .arg("--elf-output-style=LLVM")
            .arg("--sections")
            .arg("--relocations")
            .run();
        let stdout = out.stdout_utf8();
        if stdout.contains("Name: .dlsbss") && stdout.contains("SHF_DLS") {
            saw_dls_section = true;
        }
        for line in stdout.lines() {
            if line.contains("COUNTER") {
                if line.contains("GOTPCREL") {
                    saw_counter_got_reloc = true;
                }
                assert!(
                    !line.contains("R_X86_64_PC32"),
                    "unexpected PC32 relocation against COUNTER in {line}"
                );
            }
            if line.contains("FROZEN") {
                if line.contains("R_X86_64_PC32") {
                    saw_frozen_pc32_reloc = true;
                }
                assert!(
                    !line.contains("GOT"),
                    "unexpected GOT relocation against immutable FROZEN static in {line}"
                );
            }
        }
    }
    assert!(saw_dls_section, "expected .dlsbss with SHF_DLS under thin-local LTO");
    assert!(
        saw_counter_got_reloc,
        "expected GOTPCREL relocation against COUNTER under thin-local LTO"
    );
    assert!(
        saw_frozen_pc32_reloc,
        "expected direct R_X86_64_PC32 relocation against FROZEN under thin-local LTO"
    );
}

fn check_mixed_lto(lto_mode: &str) {
    let dir = format!("out-mixed-{lto_mode}");
    rfs::create_dir(&dir);
    let llvm_bin = PathBuf::from(env_var("LLVM_BIN_DIR"));
    let b_arg = format!("-Clink-arg=-B{}", llvm_bin.display());
    rustc()
        .input("dlsdep.rs")
        .crate_type("rlib")
        .opt_level("2")
        .arg("-Cpanic=abort")
        .arg("-Crelocation-model=pic")
        .arg("-Zdls=yes")
        .out_dir(&dir)
        .run();
    rustc()
        .input("nondls.rs")
        .crate_type("rlib")
        .opt_level("2")
        .arg("-Cpanic=abort")
        .arg("-Crelocation-model=pic")
        .arg("-Zdls=no")
        .arg(format!("-L{dir}"))
        .out_dir(&dir)
        .run();
    rustc()
        .input("mixed.rs")
        .crate_type("cdylib")
        .opt_level("2")
        .arg("-Cpanic=abort")
        .arg("-Crelocation-model=pic")
        .arg("-Zdls=yes")
        .arg(format!("-Clto={lto_mode}"))
        .arg("-Csave-temps")
        .arg(&b_arg)
        .arg("-Clink-arg=-fuse-ld=lld")
        .arg("-Clink-arg=-nostartfiles")
        .arg(format!("-L{dir}"))
        .out_dir(&dir)
        .run();

    if lto_mode == "fat" {
        let bcs = shallow_find_files(&dir, |path| {
            path.to_string_lossy().ends_with(".lto.after-restriction.bc")
        });
        assert!(!bcs.is_empty(), "expected .lto.after-restriction.bc from -Csave-temps");
        let mut saw_no_dls_placement = false;
        for bc in bcs {
            llvm_dis().input(&bc).run();
            let ll = bc.with_extension("ll");
            let ir = rfs::read_to_string(&ll);
            if ir.contains("\"no-dls-placement\"") {
                saw_no_dls_placement = true;
            }
        }
        assert!(saw_no_dls_placement, "expected \"no-dls-placement\" in Fat LTO merged IR");
    }

    let objs = shallow_find_files(&dir, |path| has_extension(path, "o"));
    assert!(!objs.is_empty());
    let mut saw_dls_global = false;
    let mut saw_dls_dep_private = false;
    let mut saw_nondls_global = false;
    for obj in objs {
        let out = llvm_readobj()
            .input(&obj)
            .arg("--elf-output-style=LLVM")
            .arg("--sections")
            .arg("--relocations")
            .run();
        let stdout = out.stdout_utf8();
        if stdout.contains("Name: .dlsdata.DLS_GLOBAL") && stdout.contains("SHF_DLS") {
            saw_dls_global = true;
        }
        if stdout.contains("DLS_DEP_PRIVATE") && stdout.contains("Name: .dlsdata") {
            saw_dls_dep_private = true;
        }
        if stdout.contains("Name: .data.NONDLS_GLOBAL") {
            saw_nondls_global = true;
        }
        assert!(
            !stdout.contains(".dlsdata.NONDLS_GLOBAL"),
            "non-DLS crate global must not move into .dlsdata under {lto_mode} LTO:\n{stdout}"
        );
        for line in stdout.lines() {
            if line.contains("DLS_DEP_PRIVATE") && line.contains("R_X86_64_") {
                assert!(
                    line.contains("GOTPCREL"),
                    "imported DLS static must use GOTPCREL in {lto_mode} LTO, got: {line}"
                );
            }
        }
    }
    assert!(saw_dls_global, "expected .dlsdata.DLS_GLOBAL with SHF_DLS under {lto_mode} LTO");
    assert!(saw_dls_dep_private, "expected DLS_DEP_PRIVATE in .dlsdata under {lto_mode} LTO");
    assert!(saw_nondls_global, "expected .data.NONDLS_GLOBAL under {lto_mode} LTO");
}

fn main() {
    for (declaration, _ll) in declarations("yes", "COUNTER") {
        assert!(!declaration.contains("hidden"), "{declaration}");
        assert!(!declaration.contains("dso_local"), "{declaration}");
    }
    for (declaration, _ll) in declarations("no", "COUNTER") {
        assert!(declaration.contains("hidden"), "{declaration}");
    }
    // Immutable statics cannot be in dynamically linked storage, so their declarations stay hidden
    // and carry `"no-dls"` under `-Zdls=yes`.
    for (declaration, ll) in declarations("yes", "FROZEN") {
        assert!(declaration.contains("hidden"), "{declaration}");
        assert!(declaration.contains('#'), "expected attribute group on {declaration}");
        assert!(ll.contains("\"no-dls\""), "expected \"no-dls\" attribute in IR:\n{ll}");
    }

    check_thin_local_cgu_objects();
    check_mixed_lto("fat");
    check_mixed_lto("thin");
}
