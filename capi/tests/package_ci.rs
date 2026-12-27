//! Given the workflow files of the repository, when the jobs are read, then each of the three jobs
//! tests the unpacked package, native and Alpine check for exactly one .crate file, and the
//! Windows path goes through cygpath.
#![cfg(test)]

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text.find(&format!("\n  {name}:\n")).expect("job exists") + 1;
    let rest = &text[start..];
    let mut end = rest.len();
    let mut pos = 0;
    for (i, line) in rest.lines().enumerate() {
        if i > 0 && line.starts_with("  ") && !line.starts_with("   ") {
            end = pos;
            break;
        }
        pos += line.len() + 1;
    }
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("package-test"), "{name}");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
    assert!(read(".github/workflows/release-ci.yml").contains("platform-tests.yml"));
}

#[test]
fn native_and_alpine_need_exactly_one_crate_file() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn the_windows_path_goes_through_cygpath() {
    let text = read(".github/workflows/platform-tests.yml");
    assert!(job(&text, "native").contains("cygpath -u"));
}
