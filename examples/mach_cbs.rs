//! Hertz contact, a bolted joint and a spring, each with the standard deviation of the result.

#![expect(clippy::print_stdout, reason = "the form of the formula is kept")]
#![expect(clippy::unwrap_used, reason = "the form of the formula is kept")]

use ricemath_machdesign::Measured;
use ricemath_machdesign::bolt::bolted_joint_u;
use ricemath_machdesign::contact::hertz_sphere_contact_u;
use ricemath_machdesign::spring::{EndHold, helical_spring_surge_frequency_u};

fn main() {
    let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
    let e = Measured::exact(200e9);
    let nu = Measured::exact(0.3);
    let h = hertz_sphere_contact_u(m(1000.0), e, nu, Some(m(0.02)), e, nu, Some(m(0.02))).unwrap();
    println!("p_max = {} Pa, a = {} m", h.p_max, h.a);
    let j = bolted_joint_u(
        m(1.2e9),
        m(3.5e9),
        m(20000.0),
        m(12000.0),
        m(0.8e-4),
        Measured::exact(600e6),
        2,
    )
    .unwrap();
    println!("C = {}, load factor = {}", j.c, j.load_factor);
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
