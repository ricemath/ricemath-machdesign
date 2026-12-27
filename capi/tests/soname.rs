//! Linux check of the SONAME of the C shared library (capi/build.rs).
//! Given a Linux build, the library has the SONAME lib<name>.so, and a program linked with the
//! full path of the file keeps only that short name in its NEEDED list.
#![cfg(target_os = "linux")]
#![expect(
    clippy::expect_used,
    reason = "a failed build or link is a test failure"
)]
#![expect(
    clippy::panic,
    reason = "a program that cannot start is a test failure"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_machdesign_capi.so";

fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("{program} could not start: {e}"));
    assert!(
        out.status.success(),
        "{program} {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Builds the C library into a folder of its own, so that no cargo lock is shared with this test run.
fn build_shared_library() -> PathBuf {
    let target = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-target");
    let status = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "-p",
            "ricemath-machdesign-capi",
        ])
        .env("CARGO_TARGET_DIR", &target)
        .status()
        .expect("cargo could not start");
    assert!(status.success(), "building the C library failed");
    let lib = target.join("debug").join(SHORT_NAME);
    assert!(lib.is_file(), "missing {}", lib.display());
    lib
}

/// The names in the lines `key: [name]` of readelf output (SONAME or NEEDED).
fn readelf_names(dynamic: &str, key: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains(key))
        .filter_map(|l| {
            let start = l.find('[')? + 1;
            let end = l.rfind(']')?;
            Some(l[start..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = build_shared_library();
    let dynamic = run("readelf", &["-d", lib.to_str().expect("utf-8 path")]);
    let soname = readelf_names(&dynamic, "Library soname");
    assert_eq!(
        soname,
        vec![SHORT_NAME.to_string()],
        "SONAME of {}",
        lib.display()
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = build_shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    fs::create_dir_all(&dir).expect("create link folder");
    let source = dir.join("main.c");
    fs::write(
        &source,
        "#include <stdint.h>\n\
         #include \"ricemath_machdesign.h\"\n\
         int main(void) { return rm_machdesign_settings_size() > 0 ? 0 : 1; }\n",
    )
    .expect("write C source");
    let program = dir.join("main");
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let lib_path = lib.to_str().expect("utf-8 path");
    run(
        "cc",
        &[
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
            include.to_str().expect("utf-8 path"),
            source.to_str().expect("utf-8 path"),
            lib_path,
            "-lm",
            "-o",
            program.to_str().expect("utf-8 path"),
        ],
    );
    let dynamic = run("readelf", &["-d", program.to_str().expect("utf-8 path")]);
    let needed = readelf_names(&dynamic, "Shared library");
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED {needed:?} lacks {SHORT_NAME}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED {needed:?} holds a path"
    );
}
