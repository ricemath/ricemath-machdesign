//! Given the workflow files of the repository, when each is read, then the files exist, every
//! action is pinned by a 40-digit commit id, no workflow calls another repository, no runner is
//! `macos-13` or `macos-14`, and the package names are those of the Cargo files.

use std::fs;

const FILES: [&str; 7] = [
    "ci.yml",
    "release.yml",
    "platform-tests.yml",
    "platform-wheels.yml",
    "release-ci.yml",
    "wheels.yml",
    "c-release.yml",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path))
        .unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn workflows() -> Vec<(String, String)> {
    FILES
        .iter()
        .map(|f| (f.to_string(), read(&format!(".github/workflows/{f}"))))
        .collect()
}

fn package_name(manifest: &str) -> String {
    let line = manifest
        .lines()
        .find(|l| l.starts_with("name = "))
        .expect("name line");
    line.trim_start_matches("name = ")
        .trim_matches('"')
        .to_string()
}

#[test]
fn every_listed_workflow_file_exists() {
    for f in FILES {
        let p = format!("{}/.github/workflows/{f}", env!("CARGO_MANIFEST_DIR"));
        assert!(std::path::Path::new(&p).is_file(), "missing {f}");
    }
}

#[test]
fn every_action_has_a_full_commit_id() {
    for (name, text) in workflows() {
        for line in text.lines() {
            let t = line.trim_start().trim_start_matches("- ");
            if let Some(r) = t.strip_prefix("uses:") {
                let r = r.trim();
                if r.starts_with("./") {
                    continue;
                }
                let spec = r.split_whitespace().next().unwrap();
                let id = spec.split('@').nth(1).unwrap_or("");
                assert!(
                    id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{name}: action without a 40-digit id: {line}"
                );
            }
        }
    }
}

#[test]
fn no_workflow_calls_another_repository_or_old_macos() {
    for (name, text) in workflows() {
        for line in text.lines() {
            assert!(!line.contains("uses: ricemath/"), "{name}: {line}");
            assert!(
                !line.contains("macos-13") && !line.contains("macos-14"),
                "{name}: {line}"
            );
        }
    }
}

#[test]
fn package_names_match_the_cargo_files() {
    let root = package_name(&read("Cargo.toml"));
    let capi = package_name(&read("capi/Cargo.toml"));
    let wasm = package_name(&read("wasm/Cargo.toml"));
    assert_eq!(root, "ricemath-machdesign");
    let rel = read(".github/workflows/release-ci.yml");
    assert!(rel.contains(&format!("crate-name: {root}\n")));
    assert!(rel.contains(&format!("c-library-package: {capi}\n")));
    assert!(rel.contains(&format!("wasm-package: {wasm}\n")));
    let wh = read(".github/workflows/wheels.yml");
    assert!(wh.contains(&format!("c-library-package: {capi}\n")));
    assert!(wh.contains(&format!("library-stem: {}\n", capi.replace('-', "_"))));
    let cr = read(".github/workflows/c-release.yml");
    assert!(cr.contains(&format!("LIB_CAPI_PACKAGE: {capi}\n")));
    assert!(cr.contains(&format!("LIB_CAPI_FILE: {}\n", capi.replace('-', "_"))));
    assert!(cr.contains(&format!("LIB_PACKAGE: {root}\n")));
    assert!(cr.contains(&format!("LIB_HEADER: {}.h\n", root.replace('-', "_"))));
    assert!(read("python/pyproject.toml").contains("name = \"pyrmathmachdesign\""));
    assert!(wh.contains("python-package: pyrmathmachdesign\n"));
}

#[test]
fn copies_match_the_pinned_sources() {
    for f in ["platform-tests.yml", "platform-wheels.yml"] {
        assert_eq!(
            read(&format!(".github/workflows/{f}")),
            read(&format!("docs/sources/ci/{f}")),
            "{f} differs from its source"
        );
    }
}
