//! Coverage of the Excel XLL add-in: each call of the C header is in the add-in or named as open with a reason,
//! and each `_u` / `_propagate` form of the header has its uncertain form. The header is read in place.

use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn header_names() -> BTreeSet<String> {
    read("capi/include/ricemath_machdesign.h")
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_machdesign_"))
        .filter_map(|l| l.split('(').next())
        .map(str::to_string)
        .collect()
}

/// The first word of each `RM_*(name, ...)` line of a list.
fn listed(path: &str, macro_name: &str) -> BTreeSet<String> {
    let prefix = format!("{macro_name}(");
    read(path)
        .lines()
        .filter_map(|l| l.strip_prefix(&prefix))
        .filter_map(|l| l.split(',').next())
        .map(str::to_string)
        .collect()
}

fn open_names() -> BTreeSet<String> {
    read("excel-xll/generated/open.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let mut c = l.split('\t');
            let name = c.next().unwrap().to_string();
            assert!(
                c.next().is_some_and(|r| !r.is_empty()),
                "{name}: open without a reason"
            );
            name
        })
        .collect()
}

#[test]
fn the_header_has_functions() {
    let names = header_names();
    assert!(!names.is_empty(), "no function found in the C header");
    assert!(names.contains("von_mises_stress"));
}

#[test]
fn each_plain_call_is_in_the_add_in_or_open() {
    let header = header_names();
    let list = listed("excel-xll/src/udf_list.h", "RM_UDF");
    let open = open_names();
    assert!(!list.is_empty(), "the function list is empty");
    for name in &header {
        if name.starts_with("settings_") || name.ends_with("_u") || name.ends_with("_propagate") {
            continue;
        }
        let merged = name.strip_suffix("_with").is_some_and(|b| list.contains(b));
        assert!(
            list.contains(name) || open.contains(name) || merged,
            "{name} is neither in the add-in nor open"
        );
    }
    for name in list.iter().chain(open.iter()) {
        assert!(header.contains(name), "{name} is not in the header");
    }
    assert!(list.is_disjoint(&open), "a call is in the add-in and open");
}

#[test]
fn each_uncertain_form_of_the_header_is_in_the_add_in() {
    let header = header_names();
    let list = listed("excel-xll/src/udf_u_list.h", "RM_UDF_U");
    let with_form: BTreeSet<String> = header
        .iter()
        .filter_map(|n| n.strip_suffix("_propagate"))
        .map(str::to_string)
        .collect();
    assert!(
        !with_form.is_empty(),
        "no _propagate form found in the C header"
    );
    assert_eq!(list, with_form);
    for name in &with_form {
        assert!(
            header.contains(&format!("{name}_u")),
            "{name} has _propagate but no _u"
        );
    }
}

#[test]
fn the_user_page_names_each_function() {
    let page = read("excel-xll/README.md");
    assert!(page.starts_with("<!-- user-page -->"));
    for l in read("excel-xll/src/udf_list.h")
        .lines()
        .chain(read("excel-xll/src/udf_u_list.h").lines())
    {
        if let Some(x) = l.split('"').nth(1).filter(|_| l.starts_with("RM_")) {
            assert!(page.contains(x), "the page does not name {x}");
        }
    }
}
