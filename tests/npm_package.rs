//! Repository checks for the complete npm archive and its publishing boundary.
use std::{fs, path::PathBuf};

fn repository_folder(folder: &str) -> Option<PathBuf> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(folder);
    if path.is_dir() {
        Some(path)
    } else {
        eprintln!("skipping repository check: {folder} is absent from this crate archive");
        None
    }
}

#[test]
fn manual_npm_workflow_cannot_publish() {
    // Given a manual run, when the workflow conditions are evaluated, then only a dry run is permitted.
    let Some(folder) = repository_folder(".github") else {
        return;
    };
    let text = fs::read_to_string(folder.join("workflows/npm.yml")).expect("npm workflow");
    assert!(text.contains("    tags: ['npm-v*']\n"));
    assert!(text.contains("  workflow_dispatch:"));
    let (build, publish) = text.split_once("\n  publish:\n").expect("publish job");
    assert!(!build.contains("id-token:"));
    assert!(build.contains("if: github.event_name == 'workflow_dispatch'"));
    assert!(build.contains("npm publish --dry-run --access public"));
    assert!(!build.contains("npm publish --provenance"));
    assert!(publish.contains("needs: build"));
    assert!(publish.contains("if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"));
    assert!(publish.contains("environment: npm"));
    assert_eq!(text.matches("id-token: write").count(), 1);
    assert!(publish.contains("npm publish --provenance --access public"));
    assert!(build.contains("npm-v${v}"));
    assert!(build.contains("exit 1"));
    assert!(!text.contains("secrets."));
}

#[test]
fn npm_archive_test_is_in_the_gate() {
    // Given the repository, when the package gate step is read, then it builds and tests the installed archive.
    let Some(folder) = repository_folder("tools") else {
        return;
    };
    let text = fs::read_to_string(folder.join("gate.d/80-npm-package.sh")).expect("npm gate step");
    assert!(text.contains("wasm/build-npm.sh"));
    assert!(text.contains("node --test wasm/tests/package.mjs"));
}
