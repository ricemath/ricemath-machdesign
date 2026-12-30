//! The gate scope program passes its own self-test (skipped when python3 or the file is missing).
use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").exists() {
        eprintln!("skipped: tools/gate_scope.py is not here");
        return;
    }
    let Ok(run) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    else {
        eprintln!("skipped: python3 is not here");
        return;
    };
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}
