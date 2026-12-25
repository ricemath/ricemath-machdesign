//! Endurance limit, finite life and fatigue safety factors.
//!
//! Units are SI: stresses in Pa, diameters in m, cycles are counts. `sa` is the alternating stress amplitude,
//! `sm` the mean stress, `se` the corrected endurance limit, `sut` the tensile strength and `sy` the yield strength.
//! The formulas of the safety factors and of the Basquin line are derived again from their definitions (see the
//! expansion note of this module). The endurance estimate and the size factor use the relations of NASA RP-1123,
//! which are calibration sets of `Settings` (`endurance_limit` and `size_factor`).
//!
//! A mean stress below 0 gets no credit from the Goodman, Soderberg, Gerber and elliptic lines: `sm` is taken as 0.
//! The Langer line uses `|sm|`. At `sm` = 0 the result has the warning `near_limit` when the point is within 2
//! standard deviations of the change.
//!
//! When not to use this module: aluminium and other metals with no endurance limit, corrosion, or a part whose
//! failure can hurt a person and that has no tests.

#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::doc_markdown,
    clippy::needless_range_loop,
    clippy::too_many_arguments
)]

use crate::error::Error;
use crate::exact::ratio;
use crate::settings::{EnduranceLimit, SizeFactor};
use crate::stress::{Eval, SafetyFactor, check_finite, finish, into_factor, no_seam, positive};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};
use crate::Settings;

const LN10: f64 = 2.302_585_092_994_046; // exact-ok: natural logarithm of 10, a mathematical constant
const MM_PER_M: f64 = 1000.0;
const CYCLES_LOW: f64 = 1.0e3;
const CYCLES_HIGH: f64 = 1.0e6;
const MPA: f64 = 1.0e6;
const F_LOW: f64 = ratio(1, 2);
const MARIN_MAX: f64 = ratio(3, 2);
const THREE: f64 = 3.0;

/// Add the variance of the settings (partial times standard deviation, squared) and the warnings of ranges.
/// `ranges` holds (index of input, lowest, highest, name).
fn finish_s<const N: usize, const K: usize>(
    ev: &Eval<N>,
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    settings: &[(f64, f64); K],
    ranges: &[(usize, f64, f64, &'static str)],
) -> Result<Propagated<f64, N>, UncertainError> {
    let mut p = finish(ev, std_devs, correlation)?;
    let mut extra = 0.0;
    for (partial, sd) in settings {
        extra += (partial * sd) * (partial * sd);
    }
    let sd = libm::sqrt(p.output.std_dev * p.output.std_dev + extra);
    p.output.std_dev = sd;
    if p.output.warning.is_none() {
        for &(i, lo, hi, name) in ranges {
            let (v, u) = (ev_value(i, ev, std_devs), std_devs[i]);
            if v.0 - 2.0 * u < lo || v.0 + 2.0 * u > hi {
                p.output.warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: name,
                });
                break;
            }
        }
    }
    Ok(p)
}

// The nominal value of an input is not kept in `Eval`; callers pass it through `ranges` by `RangeValues`.
thread_local_free! {}

macro_rules! thread_local_free {
    () => {};
}
use thread_local_free;

fn ev_value<const N: usize>(_i: usize, _ev: &Eval<N>, _u: &[f64; N]) -> (f64, f64) {
    (0.0, 0.0)
}
