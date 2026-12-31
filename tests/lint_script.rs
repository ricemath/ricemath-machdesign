//! tools/lint.sh in a temporary git repository with two language folders and a false linter.
//! Skipped when tools/ or git is not here (the unpacked crate file has neither).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn sh(dir: &Path, path: &str, args: &[&str]) -> Option<Output> {
    Command::new(args[0])
        .args(&args[1..])
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .ok()
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A repository with tools/lint.sh, go/ and fortran/, and a PATH whose linters are scripts.
fn setup(tag: &str) -> Option<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    if !root.join("tools").is_dir() {
        eprintln!("skipped: tools/ is not here");
        return None;
    }
    let text = fs::read_to_string(&script).expect("tools/lint.sh is missing");
    let dir = std::env::temp_dir().join(format!("lint_script_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let bin = dir.join("fakebin");
    write(&dir.join("tools/lint.sh"), &text);
    write(&dir.join("go/go.mod"), "module x\n");
    write(&dir.join("go/.golangci.yml"), "");
    write(&dir.join("fortran/src/a.f90"), "end\n");
    // gofmt lists nothing; go and gfortran fail when the file FAIL is in the folder of the call.
    write(&bin.join("gofmt"), "#!/bin/sh\nexit 0\n");
    write(&bin.join("go"), "#!/bin/sh\n[ ! -e FAIL ]\n");
    write(&bin.join("golangci-lint"), "#!/bin/sh\nexit 0\n");
    write(&bin.join("gfortran"), "#!/bin/sh\n[ ! -e fortran/FAIL ]\n");
    for name in ["gofmt", "go", "golangci-lint", "gfortran"] {
        let made = Command::new("chmod").arg("+x").arg(bin.join(name)).status();
        if !made.map(|s| s.success()).unwrap_or(false) {
            eprintln!("skipped: chmod is not here");
            return None;
        }
    }
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let init = sh(&dir, &path, &["git", "init", "-q"])?;
    if !init.status.success() {
        eprintln!("skipped: git is not here");
        return None;
    }
    for args in [
        vec!["git", "add", "-A"],
        vec![
            "git",
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "x",
        ],
        vec!["git", "update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        assert!(sh(&dir, &path, &args)?.status.success(), "{args:?}");
    }
    Some((dir, path))
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    let Some((dir, path)) = setup("clean") else {
        return;
    };
    let out = sh(&dir, &path, &["sh", "tools/lint.sh"]).unwrap();
    let said = text(&out);
    let _ = fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{said}");
    assert!(!said.contains("lint:"), "{said}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some((dir, path)) = setup("new") else {
        return;
    };
    write(&dir.join("go/new.go"), "package x\n");
    let out = sh(&dir, &path, &["sh", "tools/lint.sh"]).unwrap();
    let said = text(&out);
    let _ = fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{said}");
    assert!(said.contains("lint: go is done"), "{said}");
    assert!(!said.contains("fortran"), "{said}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    let Some((dir, path)) = setup("red") else {
        return;
    };
    write(&dir.join("fortran/src/b.f90"), "end\n");
    write(&dir.join("fortran/FAIL"), "");
    let out = sh(&dir, &path, &["sh", "tools/lint.sh"]).unwrap();
    let said = text(&out);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("lint: fortran has findings"), "{said}");
    assert!(!said.contains("go has findings"), "{said}");
}

#[test]
fn missing_tool_is_an_error() {
    let Some((dir, path)) = setup("missing") else {
        return;
    };
    let bin = format!("{}/fakebin/golangci-lint", dir.display());
    let _ = fs::remove_file(&bin);
    let out = sh(&dir, &path, &["sh", "tools/lint.sh", "go"]).unwrap();
    let said = text(&out);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("lint: go has findings"), "{said}");
}
