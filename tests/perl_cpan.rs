//! CPAN packaging checks run only when the Perl folder is present.
use std::{fs, path::Path};

#[test]
fn loading_without_a_library_names_packages_and_variable() {
    // Given an unavailable explicit library, when Perl loads the module, then one error explains installation.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("skip loader check: perl/ is absent from the crate archive");
        return;
    }
    let output = std::process::Command::new("perl")
        .current_dir(root)
        .args([
            "-Iperl/lib",
            "-MConfig",
            "-e",
            r#"if (defined $ENV{HOME}) {
                unshift @INC, "$ENV{HOME}/perl5/lib/perl5", "$ENV{HOME}/perl5/lib/perl5/$Config{archname}";
            }
            require Math::RiceMath::Machdesign;"#,
        ])
        .env("PLRMATHMACHDESIGN_LIB", root.join("perl/t/no-such-library"))
        .output()
        .expect("Perl runs");
    assert!(
        !output.status.success(),
        "loading must fail without the library"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    for name in [
        "PLRMATHMACHDESIGN_LIB",
        "ricemath-machdesign-capi",
        "Alien::RiceMath",
        "FFI::Platypus",
        "FFI::CheckLib",
    ] {
        assert!(error.contains(name), "missing {name}: {error}");
    }
    assert_eq!(error.matches("machdesign: install").count(), 1);
}

#[test]
fn cpan_archive_has_metadata_licenses_and_external_replay() {
    // Given a checkout, when the archive inputs are read, then metadata and replay are complete.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("skip CPAN inputs: perl/ is absent from the crate archive");
        return;
    }
    for file in [
        "Changes",
        "LICENSE",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "MANIFEST",
    ] {
        assert!(
            root.join("perl").join(file).is_file(),
            "missing perl/{file}"
        );
    }
    for file in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert_eq!(
            fs::read(root.join(file)).unwrap(),
            fs::read(root.join("perl").join(file)).unwrap()
        );
    }
    let makefile = fs::read_to_string(root.join("perl/Makefile.PL")).unwrap();
    assert!(makefile.contains("Kevin J. Rice <info@ricemath.com>"));
    assert!(makefile.contains("apache_2_0"));
    assert!(
        !makefile.contains("'Alien::RiceMath' =>"),
        "Alien must be optional"
    );
    let step = fs::read_to_string(root.join("tools/gate.d/65-perl-cpan.sh")).unwrap();
    assert!(step.contains("tools/check_perl_archive.sh"));
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml")).unwrap();
    assert!(workflow.contains("environment: cpan"));
    assert!(workflow.contains("PLRMATHMACHDESIGN_LIB"));
    assert!(workflow.contains("refs/tags/perl-v"));
    assert!(!workflow.contains("Beams"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let version = manifest
        .lines()
        .find(|line| line.starts_with("version = "))
        .unwrap()
        .trim_start_matches("version = ")
        .trim_matches('"');
    let module = fs::read_to_string(root.join("perl/lib/Math/RiceMath/Machdesign.pm")).unwrap();
    assert!(module.contains(&format!("our $VERSION     = '{version}';")));
}

#[test]
fn cpan_publish_requires_tested_matching_new_tag_release() {
    // Given the workflow, when publish prerequisites are checked, then uploads require a tested new tag release.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        eprintln!("skip CPAN workflow: .github/ is absent from the crate archive");
        return;
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml")).unwrap();
    let (test, publish) = workflow.split_once("\n  publish:\n").expect("publish job");
    assert!(test.contains("PLRMATHMACHDESIGN_LIB="));
    assert!(publish.contains("    needs: test\n"));
    assert!(publish.contains("    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/perl-v'))\n"));
    assert!(publish.contains("if [ \"$tag\" != \"$archive_version\" ]; then"));
    assert!(publish.contains("if: steps.metacpan.outputs.exists != 'true'"));
    assert!(publish.contains("elif [ \"$status\" = 404 ]; then"));
    assert_eq!(workflow.matches("cpan-upload -u").count(), 1);
}
