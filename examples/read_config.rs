//! Reads the file `ricemath.yml` (if it is there) with the standard library and applies its
//! section `machdesign`.
//!
//! Run with `cargo run --example read_config`.

use ricemath_machdesign::Settings;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string("ricemath.yml") {
        Ok(text) => match settings.apply_yaml(&text) {
            Ok(n) => writeln!(out, "applied {n} lines from ricemath.yml")?,
            Err(e) => {
                writeln!(io::stderr().lock(), "ricemath.yml: {e}")?;
                std::process::exit(1);
            }
        },
        Err(_) => writeln!(out, "no ricemath.yml: the defaults are used")?,
    }
    writeln!(out, "fingerprint {:016x}", settings.fingerprint())?;
    write!(out, "{}", settings.yaml())?;
    Ok(())
}
