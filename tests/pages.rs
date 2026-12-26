//! The check of the user pages: it passes on the repository and fails for a page without the footer.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run_check(script: &Path) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .output()
        .expect("python3 runs")
}

fn repo_script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_pages.py")
}

#[test]
fn check_passes_on_the_repository() {
    let out = run_check(&repo_script());
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("user pages: ok"));
}

#[test]
fn check_fails_and_names_a_page_without_the_footer() {
    let dir = std::env::temp_dir().join(format!("rm_pages_{}", std::process::id()));
    let tools = dir.join("tools");
    std::fs::create_dir_all(&tools).unwrap();
    std::fs::create_dir_all(dir.join("docs/pages")).unwrap();
    std::fs::copy(repo_script(), tools.join("check_pages.py")).unwrap();
    for name in [
        "README.md",
        "docs/pages/functions.md",
        "docs/pages/under-construction.md",
    ] {
        let text =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap();
        // The page README.md loses its footer; the others stay as they are.
        let text = if name == "README.md" {
            text.split("\n---\n").next().unwrap().to_string()
        } else {
            text
        };
        std::fs::write(dir.join(name), text).unwrap();
    }
    let out = run_check(&tools.join("check_pages.py"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
}
