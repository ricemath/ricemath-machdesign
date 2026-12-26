"""Write capi/src/calls.rs (stress, fatigue, contact, bolt, spring) and capi/src/calls_more.rs (drive, fracture, joint).

Usage: gen_capi_calls.py [--check]   (--check fails when the committed file differs)
The table below is the only hand-written part. Run tools/gen_capi.py after this tool.
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "capi" / "src" / "calls.rs"
OUT2 = ROOT / "capi" / "src" / "calls_more.rs"

# (rust type of the C parameter, name list) helpers
def f(*names):
    return [(n, "f") for n in names]

TENSOR = [f"sigma_{c}_pa" for c in ("xx", "yy", "zz", "xy", "yz", "zx")]

# Each entry: name, module, args, doc, call (Rust expression), outs [(cname, kind, expr)], pre (extra lines)
# arg kinds: f (f64), u32, opt (nullable *const f64), slice (ptr, len), settings, end, hold, setkey, layers,
#            tensor (six f64 -> `tensor`), marin (six opt -> `factors`)
# out kinds: f (f64), i (i32), 3i / 6i (array of i32 is not used; marin uses `i6`)
SF = [("out_safety_factor", "f", "sf.0"), ("out_no_load", "i", "sf.1")]
F = lambda n: [(n, "f", "r")]
FNS = [
    # ---- stress
    {"name": "stress_transform_2d", "mod": "stress", "args": f("sigma_x_pa", "sigma_y_pa", "tau_xy_pa", "theta_rad"),
         "doc": "Stresses on axes turned by `theta_rad` (plain call).",
         "call": "stress::stress_transform_2d(sigma_x_pa, sigma_y_pa, tau_xy_pa, theta_rad)",
         "outs": [("out_sigma_x_pa", "f", "r.sigma_x"), ("out_sigma_y_pa", "f", "r.sigma_y"), ("out_tau_pa", "f", "r.tau")]},
    {"name": "mohr_circle_2d", "mod": "stress", "args": f("sigma_x_pa", "sigma_y_pa", "tau_xy_pa"),
         "doc": "Mohr circle of a plane stress state (plain call).",
         "call": "stress::mohr_circle_2d(sigma_x_pa, sigma_y_pa, tau_xy_pa)",
         "outs": [("out_centre_pa", "f", "r.centre"), ("out_radius_pa", "f", "r.radius"), ("out_sigma_1_pa", "f", "r.sigma_1"),
               ("out_sigma_2_pa", "f", "r.sigma_2"), ("out_tau_max_pa", "f", "r.tau_max"), ("out_theta_p_rad", "f", "r.theta_p")]},
    {"name": "stress_invariants_3d", "mod": "stress", "args": [("tensor", "tensor")],
         "doc": "The three invariants of a stress tensor (plain call).",
         "call": "stress::stress_invariants_3d(&tensor)",
         "outs": [("out_i1_pa", "f", "r.i1"), ("out_i2_pa2", "f", "r.i2"), ("out_i3_pa3", "f", "r.i3")]},
    {"name": "principal_stresses_3d", "mod": "stress", "args": [("tensor", "tensor")],
         "doc": "Principal stresses, largest first (plain call).",
         "call": "stress::principal_stresses_3d(&tensor)",
         "outs": [("out_sigma_1_pa", "f", "r[0]"), ("out_sigma_2_pa", "f", "r[1]"), ("out_sigma_3_pa", "f", "r[2]")]},
    {"name": "octahedral_shear_stress", "mod": "stress", "args": f("s1_pa", "s2_pa", "s3_pa"),
         "doc": "Octahedral shear stress (plain call).", "call": "stress::octahedral_shear_stress(s1_pa, s2_pa, s3_pa)",
         "outs": F("out_tau_pa")},
    {"name": "von_mises_stress", "mod": "stress", "args": [("tensor", "tensor")],
         "doc": "Von Mises stress (plain call).", "call": "stress::von_mises_stress(&tensor)", "outs": F("out_sigma_pa")},
    {"name": "tresca_stress", "mod": "stress", "args": f("s1_pa", "s2_pa", "s3_pa"),
         "doc": "Tresca stress (plain call).", "call": "stress::tresca_stress(s1_pa, s2_pa, s3_pa)", "outs": F("out_sigma_pa")},
    {"name": "von_mises_safety_factor", "mod": "stress", "args": [("tensor", "tensor")] + f("sy_pa"),
         "doc": "Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity).",
         "call": "stress::von_mises_safety_factor(&tensor, sy_pa)", "pre": ["let sf = "], "outs": SF, "sf": True},
    {"name": "tresca_safety_factor", "mod": "stress", "args": f("s1_pa", "s2_pa", "s3_pa", "sy_pa"),
         "doc": "Tresca safety factor; `out_no_load` is 1 when the stress is 0.",
         "call": "stress::tresca_safety_factor(s1_pa, s2_pa, s3_pa, sy_pa)", "outs": SF, "sf": True},
] + [
    {"name": n, "mod": "stress", "args": f("s1_pa", "s3_pa", "sut_pa", "suc_pa"),
         "doc": f"Safety factor of the {t} theory; `out_no_load` is 1 when the stress is 0.",
         "call": f"stress::{n}(s1_pa, s3_pa, sut_pa, suc_pa)", "outs": SF, "sf": True}
    for n, t in (("max_normal_stress_safety_factor", "maximum normal stress"),
                 ("coulomb_mohr_safety_factor", "Coulomb-Mohr"), ("modified_mohr_safety_factor", "modified Mohr"))
] + [
    # ---- fatigue
    {"name": "endurance_limit_estimate", "mod": "fatigue", "args": f("sut_pa"),
         "doc": "Estimate of the endurance limit of a test bar (plain call).",
         "call": "fatigue::endurance_limit_estimate(sut_pa)", "outs": F("out_se_prime_pa")},
    {"name": "endurance_limit_estimate_with", "mod": "fatigue", "args": [("settings", "settings")] + f("sut_pa"),
         "doc": "Estimate of the endurance limit of a test bar, with a settings block.",
         "call": "fatigue::endurance_limit_estimate_with(settings, sut_pa)", "outs": F("out_se_prime_pa")},
    {"name": "size_factor", "mod": "fatigue", "args": [("set_key", "setkey"), ("diameter_m", "f")],
         "doc": "Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET.",
         "call": "fatigue::size_factor(&set, diameter_m)", "outs": F("out_kb")},
    {"name": "surface_factor", "mod": "fatigue", "args": f("sut_pa", "a", "b"),
         "doc": "Surface factor with the coefficients `a` and `b` (plain call).",
         "call": "fatigue::surface_factor(sut_pa, a, b)", "outs": F("out_ka")},
    {"name": "marin_endurance_limit", "mod": "fatigue",
         "args": f("se_prime_pa") + [("factors", "marin")],
         "doc": "Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries.",
         "call": "fatigue::marin_endurance_limit(se_prime_pa, &factors)",
         "outs": [("out_se_pa", "f", "r.value"), ("out_used", "i6", "r.used")]},
    {"name": "basquin_strength", "mod": "fatigue", "args": f("cycles", "sut_pa", "se_pa", "f"),
         "doc": "Fatigue strength at `cycles` (plain call).", "call": "fatigue::basquin_strength(cycles, sut_pa, se_pa, f)",
         "outs": F("out_strength_pa")},
    {"name": "basquin_cycles", "mod": "fatigue", "args": f("sa_reversed_pa", "sut_pa", "se_pa", "f"),
         "doc": "Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity).",
         "call": "fatigue::basquin_cycles(sa_reversed_pa, sut_pa, se_pa, f)",
         "outs": [("out_cycles", "f", "life.0"), ("out_no_failure", "i", "life.1")], "life": True},
] + [
    {"name": n, "mod": "fatigue", "args": f("sa_pa", "sm_pa", "se_pa", "sut_pa" if lim == "sut" else "sy_pa"),
         "doc": f"Safety factor of the {t} line; `out_no_load` is 1 when the stress is 0.",
         "call": f"fatigue::{n}(sa_pa, sm_pa, se_pa, {lim}_pa)", "outs": SF, "sf": True}
    for n, t, lim in (("modified_goodman", "modified Goodman", "sut"), ("soderberg", "Soderberg", "sy"),
                      ("gerber", "Gerber", "sut"), ("elliptic", "elliptic", "sy"))
] + [
    {"name": "langer_first_cycle", "mod": "fatigue", "args": f("sa_pa", "sm_pa", "sy_pa"),
         "doc": "Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0.",
         "call": "fatigue::langer_first_cycle(sa_pa, sm_pa, sy_pa)", "outs": SF, "sf": True},
    {"name": "palmgren_miner_damage", "mod": "fatigue",
         "args": [("applied", "slice"), ("to_failure", "slice")],
         "doc": "Palmgren-Miner damage sum of the cycles `applied` and `to_failure` (plain call).",
         "call": "fatigue::palmgren_miner_damage(applied, to_failure)", "outs": F("out_damage")},
    # ---- contact
    {"name": "hertz_sphere_contact", "mod": "contact",
         "args": f("force_n", "e1_pa", "nu1") + [("d1_m", "opt")] + f("e2_pa", "nu2") + [("d2_m", "opt")],
         "doc": "Hertz contact of two spheres; a null diameter is a flat plane.",
         "call": "contact::hertz_sphere_contact(force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m)",
         "outs": [("out_a_m", "f", "r.a"), ("out_p_max_pa", "f", "r.p_max"), ("out_approach_m", "f", "r.approach")]},
    {"name": "hertz_cylinder_contact", "mod": "contact",
         "args": f("force_n", "e1_pa", "nu1") + [("d1_m", "opt")] + f("e2_pa", "nu2") + [("d2_m", "opt")] + f("length_m"),
         "doc": "Hertz contact of two parallel cylinders; a null diameter is a flat plane.",
         "call": "contact::hertz_cylinder_contact(force_n, e1_pa, nu1, d1_m, e2_pa, nu2, d2_m, length_m)",
         "outs": [("out_b_m", "f", "r.b"), ("out_p_max_pa", "f", "r.p_max")]},
    # ---- bolt
    {"name": "bolt_stiffness", "mod": "bolt", "args": f("ad_m2", "at_m2", "e_pa", "l_t_m", "l_d_m"),
         "doc": "Stiffness of the bolt in N/m (plain call).", "call": "bolt::bolt_stiffness(ad_m2, at_m2, e_pa, l_t_m, l_d_m)",
         "outs": F("out_kb_n_per_m")},
    {"name": "clamped_member_stiffness", "mod": "bolt",
         "args": f("d_m", "d_w_m") + [("layers", "layers")],
         "doc": "Stiffness of the clamped members in N/m (plain call). Layers: 1 to 8, as thickness and modulus arrays.",
         "call": "bolt::clamped_member_stiffness(d_m, d_w_m, &layers[..n_layers])", "outs": F("out_km_n_per_m")},
    {"name": "clamped_member_stiffness_with", "mod": "bolt",
         "args": [("settings", "settings")] + f("d_m", "d_w_m") + [("layers", "layers")],
         "doc": "Stiffness of the clamped members in N/m, with a settings block (cone half angle).",
         "call": "bolt::clamped_member_stiffness_with(settings, d_m, d_w_m, &layers[..n_layers])", "outs": F("out_km_n_per_m")},
    {"name": "bolted_joint", "mod": "bolt",
         "args": f("kb_n_per_m", "km_n_per_m", "fi_n", "p_n", "at_m2", "sp_pa") + [("n_bolts", "u32")],
         "doc": "Factors of a preloaded bolted joint (plain call).",
         "call": "bolt::bolted_joint(kb_n_per_m, km_n_per_m, fi_n, p_n, at_m2, sp_pa, n_bolts)",
         "outs": [("out_c", "f", "r.c"), ("out_separation_factor", "f", "r.separation_factor"),
               ("out_bolt_stress_pa", "f", "r.bolt_stress"), ("out_proof_factor", "f", "r.proof_factor"),
               ("out_load_factor", "f", "r.load_factor")]},
    {"name": "bolt_torque", "mod": "bolt", "args": f("k", "d_m", "force_n"),
         "doc": "Tightening torque in N m (plain call).", "call": "bolt::bolt_torque(k, d_m, force_n)", "outs": F("out_torque_n_m")},
    # ---- spring
    {"name": "helical_spring_direct_shear_factor", "mod": "spring", "args": f("c"),
         "doc": "Direct shear factor of a helical spring (plain call).",
         "call": "spring::helical_spring_direct_shear_factor(c)", "outs": F("out_ks")},
    {"name": "helical_spring_stress", "mod": "spring", "args": f("force_n", "d_mean_m", "d_m"),
         "doc": "Shear stress of a helical spring (plain call).",
         "call": "spring::helical_spring_stress(force_n, d_mean_m, d_m)", "outs": F("out_tau_pa")},
    {"name": "helical_spring_stress_k", "mod": "spring", "args": f("force_n", "d_mean_m", "d_m", "k"),
         "doc": "Shear stress of a helical spring with the factor `k` (plain call).",
         "call": "spring::helical_spring_stress_k(force_n, d_mean_m, d_m, k)", "outs": F("out_tau_pa")},
    {"name": "helical_spring_rate", "mod": "spring", "args": f("g_pa", "d_m", "d_mean_m", "na"),
         "doc": "Spring rate in N/m (plain call).", "call": "spring::helical_spring_rate(g_pa, d_m, d_mean_m, na)",
         "outs": F("out_rate_n_per_m")},
    {"name": "helical_spring_active_coils", "mod": "spring", "args": [("end_type", "end")] + f("nt"),
         "doc": "Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*).",
         "call": "spring::helical_spring_active_coils(end_type, nt)", "outs": F("out_na")},
    {"name": "helical_spring_solid_length", "mod": "spring", "args": [("end_type", "end")] + f("d_m", "nt"),
         "doc": "Solid length in m (`end_type`: RM_MACHDESIGN_END_*).",
         "call": "spring::helical_spring_solid_length(end_type, d_m, nt)", "outs": F("out_length_m")},
    {"name": "helical_spring_surge_frequency", "mod": "spring",
         "args": [("hold", "hold")] + f("g_pa", "d_m", "d_mean_m", "na", "rho_kg_per_m3"),
         "doc": "Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*).",
         "call": "spring::helical_spring_surge_frequency(hold, g_pa, d_m, d_mean_m, na, rho_kg_per_m3)",
         "outs": F("out_frequency_hz")},
]

HEAD = '''//! Generated by tools/gen_capi_calls.py. Do not edit.
//! The calls of the modules stress, fatigue, contact, bolt and spring.
//! Each call returns a status; the output arguments change only when the status is 0.

#![expect(clippy::doc_markdown, reason = "the docs name C identifiers")]
#![expect(clippy::indexing_slicing, reason = "array indices are checked or fixed by the formula")]
#![expect(clippy::multiple_unsafe_ops_per_block, reason = "one block reads the pointers of a call together")]
#![expect(clippy::similar_names, reason = "formula symbols differ by one letter")]
#![expect(clippy::undocumented_unsafe_blocks, reason = "each unsafe block is a call across the C interface; the module doc states the pointer rules")]

use super::{rm_machdesign_detail, err, RM_MACHDESIGN_BAD_ARGUMENT, RM_MACHDESIGN_NULL_POINTER, plain_status, Error, guard, out_ref, settings_ref, text, RM_MACHDESIGN_CONFIG_UNKNOWN_SET};
use core::mem::align_of;
use ricemath_machdesign::settings::SizeFactor;
use ricemath_machdesign::spring::{EndHold, EndType};
use ricemath_machdesign::stress::{SafetyFactor, StressTensor3D};
use ricemath_machdesign::fatigue::{Life, MarinFactors};
use ricemath_machdesign::{bolt, contact, fatigue, spring, stress};

/// Spring end type: plain.
pub const RM_MACHDESIGN_END_PLAIN: i32 = 0;
/// Spring end type: plain and ground.
pub const RM_MACHDESIGN_END_PLAIN_GROUND: i32 = 1;
/// Spring end type: squared.
pub const RM_MACHDESIGN_END_SQUARED: i32 = 2;
/// Spring end type: squared and ground.
pub const RM_MACHDESIGN_END_SQUARED_GROUND: i32 = 3;
/// Spring end hold: both ends held.
pub const RM_MACHDESIGN_HOLD_BOTH_HELD: i32 = 0;
/// Spring end hold: one end free.
pub const RM_MACHDESIGN_HOLD_ONE_FREE: i32 = 1;

fn to_end_type(v: i32) -> Result<EndType, rm_machdesign_detail> {
    match v {
        RM_MACHDESIGN_END_PLAIN => Ok(EndType::Plain),
        RM_MACHDESIGN_END_PLAIN_GROUND => Ok(EndType::PlainGround),
        RM_MACHDESIGN_END_SQUARED => Ok(EndType::Squared),
        RM_MACHDESIGN_END_SQUARED_GROUND => Ok(EndType::SquaredGround),
        _ => Err(err(RM_MACHDESIGN_BAD_ARGUMENT)),
    }
}

fn to_end_hold(v: i32) -> Result<EndHold, rm_machdesign_detail> {
    match v {
        RM_MACHDESIGN_HOLD_BOTH_HELD => Ok(EndHold::BothHeld),
        RM_MACHDESIGN_HOLD_ONE_FREE => Ok(EndHold::OneFree),
        _ => Err(err(RM_MACHDESIGN_BAD_ARGUMENT)),
    }
}

fn sf_parts(s: SafetyFactor) -> (f64, i32) {
    match s {
        SafetyFactor::Finite(x) => (x, 0),
        _ => (f64::INFINITY, 1),
    }
}

fn life_parts(l: Life) -> (f64, i32) {
    match l {
        Life::Cycles(x) => (x, 0),
        _ => (f64::INFINITY, 1),
    }
}

pub(crate) unsafe fn opt_f64(p: *const f64) -> Result<Option<f64>, rm_machdesign_detail> {
    if p.is_null() {
        return Ok(None);
    }
    if (p as usize) % align_of::<f64>() != 0 {
        return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
    }
    // SAFETY: not null and aligned; the caller promises it points to one readable double.
    Ok(Some(unsafe { *p }))
}

pub(crate) unsafe fn slice_f64<'a>(p: *const f64, len: usize) -> Result<&'a [f64], rm_machdesign_detail> {
    if p.is_null() {
        return if len == 0 { Ok(&[]) } else { Err(err(RM_MACHDESIGN_NULL_POINTER)) };
    }
    if (p as usize) % align_of::<f64>() != 0 {
        return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
    }
    // SAFETY: not null and aligned; the caller promises `len` readable doubles.
    Ok(unsafe { core::slice::from_raw_parts(p, len) })
}

/// Pairs (thickness, modulus) of at most 8 layers; `n` is the count (more than 8 is refused).
unsafe fn layer_pairs(
    t: *const f64,
    e: *const f64,
    n: usize,
) -> Result<[(f64, f64); 8], rm_machdesign_detail> {
    if n > 8 {
        return Err(plain_status(Error::OutOfRange { argument: "layers" }));
    }
    // SAFETY: the caller promises `n` readable doubles at each pointer.
    let (t, e) = unsafe { (slice_f64(t, n)?, slice_f64(e, n)?) };
    let mut out = [(1.0, 1.0); 8];
    for i in 0..n {
        out[i] = (t[i], e[i]);
    }
    Ok(out)
}

'''

HEAD2 = '''//! Generated by tools/gen_capi_calls.py. Do not edit.
//! The calls of the modules drive, fracture and joint.
//! Each call returns a status; the output arguments change only when the status is 0.

#![expect(clippy::doc_markdown, reason = "the docs name C identifiers")]
#![expect(clippy::similar_names, reason = "formula symbols differ by one letter")]
#![expect(clippy::undocumented_unsafe_blocks, reason = "each unsafe block is a call across the C interface; the module doc states the pointer rules")]
#![expect(missing_debug_implementations, reason = "a C interface type with a raw pointer")]

use super::{rm_machdesign_detail, err, RM_MACHDESIGN_BAD_ARGUMENT, RM_MACHDESIGN_NULL_POINTER, guard, out_ref, plain_status, settings_ref};
use super::calls::opt_f64;
use core::mem::align_of;
use ricemath_machdesign::drive::BearingKind;
use ricemath_machdesign::joint::Weld;
use ricemath_machdesign::{drive, fracture, joint};

/// Bearing kind: ball bearing.
pub const RM_MACHDESIGN_BEARING_BALL: i32 = 0;
/// Bearing kind: roller bearing.
pub const RM_MACHDESIGN_BEARING_ROLLER: i32 = 1;

fn to_bearing_kind(v: i32) -> Result<BearingKind, rm_machdesign_detail> {
    match v {
        RM_MACHDESIGN_BEARING_BALL => Ok(BearingKind::Ball),
        RM_MACHDESIGN_BEARING_ROLLER => Ok(BearingKind::Roller),
        _ => Err(err(RM_MACHDESIGN_BAD_ARGUMENT)),
    }
}

/// One fillet weld: end points in m and the leg in m.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct rm_machdesign_weld {
    /// First end, x in m.
    pub x1_m: f64,
    /// First end, y in m.
    pub y1_m: f64,
    /// Second end, x in m.
    pub x2_m: f64,
    /// Second end, y in m.
    pub y2_m: f64,
    /// Leg of the weld in m.
    pub leg_m: f64,
}

/// Function of the crack length `a` in m that gives the geometry factor `Y` (a null pointer is refused).
#[expect(non_camel_case_types, reason = "C names of the C interface")]
pub type rm_machdesign_geometry_fn = Option<extern "C" fn(f64) -> f64>;

/// The welds of the caller: `n` records; a null pointer with `n > 0` is refused.
unsafe fn weld_list(p: *const rm_machdesign_weld, n: usize) -> Result<Vec<Weld>, rm_machdesign_detail> {
    if p.is_null() {
        return Err(err(RM_MACHDESIGN_NULL_POINTER));
    }
    if (p as usize) % align_of::<rm_machdesign_weld>() != 0 {
        return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
    }
    // SAFETY: not null and aligned; the caller promises `n` readable records.
    let list = unsafe { core::slice::from_raw_parts(p, n) };
    Ok(list.iter().map(|w| Weld { x1: w.x1_m, y1: w.y1_m, x2: w.x2_m, y2: w.y2_m, leg: w.leg_m }).collect())
}

'''


def fn2(name, mod, names, doc, outs, rust=None, kinds=None):
    """Entry for a call: `names` are the C argument names, in the order of the Rust arguments."""
    args = [(n, (kinds or {}).get(n, "f")) for n in names]
    rust_args = ", ".join(rust if rust is not None else names)
    outs = [(o, "i" if o.startswith("out_is_") else "f", e) for o, e in outs]
    return {"name": name, "mod": mod, "args": args, "doc": doc, "call": f"{mod}::{name}({rust_args})", "outs": outs}


def single(out, expr="r"):
    return [(out, expr)]


SHAFT = ["ma_n_m", "mm_n_m", "ta_n_m", "tm_n_m", "se_pa"]
FNS2 = [
    # ---- drive
    fn2("shaft_diameter_de_goodman", "drive", SHAFT + ["sut_pa", "kf", "kfs", "n"],
        "Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call).", single("out_diameter_m")),
    fn2("shaft_diameter_de_elliptic", "drive", SHAFT + ["sy_pa", "kf", "kfs", "n"],
        "Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call).", single("out_diameter_m")),
    fn2("shaft_safety_factor_de_goodman", "drive", ["d_m"] + SHAFT + ["sut_pa", "kf", "kfs"],
        "Safety factor of a given shaft diameter, Goodman line (plain call).", single("out_safety_factor")),
    fn2("shaft_safety_factor_de_elliptic", "drive", ["d_m"] + SHAFT + ["sy_pa", "kf", "kfs"],
        "Safety factor of a given shaft diameter, elliptic line (plain call).", single("out_safety_factor")),
    fn2("gear_tooth_bending_stress", "drive", ["wt_n", "b_m", "m_m", "y", "k"],
        "Bending stress of a gear tooth in Pa (plain call).", single("out_sigma_pa")),
    fn2("gear_tooth_contact_stress", "drive", ["wt_n", "b_m", "d1_m", "d2_m", "pressure_angle_rad", "ze_sqrt_pa", "k"],
        "Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call).", single("out_sigma_pa")),
    fn2("elastic_coefficient", "drive", ["e1_pa", "nu1", "e2_pa", "nu2"],
        "Elastic coefficient of a gear pair in sqrt(Pa) (plain call).", single("out_ze_sqrt_pa")),
    fn2("bearing_equivalent_radial_load", "drive", ["fr_n", "fa_n", "x", "y", "v"],
        "Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n` (plain call).",
        [("out_load_n", "r.load"), ("out_is_floored", "i32::from(r.floored)")]),
    fn2("bearing_l10_life", "drive", ["c10_n", "p_n", "exponent"],
        "Rating life in 10^6 revolutions (plain call).", single("out_life_mrev")),
    fn2("bearing_l10_life_with", "drive", ["settings", "kind", "c10_n", "p_n"],
        "Rating life in 10^6 revolutions, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*).",
        single("out_life_mrev"), rust=["settings", "kind", "c10_n", "p_n"],
        kinds={"settings": "settings", "kind": "bearing"}),
    fn2("bearing_l10_hours", "drive", ["c10_n", "p_n", "exponent", "speed_rev_per_s"],
        "Rating life in hours (plain call).", single("out_hours")),
    fn2("bearing_l10_hours_with", "drive", ["settings", "kind", "c10_n", "p_n", "speed_rev_per_s"],
        "Rating life in hours, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*).",
        single("out_hours"), kinds={"settings": "settings", "kind": "bearing"}),
    # ---- fracture
    fn2("fatigue_notch_factor", "fracture", ["kt", "q"], "Fatigue notch factor (plain call).", single("out_kf")),
    fn2("notch_sensitivity_peterson", "fracture", ["r_m", "a_m"], "Notch sensitivity of Peterson (plain call).", single("out_q")),
    fn2("notch_sensitivity_neuber", "fracture", ["r_m", "rho_m"], "Notch sensitivity of Neuber (plain call).", single("out_q")),
    fn2("mode_i_stress_intensity", "fracture", ["sigma_pa", "a_m", "y"],
        "Mode I stress intensity in Pa sqrt(m) (plain call).", single("out_k_pa_sqrt_m")),
    fn2("critical_crack_length", "fracture", ["kic_pa_sqrt_m", "sigma_pa", "y"],
        "Critical crack length in m (plain call).", single("out_a_m")),
    fn2("paris_c_to_si", "fracture", ["c", "m"], "Paris coefficient in SI units from mm per cycle and MPa sqrt(m).", single("out_c_si")),
    fn2("paris_cycles", "fracture", ["a0_m", "af_m", "delta_sigma_pa", "y", "c", "m"],
        "Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call).", single("out_cycles")),
    {"name": "paris_cycles_with_geometry", "mod": "fracture",
     "args": [(n, "f") for n in ("a0_m", "af_m", "delta_sigma_pa", "c", "m")] + [("kic_pa_sqrt_m", "opt"), ("intervals", "usize"),
              ("y", "geom")],
     "doc": "Cycles of crack growth with a geometry factor `y(a_m)` from a C function; a null `kic_pa_sqrt_m` has no limit.",
     "call": "fracture::paris_cycles_with_geometry(a0_m, af_m, delta_sigma_pa, c, m, kic_pa_sqrt_m, intervals, |a| y(a))",
     "outs": single("out_cycles") and [("out_cycles", "f", "r")]},
    fn2("sines_criterion", "fracture", ["tau_oct_a_pa", "sigma_h_mean_pa", "alpha", "beta_pa"],
        "Safety factor of the Sines criterion (plain call).", single("out_n")),
    fn2("crossland_criterion", "fracture", ["sqrt_j2_a_pa", "sigma_h_max_pa", "alpha", "beta_pa"],
        "Safety factor of the Crossland criterion (plain call).", single("out_n")),
    fn2("sines_beta", "fracture", ["f_pa"], "Coefficient `beta` of the Sines criterion from the bending limit.", single("out_beta_pa")),
    fn2("crossland_alpha", "fracture", ["t_pa", "f_pa"],
        "Coefficient `alpha` of the Crossland criterion from the torsion and bending limits.", single("out_alpha")),
    # ---- joint
    fn2("curved_beam_stress", "joint", ["moment_n_m", "force_n", "area_m2", "r_c_m", "e_m", "r_i_m", "r_o_m"],
        "Stresses at the inner and outer fibre of a curved beam in Pa (plain call).",
        [("out_inner_pa", "r.inner"), ("out_outer_pa", "r.outer")]),
    fn2("neutral_radius_rectangle", "joint", ["r_i_m", "h_m"], "Neutral radius of a rectangle in m.", single("out_r_n_m")),
    fn2("neutral_radius_circle", "joint", ["r_c_m", "radius_m"], "Neutral radius of a circle in m.", single("out_r_n_m")),
    fn2("neutral_radius_trapezoid", "joint", ["r_i_m", "h_m", "b_i_m", "b_o_m"],
        "Neutral radius of a trapezoid in m.", single("out_r_n_m")),
    fn2("neutral_radius_t_section", "joint", ["r_i_m", "flange_width_m", "flange_thickness_m", "web_thickness_m", "web_height_m"],
        "Neutral radius of a T section in m.", single("out_r_n_m")),
    fn2("curved_beam_eccentricity_rectangle", "joint", ["r_i_m", "h_m"], "Eccentricity of a rectangle in m.", single("out_e_m")),
    fn2("curved_beam_eccentricity_circle", "joint", ["r_c_m", "radius_m"], "Eccentricity of a circle in m.", single("out_e_m")),
] + [
    fn2(n, "joint", ["delta_m", "r_m", "r_i_m", "r_o_m", "e_i_pa", "nu_i", "e_o_pa", "nu_o"], d, o)
    for n, d, o in (
        ("interference_fit_pressure", "Pressure of a press fit in Pa (plain call).", single("out_pressure_pa")),
        ("interference_fit_stresses", "Pressure and hoop stresses of a press fit in Pa (plain call).",
         [("out_pressure_pa", "r.pressure"), ("out_hub_contact_hoop_pa", "r.hub_contact_hoop"),
          ("out_hub_outer_hoop_pa", "r.hub_outer_hoop"), ("out_shaft_contact_hoop_pa", "r.shaft_contact_hoop"),
          ("out_shaft_bore_hoop_pa", "r.shaft_bore_hoop")]))
] + [
    fn2("interference_fit_capacity", "joint", ["pressure_pa", "mu", "r_m", "length_m"],
        "Axial force in N and torque in N m that a press fit holds (plain call).",
        [("out_axial_force_n", "r.axial_force"), ("out_torque_n_m", "r.torque")]),
    {"name": "fillet_weld_group_stress", "mod": "joint",
     "args": [("welds", "welds")] + [(n, "f") for n in ("fx_n", "fy_n", "fz_n", "mx_n_m", "my_n_m", "torsion_n_m")],
     "doc": "Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point.",
     "call": "joint::fillet_weld_group_stress(&welds, [fx_n, fy_n, fz_n], [mx_n_m, my_n_m], torsion_n_m)",
     "outs": [("out_centroid_x_m", "f", "r.centroid.0"), ("out_centroid_y_m", "f", "r.centroid.1"),
              ("out_area_m2", "f", "r.area"), ("out_i_xx_m4", "f", "r.i_xx"), ("out_i_yy_m4", "f", "r.i_yy"),
              ("out_i_xy_m4", "f", "r.i_xy"), ("out_max_stress_pa", "f", "r.max_stress"),
              ("out_point_x_m", "f", "r.point.0"), ("out_point_y_m", "f", "r.point.1"),
              ("out_weld", "i", "i32::try_from(r.weld).unwrap_or(i32::MAX)")]},
    fn2("power_screw_raise_torque", "joint", ["force_n", "d_m", "lead_m", "mu", "alpha_rad", "collar_mu", "collar_d_m"],
        "Torque to raise the load in N m (plain call).", single("out_torque_n_m")),
    fn2("power_screw_lower_torque", "joint", ["force_n", "d_m", "lead_m", "mu", "alpha_rad", "collar_mu", "collar_d_m"],
        "Torque to lower the load in N m (plain call).", single("out_torque_n_m")),
    fn2("power_screw_efficiency", "joint", ["force_n", "lead_m", "torque_n_m"], "Efficiency of a power screw.", single("out_efficiency")),
    fn2("power_screw_self_locking", "joint", ["d_m", "lead_m", "mu", "alpha_rad"],
        "`out_is_self_locking` is 1 when the screw is self locking.", single("out_is_self_locking", "i32::from(r)")),
    fn2("clutch_torque_uniform_wear", "joint", ["faces", "mu", "force_n", "r_i_m", "r_o_m"],
        "Torque of a clutch in N m, uniform wear (plain call).", single("out_torque_n_m")),
    fn2("clutch_torque_uniform_pressure", "joint", ["faces", "mu", "force_n", "r_i_m", "r_o_m"],
        "Torque of a clutch in N m, uniform pressure (plain call).", single("out_torque_n_m")),
]
for _f in FNS2:
    _f["outs"] = [(o[0], o[1], o[2]) if len(o) == 3 else (o[0], "i" if o[0].startswith("out_is_") else "f", o[1]) for o in _f["outs"]]


def _arg_f(name):
    return [f"{name}: f64"], []


def _arg_usize(name):
    return [f"{name}: usize"], []


def _arg_u32(name):
    return [f"{name}: u32"], []


def _arg_opt(name):
    return [f"{name}: *const f64"], [f"let {name} = unsafe {{ opt_f64({name})? }};"]


def _arg_slice(name):
    return ([f"{name}: *const f64", f"{name}_len: usize"],
            [f"let {name} = unsafe {{ slice_f64({name}, {name}_len)? }};"])


def _arg_settings(name):
    return [f"{name}: *const u8"], [f"let {name} = unsafe {{ settings_ref({name})? }};"]


def _arg_setkey(name):
    return ([f"{name}: *const u8", f"{name}_len: usize"],
            [f"let key = unsafe {{ text({name}, {name}_len)? }};",
             "let set = SizeFactor::by_key(key).ok_or(err(RM_MACHDESIGN_CONFIG_UNKNOWN_SET))?;"])


def _arg_end(name):
    return [f"{name}: i32"], [f"let {name} = to_end_type({name})?;"]


def _arg_hold(name):
    return [f"{name}: i32"], [f"let {name} = to_end_hold({name})?;"]


def _arg_layers(_name):
    return (["layer_thickness_m: *const f64", "layer_modulus_pa: *const f64", "n_layers: usize"],
            ["let layers = unsafe { layer_pairs(layer_thickness_m, layer_modulus_pa, n_layers)? };"])


def _arg_tensor(_name):
    return ([f"{c}: f64" for c in TENSOR],
            [("let tensor = StressTensor3D { xx: sigma_xx_pa, yy: sigma_yy_pa, zz: sigma_zz_pa, "
             "xy: sigma_xy_pa, yz: sigma_yz_pa, zx: sigma_zx_pa };")])


def _arg_marin(_name):
    names = ["surface", "size", "load", "temperature", "reliability", "miscellaneous"]
    pre = [f"let {n} = unsafe {{ opt_f64({n})? }};" for n in names]
    pre.append("let factors = MarinFactors { surface, size, load, temperature, reliability, miscellaneous };")
    return [f"{n}: *const f64" for n in names], pre


def _arg_bearing(name):
    return [f"{name}: i32"], [f"let {name} = to_bearing_kind({name})?;"]


def _arg_welds(_name):
    return (["welds: *const rm_machdesign_weld", "n_welds: usize"],
            ["let welds = unsafe { weld_list(welds, n_welds)? };"])


def _arg_geom(name):
    return [f"{name}: rm_machdesign_geometry_fn"], [f"let {name} = {name}.ok_or(err(RM_MACHDESIGN_NULL_POINTER))?;"]


ARG_KINDS = {
    "bearing": _arg_bearing, "welds": _arg_welds, "geom": _arg_geom,
    "f": _arg_f, "u32": _arg_u32, "usize": _arg_usize, "opt": _arg_opt, "slice": _arg_slice, "settings": _arg_settings,
    "setkey": _arg_setkey, "end": _arg_end, "hold": _arg_hold, "layers": _arg_layers,
    "tensor": _arg_tensor, "marin": _arg_marin,
}


def _out_lines(outs):
    params, outpre, body = [], [], []
    for cname, kind, expr in outs:
        params.append(f"{cname}: *mut {'f64' if kind == 'f' else 'i32'}")
        cast = ".cast::<[i32; 6]>()" if kind == "i6" else ""
        outpre.append(f"let {cname} = unsafe {{ out_ref({cname}{cast})? }};")
        body.append(f"*{cname} = {expr}.map(i32::from);" if kind == "i6" else f"*{cname} = {expr};")
    return params, outpre, body


def gen(fn):
    params, pre = [], []
    for name, kind in fn["args"]:
        p, q = ARG_KINDS[kind](name)
        params += p
        pre += q
    oparams, outpre, obody = _out_lines(fn["outs"])
    params += oparams + ["detail: *mut rm_machdesign_detail"]
    body = outpre + pre + [f"let r = {fn['call']}.map_err(plain_status)?;"]
    if fn.get("sf"):
        body.append("let sf = sf_parts(r);")
    if fn.get("life"):
        body.append("let life = life_parts(r);")
    body += obody + ["Ok(())"]
    lines = [f"/// {fn['doc']}", "///", "/// # Safety",
             "/// Pointers are null or valid for their use; an array has the length that its name says.",
             "#[unsafe(no_mangle)]",
             f"pub unsafe extern \"C\" fn rm_machdesign_{fn['name']}("]
    lines += [f"    {p}," for p in params]
    lines += [") -> i32 {", "    guard(detail, || {",
              "        // SAFETY: the caller keeps the promises of the function contract."]
    lines += ["        " + b for b in body]
    lines += ["    })", "}"]
    return "\n".join(lines) + "\n"


def build(head=HEAD, fns=FNS):
    raw = head + "\n".join(gen(fn) for fn in fns)
    run = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"], input=raw,
                         capture_output=True, text=True, check=False)
    if run.returncode != 0:
        sys.exit("capi calls: rustfmt failed:\n" + run.stderr)
    # rustfmt writes a file name line before the text with --emit stdout in some versions
    out = run.stdout
    return out[out.index("//! Generated"):]


def main():
    for path, new in ((OUT, build()), (OUT2, build(HEAD2, FNS2))):
        if "--check" not in sys.argv:
            path.write_text(new)
        elif not (path.exists() and path.read_text() == new):
            sys.exit(f"capi calls: {path.name} differs; run tools/gen_capi_calls.py")
    if "--check" in sys.argv:
        print("capi calls: up to date")


main()
