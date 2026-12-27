//! Given the NOTICE file, the npm package file list and the wheel metadata of the repository,
//! when each is read, then NOTICE has the licence section of libm, the npm package lists NOTICE,
//! and the Python project names NOTICE with the licence files.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path))
        .unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

#[test]
fn notice_has_the_licence_section_of_libm() {
    let notice = read("NOTICE");
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(
        notice.contains("---- libm "),
        "NOTICE lacks the libm section"
    );
}

#[test]
fn npm_package_lists_notice() {
    let package = read("wasm/js/package.json");
    assert!(
        package.contains("\"NOTICE\""),
        "wasm/js/package.json does not list NOTICE"
    );
}

#[test]
fn python_project_names_the_licence_files() {
    let pyproject = read("python/pyproject.toml");
    assert!(
        pyproject.contains("license-files = [\"LICENSE-MIT\", \"LICENSE-APACHE\", \"NOTICE\"]"),
        "python/pyproject.toml lacks license-files"
    );
}
