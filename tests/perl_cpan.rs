//! CPAN packaging checks run only when the Perl folder is present.
use std::{fs, path::Path};

#[test]
fn cpan_archive_has_metadata_licenses_and_external_replay() {
    // Given a checkout, when the archive inputs are read, then metadata and replay are complete.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("skip CPAN inputs: perl/ is absent from the crate archive");
        return;
    }
    for file in ["Changes", "LICENSE", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "MANIFEST"] {
        assert!(root.join("perl").join(file).is_file(), "missing perl/{file}");
    }
    for file in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert_eq!(fs::read(root.join(file)).unwrap(), fs::read(root.join("perl").join(file)).unwrap());
    }
    let makefile = fs::read_to_string(root.join("perl/Makefile.PL")).unwrap();
    assert!(makefile.contains("Kevin J. Rice <info@ricemath.com>"));
    assert!(makefile.contains("apache_2_0"));
    assert!(!makefile.contains("'Alien::RiceMath' =>"), "Alien must be optional");
    let step = fs::read_to_string(root.join("tools/gate.d/65-perl-cpan.sh")).unwrap();
    assert!(step.contains("tools/check_perl_archive.sh"));
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml")).unwrap();
    assert!(workflow.contains("environment: cpan"));
    assert!(workflow.contains("PLRMATHMACHDESIGN_LIB"));
    assert!(workflow.contains("refs/tags/perl-v"));
    assert!(!workflow.contains("Beams"));
}
