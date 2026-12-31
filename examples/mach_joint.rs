//! Press fit, power screw and clutch with a standard deviation (module `joint`).

use ricemath_machdesign::Measured;
use ricemath_machdesign::joint::{
    clutch_torque_uniform_pressure_u, interference_fit_pressure_u, power_screw_raise_torque_u,
};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = io::stdout().lock();
    let m = |v: f64| Measured::new(v, 0.01 * v).map_err(|e| format!("{e:?}"));
    let x = Measured::exact;
    // Solid steel shaft, radius 25 mm, in a steel hub of outer radius 50 mm; radial interference 20 micrometre.
    let p = interference_fit_pressure_u(
        m(20e-6)?,
        m(0.025)?,
        x(0.0),
        m(0.05)?,
        m(200e9)?,
        x(0.3),
        m(200e9)?,
        x(0.3),
    )
    .map_err(|e| format!("{e:?}"))?;
    writeln!(out, "fit pressure: {p} Pa")?;
    let al = 14.5_f64.to_radians();
    let t = power_screw_raise_torque_u(
        m(5000.0)?,
        m(0.023)?,
        m(0.004)?,
        m(0.12)?,
        x(al),
        x(0.0),
        x(0.0),
    )
    .map_err(|e| format!("{e:?}"))?;
    writeln!(out, "screw raise torque: {t} N m")?;
    let c = clutch_torque_uniform_pressure_u(x(2.0), m(0.3)?, m(1000.0)?, m(0.05)?, m(0.1)?)
        .map_err(|e| format!("{e:?}"))?;
    writeln!(out, "clutch torque: {c} N m")?;
    Ok(())
}
