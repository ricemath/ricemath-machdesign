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

use std::env;
use std::fs;
use std::io::{self, Write};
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

/// The folder of the workspace target: `CARGO_TARGET_DIR`, or target/ next to the workspace.
fn target_dir() -> PathBuf {
    match env::var("CARGO_TARGET_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

/// The target triple when the build is for a system other than the default one (`CARGO_BUILD_TARGET`).
fn build_triple() -> Option<String> {
    env::var("CARGO_BUILD_TARGET")
        .ok()
        .filter(|t| !t.is_empty())
}

/// Finds the shared library in the target folder, with and without the folder of the target
/// triple, in debug/ and then release/.
fn find_shared_library() -> Option<PathBuf> {
    let base = target_dir();
    let mut folders = Vec::new();
    if let Some(triple) = build_triple() {
        folders.push(base.join(&triple).join("debug"));
    }
    folders.push(base.join("debug"));
    if let Some(triple) = build_triple() {
        folders.push(base.join(&triple).join("release"));
    }
    folders.push(base.join("release"));
    folders
        .into_iter()
        .map(|f| f.join(SHORT_NAME))
        .find(|p| p.is_file())
}

/// True on musl, and on a build for a system other than the one of the build machine,
/// where Rust may make no shared library with its usual settings.
fn no_shared_library_expected() -> bool {
    cfg!(target_env = "musl") || build_triple().is_some()
}

/// The library to link, or None when this system makes no shared library (musl or a cross build)
/// and none is in the target folder. A normal Linux build builds it, and a failure stays an error.
fn library_or_skip() -> Option<PathBuf> {
    if let Some(lib) = find_shared_library() {
        return Some(lib);
    }
    if no_shared_library_expected() {
        writeln!(
            io::stdout(),
            "no shared C library on this system: soname test skipped"
        )
        .expect("stdout");
        return None;
    }
    Some(build_shared_library())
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
    let Some(lib) = library_or_skip() else {
        return;
    };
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
    let Some(lib) = library_or_skip() else {
        return;
    };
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
