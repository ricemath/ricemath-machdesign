//! Task guides have complete examples whose displayed output is checked.

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

fn guides() -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    if !root.is_dir() {
        eprintln!("docs/guide absent; skipping repository guide checks");
        return Ok(Vec::new());
    }
    let index = std::fs::read_to_string(root.join("index.md"))?;
    let mut pages = Vec::new();
    for entry in std::fs::read_dir(&root)? {
        let path = entry?.path();
        if path.extension().is_some_and(|s| s == "md")
            && path.file_name().is_some_and(|s| s != "index.md")
        {
            let name = path
                .file_name()
                .ok_or("guide has no name")?
                .to_string_lossy();
            assert!(
                index.contains(&format!("]({name})")),
                "guide missing from index: {name}"
            );
            pages.push(path);
        }
    }
    assert!(pages.len() >= 4, "index needs at least four guides");
    for path in pages.iter().chain(core::iter::once(&root.join("index.md"))) {
        let text = std::fs::read_to_string(path)?;
        for rest in text.split("](").skip(1) {
            let target = rest.split(')').next().ok_or("unfinished link")?;
            let target = target.split('#').next().ok_or("missing link target")?;
            assert!(root.join(target).is_file(), "missing guide link: {target}");
        }
    }
    let readme = std::fs::read_to_string(root.join("../../README.md"))?;
    let (_, after_install) = readme
        .split_once("## Install")
        .ok_or("missing Install section")?;
    assert!(after_install.contains("](docs/guide/index.md)"));
    Ok(pages)
}

fn blocks(text: &str) -> Vec<(&str, &str)> {
    text.split("```")
        .skip(1)
        .step_by(2)
        .filter_map(|b| b.split_once('\n'))
        .collect()
}

fn find_library(start: &Path) -> Result<(Vec<PathBuf>, PathBuf), Box<dyn Error>> {
    // Cargo normally keeps dependencies beside the test. Some build wrappers use per-target folders.
    let profile = start
        .ancestors()
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n == "debug" || n == "release")
        })
        .ok_or("Cargo profile directory is missing")?;
    let mut pending = vec![profile.to_path_buf()];
    let mut libraries = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|s| s == "rlib") {
                libraries.push(path);
            }
        }
    }
    let library = libraries
        .iter()
        .find(|p| {
            p.file_name()
                .is_some_and(|s| s.to_string_lossy().starts_with("libricemath_machdesign-"))
        })
        .ok_or("compiled library is missing")?
        .clone();
    let folders = libraries
        .iter()
        .filter_map(|p| p.parent().map(Path::to_path_buf))
        .collect();
    Ok((folders, library))
}

#[test]
fn guide_index_and_rust_examples() -> TestResult {
    // Given the index, when each guide runs, then its Rust output equals the displayed result.
    let pages = guides()?;
    if pages.is_empty() {
        return Ok(());
    }
    let deps = std::env::current_exe()?
        .parent()
        .ok_or("test executable has no parent")?
        .to_path_buf();
    let (folders, library) = find_library(&deps)?;
    let work = std::env::temp_dir().join(format!("machdesign-guide-{}", std::process::id()));
    std::fs::create_dir_all(&work)?;
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let code = blocks(&text);
        assert_eq!(code.iter().filter(|(k, _)| *k == "rust").count(), 1);
        assert_eq!(code.iter().filter(|(k, _)| *k == "python").count(), 1);
        for (index, (kind, body)) in code.iter().enumerate() {
            if *kind != "rust" {
                continue;
            }
            let (next, want) = code.get(index + 1).ok_or("Rust example lacks output")?;
            assert_eq!(*next, "text", "Rust example needs displayed output");
            let source = work.join("example.rs");
            let binary = work.join("example");
            std::fs::write(&source, body)?;
            let mut command = Command::new("nice");
            command.arg("-n").arg("10").arg("rustc");
            command
                .arg("--edition=2024")
                .arg(&source)
                .arg("--extern")
                .arg(format!("ricemath_machdesign={}", library.display()));
            for folder in &folders {
                command
                    .arg("-L")
                    .arg(format!("dependency={}", folder.display()));
            }
            let out = command.arg("-o").arg(&binary).output()?;
            assert!(
                out.status.success(),
                "{}: {}",
                page.display(),
                String::from_utf8_lossy(&out.stderr)
            );
            let out = Command::new(&binary).output()?;
            assert!(out.status.success(), "{}: example failed", page.display());
            assert_eq!(String::from_utf8(out.stdout)?, *want, "{}", page.display());
        }
    }
    std::fs::remove_dir_all(work)?;
    Ok(())
}

#[test]
fn wrong_guide_result_is_rejected() -> TestResult {
    // Given a wrong displayed number, when the page checker runs, then it fails.
    if guides()?.is_empty() {
        return Ok(());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/document_examples.py"))
        .arg("--self-test")
        .current_dir(root)
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}
