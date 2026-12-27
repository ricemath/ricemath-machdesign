//! Test of the repository script `tools/check_exact_numbers.py`. It starts `python3`, so it is not in the package.
#![cfg(test)]

use std::fs;
use std::process::Command;

#[test]
fn check_script_names_file_line_and_literal() {
    let root = std::env::temp_dir().join(format!("exact_check_{}", std::process::id()));
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/bad.rs"),
        "fn f() {\n    let a = 0.3333333333333333;\n}\n",
    )
    .unwrap();
    let run = |root: &std::path::Path| {
        Command::new("python3")
            .args([
                "-I",
                &format!(
                    "{}/tools/check_exact_numbers.py",
                    env!("CARGO_MANIFEST_DIR")
                ),
                "--root",
            ])
            .arg(root)
            .output()
            .unwrap()
    };
    let out = run(&root);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!out.status.success());
    assert!(
        text.contains("src/bad.rs:2:") && text.contains("0.3333333333333333"),
        "{text}"
    );
    fs::write(root.join("src/bad.rs"), "fn f() {\n    let a = 0.5;\n}\n").unwrap();
    assert!(run(&root).status.success());
    fs::remove_dir_all(&root).unwrap();
}
