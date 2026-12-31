//! The gap files of the languages: one file for each language, in a temporary tree.
//! The packaged crate omits tools/: skip these repository tests when the checker is absent.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn tree(tag: &str) -> Option<PathBuf> {
    let me = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    if !me.is_file() {
        eprintln!("skipped: tools/check_language_functions.py is not in this package");
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_gaps_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::create_dir_all(root.join("capi/include")).unwrap();
    for l in ["go", "java"] {
        fs::create_dir_all(root.join(l)).unwrap();
        fs::write(root.join(l).join("keep.txt"), "").unwrap(); // git keeps the folder
    }
    fs::copy(me, root.join("tools/check_language_functions.py")).unwrap();
    let h = "int rm_t_alpha(void);\nint rm_t_beta(void);\nint rm_t_gamma(void);\n";
    fs::write(root.join("capi/include/t.h"), h).unwrap();
    Some(root)
}

fn run(root: &Path, arg: &str) -> Output {
    let mut c = Command::new("python3");
    c.args(["-I", "tools/check_language_functions.py"])
        .current_dir(root);
    if !arg.is_empty() {
        c.arg(arg);
    }
    c.output().unwrap()
}

fn read(root: &Path, l: &str) -> String {
    fs::read_to_string(root.join(format!("tools/language_gaps/{l}.txt"))).unwrap()
}

#[test]
fn one_file_for_each_language_and_write_only_takes_lines_away() {
    let Some(root) = tree("a") else { return };
    assert!(run(&root, "--write").status.success());
    let (go, java) = (read(&root, "go"), read(&root, "java"));
    assert_eq!(go, java);
    assert!(go.starts_with("# Functions of the C header that this language does not have yet."));
    assert!(run(&root, "").status.success());
    fs::write(root.join("go/a.go"), "alpha\n").unwrap();
    let out = run(&root, "");
    assert!(String::from_utf8_lossy(&out.stderr).contains("go: alpha is there: run --write"));
    assert!(run(&root, "--write").status.success());
    assert!(!read(&root, "go").contains("alpha"));
    assert_eq!(read(&root, "java"), java);
    fs::remove_file(root.join("go/a.go")).unwrap(); // alpha is absent again: no line comes back
    let out = run(&root, "--write");
    assert!(!out.status.success());
    assert!(!read(&root, "go").contains("alpha"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn empty_list_removes_the_file() {
    let Some(root) = tree("e") else { return };
    run(&root, "--write");
    fs::write(root.join("go/a.go"), "alpha beta gamma\n").unwrap();
    assert!(run(&root, "--write").status.success());
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    assert!(root.join("tools/language_gaps/java.txt").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn wrong_name_and_old_list_are_errors() {
    let Some(root) = tree("w") else { return };
    run(&root, "--write");
    fs::write(root.join("tools/language_gaps/klingon.txt"), "# x\nalpha\n").unwrap();
    let out = run(&root, "");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("klingon.txt"));
    fs::remove_file(root.join("tools/language_gaps/klingon.txt")).unwrap();
    fs::write(root.join("tools/language_gaps.txt"), "alpha: go\n").unwrap();
    let out = run(&root, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && err.contains("--write") && err.contains("git rm"));
    let _ = fs::remove_dir_all(&root);
}

fn git(root: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn two_branches_taking_the_same_function_from_two_languages_merge() {
    let Some(root) = tree("g") else { return };
    if Command::new("git").arg("--version").output().is_err() {
        let _ = fs::remove_dir_all(&root);
        return;
    }
    run(&root, "--write");
    assert!(git(&root, &["init", "-q", "-b", "base"]).status.success());
    git(&root, &["add", "-A"]);
    assert!(git(&root, &["commit", "-q", "-m", "base"]).status.success());
    for (branch, lang) in [("one", "go"), ("two", "java")] {
        git(&root, &["checkout", "-q", "-b", branch, "base"]);
        let ext = if lang == "go" { "a.go" } else { "A.java" };
        fs::write(root.join(lang).join(ext), "alpha\n").unwrap();
        assert!(run(&root, "--write").status.success());
        git(&root, &["add", "-A"]);
        assert!(git(&root, &["commit", "-q", "-m", branch]).status.success());
    }
    let merged = git(&root, &["merge", "-q", "--no-edit", "one"]);
    assert!(
        merged.status.success(),
        "{}",
        String::from_utf8_lossy(&merged.stdout)
    );
    assert!(run(&root, "").status.success());
    let _ = fs::remove_dir_all(&root);
}
