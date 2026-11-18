//! Check that `-Zdls`:
//! 1. Asks the linker to keep ELF dynamically linked storage in shared objects (`-z dls`) and in
//!    dynamic PIE executables when `-Zdls-pie` is also enabled, while omitting `-z dls` otherwise
//!    (leaving the linker at its `-z nodls` default).
//! 2. Produces linked ELF outputs where:
//!    - `cdylib` and `dylib` emit `PT_DLS`, `DT_DLS_RELR`, and `SHF_DLS` sections (`.dlsdata`,
//!      `.dlsbss`, and writable custom C-identifier sections), with `0 B` in `.data`/`.bss` when
//!      all linked crates and startup objects are compiled with DLS;
//!    - default `bin` and `+crt-static` PIE `bin` linked against `-Zdls` `rlib`s omit `-z dls` and
//!      therefore contain no `PT_DLS`, `DT_DLS_RELR`, or `SHF_DLS` sections (demoting the `rlib`'s
//!      `.dlsdata`/`.dlsbss` back into `.data`/`.bss`);
//!    - dynamic PIE `bin` with `-Zdls-pie=yes` emits `PT_DLS`, `DT_DLS_RELR`, and `SHF_DLS`
//!      sections.

//@ only-linux
//@ only-x86_64
//@ needs-target-std
//@ needs-dynamic-linking
//@ needs-crate-type: proc-macro
//@ needs-llvm-components: x86

use std::path::PathBuf;

use run_make_support::{env_var, llvm_readobj, rfs, rustc, rustc_minicore};

/// Returns the linker's `-z` options from each linker invocation line.
fn z_options_per_link(
    crate_types: &[&str],
    input: &str,
    dls: Option<&str>,
    dls_pie: Option<&str>,
    extra_args: &[&str],
) -> Vec<Vec<String>> {
    let mut cmd = rustc();
    cmd.input(input).print("link-args");
    for &crate_type in crate_types {
        cmd.crate_type(crate_type);
    }
    if let Some(value) = dls {
        cmd.arg(format!("-Zdls={value}"));
    }
    if let Some(value) = dls_pie {
        cmd.arg(format!("-Zdls-pie={value}"));
    }
    for &arg in extra_args {
        if let Some(target) = arg.strip_prefix("--target=") {
            cmd.target(target);
        } else {
            cmd.arg(arg);
        }
    }
    let stdout = cmd.run_unchecked().stdout_utf8();
    stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let args: Vec<&str> =
                line.split_whitespace().map(|arg| arg.trim_matches('"')).collect();
            let mut options = Vec::new();
            for (i, arg) in args.iter().enumerate() {
                if let Some(wl) = arg.strip_prefix("-Wl,") {
                    let mut parts = wl.split(',');
                    while let Some(part) = parts.next() {
                        if part == "-z" {
                            options.extend(parts.next().map(str::to_owned));
                        }
                    }
                } else if *arg == "-z" {
                    options.extend(args.get(i + 1).map(|&option| option.to_owned()));
                }
            }
            let mut dls_opts: Vec<String> =
                options.into_iter().filter(|option| option.ends_with("dls")).collect();
            dls_opts.sort();
            dls_opts
        })
        .collect()
}

fn assert_dls(
    crate_type: &str,
    input: &str,
    dls: Option<&str>,
    dls_pie: Option<&str>,
    extra_args: &[&str],
    want: &[&str],
) {
    let links = z_options_per_link(&[crate_type], input, dls, dls_pie, extra_args);
    assert_eq!(links.len(), 1, "expected 1 link line for {crate_type}, got {links:?}");
    assert_eq!(
        links[0], want,
        "crate type {crate_type}, -Zdls={dls:?}, -Zdls-pie={dls_pie:?}, extra={extra_args:?}"
    );
}

fn readobj_elf(path: &str) -> String {
    llvm_readobj()
        .input(path)
        .arg("--elf-output-style=LLVM")
        .arg("--program-headers")
        .arg("--sections")
        .arg("--dynamic-table")
        .run()
        .stdout_utf8()
}

fn check_linked_elf_outputs() {
    let dir = "out-elf";
    rfs::create_dir(dir);
    let llvm_bin = PathBuf::from(env_var("LLVM_BIN_DIR"));
    let b_arg = format!("-Clink-arg=-B{}", llvm_bin.display());
    let lld_args = [
        b_arg.as_str(),
        "-Clink-arg=-fuse-ld=lld",
        "-Clink-arg=-Wl,--pack-dyn-relocs=relr",
        "-Clink-arg=-nostartfiles",
        "-Clink-arg=-nostdlib",
    ];

    rustc_minicore()
        .arg("-Cpanic=abort")
        .arg("-Crelocation-model=pic")
        .arg("-Zdls=yes")
        .output(format!("{dir}/libminicore.rlib"))
        .run();
    rustc()
        .input("dls_rlib.rs")
        .crate_type("rlib")
        .opt_level("2")
        .codegen_units(16)
        .arg("-Cpanic=abort")
        .arg("-Crelocation-model=pic")
        .arg("-Zdls=yes")
        .arg(format!("-L{dir}"))
        .output(format!("{dir}/libdls_rlib.rlib"))
        .run();

    // 1. Link `dls_cdylib.rs` (against `libdls_rlib.rlib` compiled with `-Zdls=yes` and 16 CGUs
    //    + thin-local LTO) as `cdylib` and `dylib` under default `thin-local` LTO, `-Clto=thin`,
    //    and `-Clto=fat`.
    for (suffix, extra) in
        [("default", &[][..]), ("thin", &["-Clto=thin"][..]), ("fat", &["-Clto=fat"][..])]
    {
        let out_so = format!("{dir}/libdls_cdylib_{suffix}.so");
        rustc()
            .input("dls_cdylib.rs")
            .crate_type("cdylib")
            .opt_level("2")
            .codegen_units(16)
            .arg("-Cpanic=abort")
            .arg("-Crelocation-model=pic")
            .arg("-Zdls=yes")
            .arg(format!("-L{dir}"))
            .args(lld_args)
            .args(extra)
            .output(&out_so)
            .run();
        let elf = readobj_elf(&out_so);
        assert!(elf.contains("Type: PT_DLS"), "missing PT_DLS in {out_so}:\n{elf}");
        assert!(elf.contains("DLS_RELR"), "missing DT_DLS_RELR in {out_so}:\n{elf}");
        assert!(elf.contains("Name: .dlsdata "), "missing .dlsdata in {out_so}:\n{elf}");
        assert!(elf.contains("Name: .dlsbss "), "missing .dlsbss in {out_so}:\n{elf}");
        assert!(
            elf.contains("Name: custom_dls_sec "),
            "missing custom_dls_sec in {out_so}:\n{elf}"
        );
        assert!(elf.contains("SHF_DLS"), "missing SHF_DLS in {out_so}:\n{elf}");
        assert!(
            !elf.contains("Name: .data "),
            "unexpected residual .data section in {out_so}:\n{elf}"
        );
        assert!(
            !elf.contains("Name: .bss "),
            "unexpected residual .bss section in {out_so}:\n{elf}"
        );
    }

    let out_dylib = format!("{dir}/libdls_dylib.so");
    rustc()
        .input("dls_cdylib.rs")
        .crate_type("dylib")
        .opt_level("2")
        .arg("-Cpanic=abort")
        .arg("-Crelocation-model=pic")
        .arg("-Zdls=yes")
        .arg(format!("-L{dir}"))
        .args(lld_args)
        .output(&out_dylib)
        .run();
    let dylib_elf = readobj_elf(&out_dylib);
    assert!(dylib_elf.contains("Type: PT_DLS"), "missing PT_DLS in {out_dylib}:\n{dylib_elf}");
    assert!(dylib_elf.contains("DLS_RELR"), "missing DT_DLS_RELR in {out_dylib}:\n{dylib_elf}");
    assert!(
        !dylib_elf.contains("Name: .data ") && !dylib_elf.contains("Name: .bss "),
        "unexpected .data/.bss in {out_dylib}:\n{dylib_elf}"
    );

    // 2. Link default `bin` against `libdls_rlib.rlib` with `-Zdls=yes` (no `-Zdls-pie`):
    //    must omit `-z dls` and demote `SHF_DLS` sections into `.data`/`.bss` with no `PT_DLS`.
    let out_bin_default = format!("{dir}/bin_default");
    rustc()
        .input("dls_cdylib.rs")
        .crate_type("bin")
        .opt_level("2")
        .arg("-Cpanic=abort")
        .arg("-Zdls=yes")
        .arg(format!("-L{dir}"))
        .args(lld_args)
        .arg("-Clink-arg=-Wl,--entry=run_cdylib")
        .output(&out_bin_default)
        .run();
    let bin_default_elf = readobj_elf(&out_bin_default);
    assert!(
        !bin_default_elf.contains("Type: PT_DLS"),
        "default bin must not have PT_DLS:\n{bin_default_elf}"
    );
    assert!(
        !bin_default_elf.contains("DLS_RELR"),
        "default bin must not have DT_DLS_RELR:\n{bin_default_elf}"
    );
    assert!(
        !bin_default_elf.contains("SHF_DLS"),
        "default bin must not keep SHF_DLS sections:\n{bin_default_elf}"
    );
    assert!(
        bin_default_elf.contains("Name: .data ") && bin_default_elf.contains("Name: .bss "),
        "default bin must demote rlib DLS sections into .data/.bss:\n{bin_default_elf}"
    );

    // 3. Link `+crt-static` PIE `bin` against `libdls_rlib.rlib` with `-Zdls=yes -Zdls-pie=yes`:
    //    must also omit `-z dls` and have no `PT_DLS` or `DT_DLS_RELR`.
    let out_bin_static_pie = format!("{dir}/bin_static_pie");
    rustc()
        .input("dls_cdylib.rs")
        .crate_type("bin")
        .opt_level("2")
        .arg("-Cpanic=abort")
        .arg("-Ctarget-feature=+crt-static")
        .arg("-Zdls=yes")
        .arg("-Zdls-pie=yes")
        .arg(format!("-L{dir}"))
        .args(lld_args)
        .arg("-Clink-arg=-Wl,--entry=run_cdylib")
        .output(&out_bin_static_pie)
        .run();
    let bin_static_pie_elf = readobj_elf(&out_bin_static_pie);
    assert!(
        !bin_static_pie_elf.contains("Type: PT_DLS"),
        "+crt-static bin must not have PT_DLS:\n{bin_static_pie_elf}"
    );
    assert!(
        !bin_static_pie_elf.contains("DLS_RELR"),
        "+crt-static bin must not have DT_DLS_RELR:\n{bin_static_pie_elf}"
    );
    assert!(
        !bin_static_pie_elf.contains("SHF_DLS"),
        "+crt-static bin must not keep SHF_DLS:\n{bin_static_pie_elf}"
    );

    // 4. Link dynamic PIE `bin` with `-Zdls=yes -Zdls-pie=yes`: must emit `PT_DLS`,
    //    `DT_DLS_RELR`, and `.dlsdata`/`.dlsbss` with `SHF_DLS`.
    let out_bin_dls_pie = format!("{dir}/bin_dls_pie");
    rustc()
        .input("dls_cdylib.rs")
        .crate_type("bin")
        .opt_level("2")
        .arg("-Cpanic=abort")
        .arg("-Zdls=yes")
        .arg("-Zdls-pie=yes")
        .arg(format!("-L{dir}"))
        .args(lld_args)
        .arg("-Clink-arg=-Wl,--entry=run_cdylib")
        .output(&out_bin_dls_pie)
        .run();
    let bin_dls_pie_elf = readobj_elf(&out_bin_dls_pie);
    assert!(
        bin_dls_pie_elf.contains("Type: PT_DLS"),
        "dynamic PIE with -Zdls-pie=yes must have PT_DLS:\n{bin_dls_pie_elf}"
    );
    assert!(
        bin_dls_pie_elf.contains("DLS_RELR"),
        "dynamic PIE with -Zdls-pie=yes must have DT_DLS_RELR:\n{bin_dls_pie_elf}"
    );
    assert!(
        bin_dls_pie_elf.contains("Name: .dlsdata ")
            && bin_dls_pie_elf.contains("Name: .dlsbss ")
            && bin_dls_pie_elf.contains("SHF_DLS"),
        "dynamic PIE with -Zdls-pie=yes must have .dlsdata/.dlsbss with SHF_DLS:\n{bin_dls_pie_elf}"
    );
    assert!(
        !bin_dls_pie_elf.contains("Name: .data ") && !bin_dls_pie_elf.contains("Name: .bss "),
        "dynamic PIE with -Zdls-pie=yes must have 0 B in .data/.bss:\n{bin_dls_pie_elf}"
    );
}

fn main() {
    rustc_minicore()
        .target("x86_64-unknown-fuchsia")
        .arg("-Cpanic=abort")
        .output("libminicore.rlib")
        .run();

    for (crate_type, input, extra) in [
        ("cdylib", "lib.rs", &[][..]),
        ("dylib", "lib.rs", &[][..]),
        ("proc-macro", "proc_macro.rs", &[][..]),
        ("sdylib", "lib.rs", &[][..]),
    ] {
        assert_dls(crate_type, input, Some("yes"), None, extra, &["dls"]);
        assert_dls(crate_type, input, Some("no"), None, extra, &[]);
        assert_dls(crate_type, input, None, None, extra, &[]);
    }

    assert_dls("bin", "main.rs", Some("yes"), None, &[], &[]);
    assert_dls("bin", "main.rs", Some("no"), None, &[], &[]);
    assert_dls("bin", "main.rs", None, None, &[], &[]);

    assert_dls("bin", "main.rs", Some("yes"), Some("yes"), &[], &["dls"]);
    assert_dls("bin", "main.rs", None, Some("yes"), &[], &["dls"]);
    assert_dls("bin", "main.rs", Some("yes"), Some("no"), &[], &[]);
    assert_dls("bin", "main.rs", Some("no"), Some("yes"), &[], &[]);
    assert_dls("bin", "main.rs", Some("yes"), Some("yes"), &["-Ctarget-feature=+crt-static"], &[]);
    assert_dls("bin", "main.rs", Some("yes"), Some("yes"), &["-Crelocation-model=static"], &[]);

    // Fuchsia, like other targets, requires `-Zdls` to be enabled explicitly, and omits `-z dls`
    // on binaries.
    let fuchsia = &["--target=x86_64-unknown-fuchsia", "-Cpanic=abort"];
    assert_dls("cdylib", "lib.rs", None, None, fuchsia, &[]);
    assert_dls("cdylib", "lib.rs", Some("yes"), None, fuchsia, &["dls"]);
    assert_dls("cdylib", "lib.rs", Some("no"), None, fuchsia, &[]);
    assert_dls("bin", "main.rs", None, None, fuchsia, &[]);
    assert_dls("bin", "main.rs", Some("yes"), None, fuchsia, &[]);
    assert_dls("bin", "main.rs", None, Some("yes"), fuchsia, &["dls"]);

    // Mixed library crate types (`--crate-type=rlib --crate-type=cdylib` and
    // `--crate-type=cdylib --crate-type=dylib`) in a single invocation (`rustc` forbids mixing
    // `bin` with other crate types via `MixedBinCrate`).
    let mixed_rlib_cdylib =
        z_options_per_link(&["rlib", "cdylib"], "lib.rs", Some("yes"), None, &[]);
    assert_eq!(mixed_rlib_cdylib, vec![vec!["dls".to_owned()]]);

    let mixed_cdylib_dylib =
        z_options_per_link(&["cdylib", "dylib"], "lib.rs", Some("yes"), None, &[]);
    assert_eq!(mixed_cdylib_dylib, vec![vec!["dls".to_owned()], vec!["dls".to_owned()]]);

    let mixed_rel_pie = z_options_per_link(
        &["rlib", "cdylib"],
        "lib.rs",
        Some("yes"),
        Some("yes"),
        &["-Crelocation-model=pie"],
    );
    assert_eq!(mixed_rel_pie, vec![Vec::<String>::new()]);

    check_linked_elf_outputs();
}
