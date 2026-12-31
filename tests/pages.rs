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

#[test]
fn c_api_page_keeps_build_checks_in_technical_notes() {
    // Given the C page, when read by section, then build checks follow all user sections.
    let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/c-api.md"))
        .expect("the C API page is readable");
    let (user, notes) = page
        .split_once("\n## Technical notes\n")
        .expect("the C API page has technical notes");
    let (notes, footer) = notes
        .split_once("\n---\n")
        .expect("notes precede the footer");
    assert!(!notes.contains("\n## "));
    let mut code = false;
    for line in user.lines() {
        if line.starts_with("```") {
            code = !code;
            continue;
        }
        if code {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        for words in [
            "the gate",
            "gate.sh",
            "gate green",
            "owner step",
            "owner check",
            "the owner",
            "owner decision",
            "later task",
            "later row",
            "(d54)",
            "(d55)",
        ] {
            assert!(!lower.contains(words), "unexpected user text: {line}");
        }
    }
    for line in page.lines() {
        assert!(!line.starts_with('#') || !line.contains("(owner steps)"));
        assert!(
            ![
                "## Status",
                "## Lint and tests",
                "## Lint",
                "## Tests",
                "## Test"
            ]
            .contains(&line)
        );
    }
    let (_, after_copyright) = footer
        .split_once("at your option.")
        .expect("the licence footer is preserved");
    assert_eq!(after_copyright.trim(), "<!-- user-page -->");
}

fn function_page() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md"))
        .expect("the function page is readable")
}

#[test]
fn function_groups_explain_their_place_in_a_call_sequence() {
    // Given the function page, when read by group, then every group explains its links.
    let text = function_page();
    for heading in [
        "In plain words",
        "Words to know",
        "How the parts fit together",
    ] {
        assert!(text.contains(&format!("\n## {heading}\n")), "{heading}");
    }
    for label in ["What you can do with it", "Who uses it", "Main topics"] {
        assert!(text.contains(&format!("**{label}:**")), "{label}");
    }
    for heading in [
        "Types",
        "Module `exact`",
        "Module `stress`",
        "Module `fatigue`",
        "Contact, bolts and springs",
        "Shafts, gears and bearings",
        "Module `fracture`",
        "Module `joint`",
        "Module `batch`",
    ] {
        let marker = format!("\n## {heading}\n");
        let section = text.split_once(&marker).expect("the group exists").1;
        let section = section.split("\n## ").next().expect("the section exists");
        let fits = section.split_once("**How it fits:**").expect(heading).1;
        assert!(fits.contains("](#"), "{heading}: function links");
        assert!(
            fits.contains("https://en.wikipedia.org/wiki/"),
            "{heading}: reading aid"
        );
    }
}

#[test]
fn function_page_displays_accessible_local_drawings() {
    // Given a local drawing, when linked from the page, then it has alternative text and a description.
    let text = function_page();
    let mut count = 0;
    for part in text.split("![").skip(1) {
        let (alt, target) = part
            .split_once("](")
            .expect("an image has alternative text");
        assert_ne!(alt.trim(), "");
        let target = target.split(')').next().expect("an image has a target");
        assert!(target.starts_with("../images/"));
        assert!(
            Path::new(target)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
        );
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/pages")
            .join(target);
        let svg = std::fs::read_to_string(path).expect("the drawing is readable");
        assert!(svg.len() <= 40 * 1024);
        assert!(svg.contains("<title") && svg.contains("<desc"));
        for forbidden in ["<script", "href=", "url(", "@font-face", "<foreignObject"] {
            assert!(!svg.contains(forbidden), "{forbidden}");
        }
        count += 1;
    }
    assert!((1..=4).contains(&count), "one to four local drawings");
}

#[test]
fn function_navigation_targets_existing_sections() {
    // Given navigation links, when followed locally, then every target has one section.
    let text = function_page();
    let anchors: Vec<String> = text
        .lines()
        .filter(|line| line.starts_with('#'))
        .map(|line| {
            line.trim_start_matches('#')
                .trim()
                .to_ascii_lowercase()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == ' ')
                .map(|c| if c == ' ' { '-' } else { c })
                .collect()
        })
        .collect();
    for link in text.split("](#").skip(1) {
        let target = link.split(')').next().expect("a link has a target");
        assert_eq!(
            anchors.iter().filter(|anchor| *anchor == target).count(),
            1,
            "{target}"
        );
    }
    for section in text.split("\n### ").skip(1) {
        let body = section
            .split("\n## ")
            .next()
            .expect("a function has a section");
        let guidance = body
            .split_once("**How it fits:**")
            .expect("every function has guidance")
            .1;
        assert!(guidance.contains("](#"), "{body}");
        assert!(
            guidance.contains("https://en.wikipedia.org/wiki/"),
            "{body}"
        );
    }
}
