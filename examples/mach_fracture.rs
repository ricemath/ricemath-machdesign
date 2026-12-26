//! Crack growth life with a standard deviation: each input has 0.1 % standard deviation.

#![expect(clippy::print_stdout, reason = "the form of the formula is kept")]
#![expect(clippy::unwrap_used, reason = "the form of the formula is kept")]

use ricemath_machdesign::Measured;
use ricemath_machdesign::fracture::{critical_crack_length, paris_c_to_si, paris_cycles_u};

fn main() {
    // C = 1e-8 mm per cycle for dK in MPa sqrt(m), m = 3.
    let c = paris_c_to_si(1e-8, 3.0).unwrap();
    let m = |v: f64| Measured::new(v, 0.001 * v).unwrap();
    let n = paris_cycles_u(m(1e-3), m(1e-2), m(100e6), m(1.12), m(c), m(3.0)).unwrap();
    println!("cycles = {:.0} +- {:.0}", n.value, n.std_dev);
    let ac = critical_crack_length(50e6, 100e6, 1.12).unwrap();
    println!("critical crack length = {ac:.4} m");
}
