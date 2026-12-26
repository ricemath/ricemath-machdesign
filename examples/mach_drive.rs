//! Shaft diameter, gear contact stress and bearing life, each with a standard deviation of 1 % of each input.

#![expect(clippy::print_stdout, reason = "the form of the formula is kept")]
#![expect(clippy::unwrap_used, reason = "the form of the formula is kept")]

use ricemath_machdesign::Measured;
use ricemath_machdesign::drive::{
    bearing_l10_life_u, elastic_coefficient, gear_tooth_contact_stress_u,
    shaft_diameter_de_goodman_u,
};

fn main() {
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let d = shaft_diameter_de_goodman_u(
        m(100.0),
        Measured::exact(0.0),
        Measured::exact(0.0),
        m(150.0),
        m(200e6),
        m(600e6),
        m(1.8),
        m(1.4),
        Measured::exact(2.0),
    )
    .unwrap();
    println!("shaft diameter {d} m");
    let ze = elastic_coefficient(200e9, 0.3, 200e9, 0.3).unwrap();
    let s = gear_tooth_contact_stress_u(
        m(1000.0),
        m(0.02),
        m(0.05),
        m(0.1),
        Measured::exact(20f64.to_radians()),
        Measured::exact(ze),
        Measured::exact(1.0),
    )
    .unwrap();
    println!("contact stress {s} Pa");
    let l = bearing_l10_life_u(m(5000.0), m(1000.0), Measured::exact(3.0)).unwrap();
    println!("L10 {l} million revolutions");
}
