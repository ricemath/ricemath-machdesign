//! The program of the Quick start in README.md.

use ricemath_machdesign::Measured;
use ricemath_machdesign::spring::{EndHold, helical_spring_surge_frequency_u};

fn main() {
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let f = helical_spring_surge_frequency_u(
        EndHold::BothHeld,
        Measured::exact(80e9),
        m(0.002),
        m(0.016),
        Measured::exact(10.0),
        Measured::exact(7850.0),
    )
    .unwrap();
    println!("surge = {f} Hz");
}
