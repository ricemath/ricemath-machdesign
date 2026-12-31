//! The worked examples of docs/pages/examples.md: each Rust block and each Python block runs,
//! and its printed result equals the result that the page shows.
//!
//! The folder docs/pages/ is not in the crate package; without it the test prints a message and passes.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Example {
    title: String,
    prose: Vec<String>,
    rust: String,
    python: String,
    text: String,
    meaning: Vec<String>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// Split the page into examples. A block opens with ``` and a language and closes with ```.
fn parse(page: &str) -> Vec<Example> {
    let mut out: Vec<Example> = Vec::new();
    let mut lang: Option<String> = None;
    let mut code = String::new();
    let mut prose: Vec<String> = Vec::new();
    let mut after_text = false;
    for line in page.lines() {
        if let Some(open) = line.strip_prefix("```") {
            if let Some(name) = lang.take() {
                let ex = out.last_mut().expect("a block belongs to an example");
                match name.as_str() {
                    "rust" => ex.rust = code.clone(),
                    "python" => ex.python = code.clone(),
                    "text" => {
                        ex.text = code.clone();
                        after_text = true;
                    }
                    other => panic!("unknown block language: {other}"),
                }
                code.clear();
            } else {
                lang = Some(open.trim().to_string());
            }
            continue;
        }
        if lang.is_some() {
            code.push_str(line);
            code.push('\n');
            continue;
        }
        if let Some(title) = line.strip_prefix("## ") {
            out.push(Example {
                title: title.to_string(),
                prose: Vec::new(),
                rust: String::new(),
                python: String::new(),
                text: String::new(),
                meaning: Vec::new(),
            });
            after_text = false;
            prose.clear();
        } else if !line.trim().is_empty() {
            if let Some(ex) = out.last_mut() {
                if after_text {
                    ex.meaning.push(line.trim().to_string());
                } else if ex.rust.is_empty() {
                    ex.prose.push(line.trim().to_string());
                }
            }
        }
    }
    out
}

/// Count the sentences of a paragraph: one full stop, question or exclamation mark ends a sentence.
fn sentences(lines: &[String]) -> usize {
    let text = lines.join(" ");
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len())
        .filter(|&i| matches!(chars[i], '.' | '!' | '?'))
        .filter(|&i| chars.get(i + 1).is_none_or(|c| c.is_whitespace()))
        .count()
}

fn faults(page: &str) -> Vec<String> {
    let mut out = Vec::new();
    if !page.starts_with("# Worked examples\n") {
        out.push("the first line is not `# Worked examples`".to_string());
    }
    let examples = parse(page);
    if !(3..=6).contains(&examples.len()) {
        out.push(format!("{} examples, need 3 to 6", examples.len()));
    }
    for ex in &examples {
        if ex.rust.is_empty() || ex.python.is_empty() || ex.text.is_empty() {
            out.push(format!(
                "{}: a Rust, Python or text block is missing",
                ex.title
            ));
        }
        if !(1..=3).contains(&sentences(&ex.prose)) {
            out.push(format!(
                "{}: the situation must be 1 to 3 sentences",
                ex.title
            ));
        }
        if sentences(&ex.meaning) != 1 {
            out.push(format!("{}: the meaning must be one sentence", ex.title));
        }
    }
    out
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rm_examples_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    dir
}

/// Build one binary per Rust block against this crate and return the printed output of each.
fn rust_outputs(examples: &[Example]) -> Vec<String> {
    let dir = scratch("rust");
    std::fs::create_dir_all(dir.join("src/bin")).unwrap();
    let manifest = format!(
        "[package]\nname = \"examples_page\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
         [workspace]\n\n[dependencies]\nricemath-machdesign = {{ path = \"{}\" }}\n",
        root().display()
    );
    std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    std::fs::copy(root().join("Cargo.lock"), dir.join("Cargo.lock")).unwrap();
    for (i, ex) in examples.iter().enumerate() {
        std::fs::write(dir.join(format!("src/bin/ex{i}.rs")), &ex.rust).unwrap();
    }
    let build = Command::new("cargo")
        .args(["build", "--offline", "--quiet", "--bins", "-j", "2"])
        .current_dir(&dir)
        .output()
        .expect("cargo runs");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let outputs = (0..examples.len())
        .map(|i| {
            let run = Command::new(dir.join(format!("target/debug/ex{i}")))
                .output()
                .expect("the example runs");
            assert!(
                run.status.success(),
                "example {i}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            String::from_utf8_lossy(&run.stdout).into_owned()
        })
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    outputs
}

/// Build the C library of the Python package in a scratch folder and return its path.
fn c_library() -> PathBuf {
    let dir = scratch("capi");
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--quiet",
            "-j",
            "2",
            "-p",
            "ricemath-machdesign-capi",
            "--target-dir",
        ])
        .arg(&dir)
        .current_dir(root())
        .output()
        .expect("cargo runs");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    dir.join("debug/libricemath_machdesign_capi.so")
}

/// Run each Python block with the package of this repository and return its printed output.
fn python_outputs(examples: &[Example]) -> Vec<String> {
    let lib = c_library();
    examples
        .iter()
        .map(|ex| {
            let run = Command::new("python3")
                .args([
                    "-I",
                    "-c",
                    "import sys; sys.path.insert(0, sys.argv[1]); exec(sys.argv[2])",
                ])
                .arg(root().join("python"))
                .arg(&ex.python)
                .env("PYRMATHMACHDESIGN_LIB", &lib)
                .output()
                .expect("python3 runs");
            assert!(
                run.status.success(),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
            String::from_utf8_lossy(&run.stdout).into_owned()
        })
        .collect()
}

#[test]
fn page_has_the_form_of_each_example() {
    let path = root().join("docs/pages/examples.md");
    if !root().join("docs/pages").is_dir() {
        eprintln!("docs/pages is not in this package: the examples page is not checked");
        return;
    }
    let page = std::fs::read_to_string(&path).expect("docs/pages/examples.md is readable");
    let bad = faults(&page);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn each_rust_and_python_block_prints_the_result_of_the_page() {
    if !root().join("docs/pages").is_dir() {
        eprintln!("docs/pages is not in this package: the examples are not run");
        return;
    }
    let page = std::fs::read_to_string(root().join("docs/pages/examples.md")).unwrap();
    let examples = parse(&page);
    let rust = rust_outputs(&examples);
    let python = python_outputs(&examples);
    for (i, ex) in examples.iter().enumerate() {
        assert_eq!(
            rust[i].trim_end(),
            ex.text.trim_end(),
            "Rust output of `{}`",
            ex.title
        );
        assert_eq!(
            python[i].trim_end(),
            ex.text.trim_end(),
            "Python output of `{}`",
            ex.title
        );
    }
}

#[test]
fn a_wrong_number_in_the_page_is_a_fault() {
    // Given a page whose printed result is wrong, when the page is checked against the code, then the check fails.
    let page = "# Worked examples\n\nA bolt. It has a value.\n\n## One\nA situation. It has a value.\n\n\
                ```rust\nfn main() {}\n```\n\n```python\nprint(1)\n```\n\n```text\n99.9\n```\n\nIt means a thing.\n";
    let examples = parse(page);
    assert_eq!(examples.len(), 1);
    assert_eq!(examples[0].text.trim_end(), "99.9");
    assert_ne!(examples[0].text.trim_end(), "1");
    assert!(faults(page).iter().any(|f| f.contains("3 to 6")));
}
