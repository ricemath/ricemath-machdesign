//! Given the Maven files of the Java package, when they are read, then the pom version is equal to
//! Cargo.toml, the check script fails for another version, and the workflow keeps its publish rules.
//! A crate file has no java/, tools/ or .github/ folder: then each test prints a message and passes.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
}

fn folder(name: &str) -> Option<PathBuf> {
    let p = root().join(name);
    if p.is_dir() {
        Some(p)
    } else {
        println!("{name} is not in this tree: test skipped");
        None
    }
}

fn run_check(pom: &Path) -> bool {
    Command::new("python3")
        .args(["-I", "tools/check_pom_version.py"])
        .arg(pom)
        .arg("Cargo.toml")
        .current_dir(root())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[test]
fn pom_version_is_equal_to_cargo_version() {
    if folder("java").is_none() || folder("tools").is_none() {
        return;
    }
    assert!(run_check(&root().join("java/pom.xml")));
}

#[test]
fn pom_version_that_differs_fails_the_check() {
    if folder("java").is_none() || folder("tools").is_none() {
        return;
    }
    let pom = std::fs::read_to_string(root().join("java/pom.xml")).expect("pom");
    let wrong = pom.replacen("<version>0.1.0</version>", "<version>9.9.9</version>", 1);
    assert_ne!(pom, wrong, "the pom has the version 0.1.0");
    let dir = std::env::temp_dir().join(format!("java-jar-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let file = dir.join("pom.xml");
    std::fs::write(&file, wrong).expect("write pom");
    let ok = run_check(&file);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!ok, "the check must fail for a pom with another version");
}

#[test]
fn pom_has_the_coordinates_and_no_dependency() {
    let Some(java) = folder("java") else { return };
    let pom = std::fs::read_to_string(java.join("pom.xml")).expect("pom");
    assert!(pom.contains("<groupId>com.ricemath</groupId>"));
    assert!(pom.contains("<artifactId>ricemath-machdesign</artifactId>"));
    assert!(pom.contains("<url>https://ricemath.com</url>"));
    assert!(pom.contains("https://github.com/ricemath/ricemath-machdesign"));
    assert!(pom.contains("<name>MIT</name>") && pom.contains("<name>Apache-2.0</name>"));
    assert!(!pom.contains("<dependencies>"), "the jar has no dependency");
}

#[test]
fn workflow_builds_five_platforms_and_publishes_only_for_a_tag() {
    let Some(dir) = folder(".github") else { return };
    let text = std::fs::read_to_string(dir.join("workflows/maven.yml")).expect("maven.yml");
    for platform in [
        "linux-x86_64",
        "linux-aarch64",
        "macos-x86_64",
        "macos-aarch64",
        "windows-x86_64",
    ] {
        assert!(
            text.contains(&format!("platform: {platform}\n")),
            "{platform}"
        );
    }
    assert!(text.contains("-p ricemath-machdesign-capi"));
    assert!(
        text.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(text.contains("needs: [assemble, replay]"));
    assert!(text.contains("-u RICEMATH_MACHDESIGN_LIB"));
}
