//! Given the workflow files of the repository, when each is read, then the files exist, every
//! action is pinned by a 40-digit commit id, no workflow calls another repository, no runner is
//! `macos-13` or `macos-14`, and the package names are those of the Cargo files.

use std::fs;

const FILES: [&str; 11] = [
    "nuget.yml",
    "ci.yml",
    "npm.yml",
    "cpan.yml",
    "release.yml",
    "platform-tests.yml",
    "platform-wheels.yml",
    "release-ci.yml",
    "wheels.yml",
    "c-release.yml",
    "maven.yml",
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

#[test]
fn wheels_publish_job_runs_only_for_a_py_v_tag() {
    // Given wheels.yml, when it is read, then only the publish job has id-token: write, starts
    // only for a py-v tag, needs the job wheels and uses the pypi environment.
    let wh = read(".github/workflows/wheels.yml");
    assert!(
        wh.contains("    tags: ['py-v*']\n"),
        "push tag must be py-v*"
    );
    assert!(!wh.contains("'v*'"), "old v* tag still present");
    let (head, publish) = wh
        .split_once("\n  publish:\n")
        .expect("publish job missing");
    assert!(publish.contains("    needs: wheels\n"));
    assert!(publish.contains("    if: startsWith(github.ref, 'refs/tags/py-v')\n"));
    assert!(publish.contains("    environment: pypi\n"));
    assert!(publish.contains("      id-token: write\n"));
    assert!(!head.contains("id-token"), "id-token outside publish");
    assert_eq!(wh.matches("id-token: write").count(), 1);
    assert!(head.contains("  wheels:\n"));
    // Given a manual run, then the condition of the job publish is false (it needs a py-v ref).
    assert!(!publish.contains("workflow_dispatch"));
    // Given a wheel in dist with another version than the tag, then the version step ends with an error.
    assert!(publish.contains("pyrmathmachdesign-\"${GITHUB_REF_NAME#py-v}\"-*"));
    assert!(publish.contains("exit 1"));
    // Every action of the publish job is pinned by a full commit id.
    for line in publish
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:") || l.trim_start().starts_with("uses:"))
    {
        let spec = line
            .split("uses:")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        let id = spec.split('@').nth(1).unwrap_or("");
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
    }
}

#[test]
fn pyproject_names_the_repository_and_keeps_the_version() {
    // Given python/pyproject.toml, then it names the repository address under github.com/ricemath
    // and the version is still 0.1.0.
    let py = read("python/pyproject.toml");
    assert!(py.contains("[project.urls]\n"));
    assert!(py.contains("Homepage = \"https://ricemath.com\"\n"));
    assert!(py.contains("Repository = \"https://github.com/ricemath/ricemath-machdesign\"\n"));
    assert!(py.contains("version = \"0.1.0\"\n"));
}
