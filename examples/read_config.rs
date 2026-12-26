//! Reads the file `ricemath.yml` (if it is there) with the standard library and applies its
//! section `machdesign`.
//!
//! Run with `cargo run --example read_config`.

#![expect(clippy::print_stderr, reason = "the form of the formula is kept")]
#![expect(clippy::print_stdout, reason = "the form of the formula is kept")]

use ricemath_machdesign::Settings;

fn main() {
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string("ricemath.yml") {
        Ok(text) => match settings.apply_yaml(&text) {
            Ok(n) => println!("applied {n} lines from ricemath.yml"),
            Err(e) => {
                eprintln!("ricemath.yml: {e}");
                std::process::exit(1);
            }
        },
        Err(_) => println!("no ricemath.yml: the defaults are used"),
    }
    println!("fingerprint {:016x}", settings.fingerprint());
    print!("{}", settings.yaml());
}
