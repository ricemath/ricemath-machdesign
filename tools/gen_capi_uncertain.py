"""Write capi/src/calls_u.rs: the `_u` and `_propagate` exports of the forms with one scalar output.

Usage: gen_capi_uncertain.py [--check]   (--check fails when the committed file differs)
The table TABLE is the only hand-written part: one row for each form that has the same shape
(n scalar inputs, one output, no setting). tests/uncertain.rs in capi/ compares the table with the
public functions of the crate. Forms of another shape are in OPEN and have a reason. Run
tools/gen_capi.py after this tool.
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "capi" / "src" / "calls_u.rs"

# (module, name, input names in the order of the Rust call). The rust function is <module>::<name>_propagate.
TABLE = [
    ("bolt", "bolt_stiffness", "ad at e l_t l_d"),
    ("bolt", "bolt_torque", "k d force"),
    ("drive", "shaft_diameter_de_goodman", "ma mm ta tm se sut kf kfs n"),
    ("drive", "shaft_diameter_de_elliptic", "ma mm ta tm se sy kf kfs n"),
    ("drive", "shaft_safety_factor_de_goodman", "d ma mm ta tm se sut kf kfs"),
    ("drive", "shaft_safety_factor_de_elliptic", "d ma mm ta tm se sy kf kfs"),
    ("drive", "gear_tooth_bending_stress", "wt b m y k"),
    ("drive", "gear_tooth_contact_stress", "wt b d1 d2 pressure_angle ze k"),
    ("drive", "elastic_coefficient", "e1 nu1 e2 nu2"),
    ("drive", "bearing_l10_life", "c10 p exponent"),
    ("drive", "bearing_l10_hours", "c10 p exponent speed"),
    ("drive", "bearing_equivalent_radial_load", "fr fa x y v"),
    ("fatigue", "modified_goodman", "sa sm se sut"),
    ("fatigue", "soderberg", "sa sm se sy"),
    ("fatigue", "gerber", "sa sm se sut"),
    ("fatigue", "elliptic", "sa sm se sy"),
    ("fatigue", "langer_first_cycle", "sa sm sy"),
    ("fatigue", "surface_factor", "sut a b"),
    ("fatigue", "basquin_strength", "cycles sut se f"),
    ("fatigue", "basquin_cycles", "sa_reversed sut se f"),
    ("fracture", "fatigue_notch_factor", "kt q"),
    ("fracture", "notch_sensitivity_peterson", "r a"),
    ("fracture", "notch_sensitivity_neuber", "r rho"),
    ("fracture", "mode_i_stress_intensity", "sigma a y"),
    ("fracture", "critical_crack_length", "kic sigma y"),
    ("fracture", "paris_c_to_si", "c m"),
    ("fracture", "paris_cycles", "a0 af delta_sigma y c m"),
    ("fracture", "sines_criterion", "tau_oct_a sigma_h_mean alpha beta"),
    ("fracture", "crossland_criterion", "sqrt_j2_a sigma_h_max alpha beta"),
    ("fracture", "sines_beta", "f"),
    ("fracture", "crossland_alpha", "t f"),
    ("joint", "neutral_radius_rectangle", "r_i h"),
    ("joint", "neutral_radius_circle", "r_c radius"),
    ("joint", "neutral_radius_trapezoid", "r_i h b_i b_o"),
    ("joint", "neutral_radius_t_section", "r_i flange_width flange_thickness web_thickness web_height"),
    ("joint", "curved_beam_eccentricity_rectangle", "r_i h"),
    ("joint", "curved_beam_eccentricity_circle", "r_c radius"),
    ("joint", "interference_fit_pressure", "delta r r_i r_o e_i nu_i e_o nu_o"),
    ("joint", "power_screw_raise_torque", "force d lead mu alpha collar_mu collar_d"),
    ("joint", "power_screw_lower_torque", "force d lead mu alpha collar_mu collar_d"),
    ("joint", "power_screw_efficiency", "force lead torque"),
    ("joint", "clutch_torque_uniform_wear", "faces mu force r_i r_o"),
    ("joint", "clutch_torque_uniform_pressure", "faces mu force r_i r_o"),
    ("spring", "helical_spring_direct_shear_factor", "c"),
    ("spring", "helical_spring_stress", "force d_mean d"),
    ("spring", "helical_spring_stress_k", "force d_mean d k"),
    ("spring", "helical_spring_rate", "g d d_mean na"),
    ("stress", "octahedral_shear_stress", "s1 s2 s3"),
    ("stress", "von_mises_stress", "sigma_xx sigma_yy sigma_zz sigma_xy sigma_yz sigma_zx"),
    ("stress", "tresca_stress", "s1 s2 s3"),
    ("stress", "von_mises_safety_factor", "sigma_xx sigma_yy sigma_zz sigma_xy sigma_yz sigma_zx sy"),
    ("stress", "tresca_safety_factor", "s1 s2 s3 sy"),
    ("stress", "max_normal_stress_safety_factor", "s1 s3 sut suc"),
    ("stress", "coulomb_mohr_safety_factor", "s1 s3 sut suc"),
    ("stress", "modified_mohr_safety_factor", "s1 s3 sut suc"),
]

# Forms of another shape: not exported by this task. Each has its reason.
OPEN = {
    "bolted_joint": "several outputs and a bolt count",
    "clamped_member_stiffness": "settings block, layer list",
    "hertz_sphere_contact": "several outputs, optional diameters",
    "hertz_cylinder_contact": "several outputs, optional diameters",
    "curved_beam_stress": "two outputs",
    "interference_fit_stresses": "five outputs",
    "interference_fit_capacity": "two outputs",
    "endurance_limit_estimate": "settings block",
    "size_factor": "named set",
    "marin_endurance_limit": "list of used factors",
    "helical_spring_active_coils": "end type",
    "helical_spring_solid_length": "end type",
    "helical_spring_surge_frequency": "end hold",
    "bearing_l10_life_with": "settings block and bearing kind",
    "stress_transform_2d": "several outputs",
    "mohr_circle_2d": "several outputs",
    "stress_invariants_3d": "several outputs",
    "principal_stresses_3d": "several outputs",
    "palmgren_miner_damage": "slices",
}

HEAD = '''//! Generated by tools/gen_capi_uncertain.py. Do not edit.
//! The `_u` and `_propagate` calls of the forms with one scalar output.
//! A warning is a field of the result. An output that is not available gives the status
//! `RM_MACHDESIGN_UNAVAILABLE` and the reason in the detail struct. After an error the outputs stay as they were.

#![expect(clippy::doc_markdown, reason = "the docs name C identifiers")]
#![expect(clippy::indexing_slicing, reason = "array indices are checked or fixed by the formula")]
#![expect(clippy::undocumented_unsafe_blocks, reason = "each unsafe block is a call across the C interface; the module doc states the pointer rules")]

use super::{rm_machdesign_measured, rm_machdesign_detail, err, RM_MACHDESIGN_NULL_POINTER, align_of, RM_MACHDESIGN_BAD_ARGUMENT, slice_f64, rm_machdesign_uncertain, uncertain_status, guard, out_ref};
use ricemath_machdesign::{bolt, drive, fatigue, fracture, joint, spring, stress, Propagated};

/// The inputs of a `_u` call: `n` measured numbers.
unsafe fn measured_array<const N: usize>(
    p: *const rm_machdesign_measured,
) -> Result<([f64; N], [f64; N]), rm_machdesign_detail> {
    if p.is_null() {
        return Err(err(RM_MACHDESIGN_NULL_POINTER));
    }
    if (p as usize) % align_of::<rm_machdesign_measured>() != 0 {
        return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
    }
    // SAFETY: not null and aligned; the caller promises N readable structs.
    let s = unsafe { core::slice::from_raw_parts(p, N) };
    Ok((
        core::array::from_fn(|i| s[i].value),
        core::array::from_fn(|i| s[i].std_dev),
    ))
}

unsafe fn f64_array<const N: usize>(p: *const f64) -> Result<[f64; N], rm_machdesign_detail> {
    // SAFETY: the caller promises N readable doubles.
    let s = unsafe { slice_f64(p, N)? };
    if s.len() != N {
        return Err(err(RM_MACHDESIGN_NULL_POINTER));
    }
    Ok(core::array::from_fn(|i| s[i]))
}

/// The matrix of correlations, row by row (N*N doubles), or null for none.
unsafe fn corr_matrix<const N: usize>(
    p: *const f64,
) -> Result<Option<[[f64; N]; N]>, rm_machdesign_detail> {
    if p.is_null() {
        return Ok(None);
    }
    // SAFETY: the caller promises N*N readable doubles.
    let s = unsafe { slice_f64(p, N * N)? };
    Ok(Some(core::array::from_fn(|i| {
        core::array::from_fn(|j| s[i * N + j])
    })))
}

fn finish_u<const N: usize>(
    r: Result<Propagated<f64, N>, ricemath_machdesign::UncertainError>,
    out: &mut rm_machdesign_uncertain,
) -> Result<(), rm_machdesign_detail> {
    *out = r.map_err(uncertain_status)?.output.into();
    Ok(())
}

'''

U = '''/// `{name}` with standard deviations (inputs independent): `inputs` has {n} measured numbers in the order {args}.
///
/// # Safety
/// Pointers are null or valid for their use; an array has the length that its name says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_{name}_u(
    inputs: *const rm_machdesign_measured,
    out: *mut rm_machdesign_uncertain,
    detail: *mut rm_machdesign_detail,
) -> i32 {{
    guard(detail, || {{
        // SAFETY: the caller keeps the promises of the function contract.
        let out = unsafe {{ out_ref(out)? }};
        let (v, s) = unsafe {{ measured_array::<{n}>(inputs)? }};
        finish_u({mod}::{name}_propagate(&v, &s, None), out)
    }})
}}

/// `{name}` with correlated inputs: `values` and `std_devs` have {n} numbers in the order {args}; `correlation` is
/// {n}*{n} numbers row by row, or null for independent inputs. The gradient (the derivatives for the inputs) goes to `out_gradient`.
///
/// # Safety
/// Pointers are null or valid for their use; an array has the length that its name says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_machdesign_{name}_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut rm_machdesign_uncertain,
    out_gradient: *mut f64,
    detail: *mut rm_machdesign_detail,
) -> i32 {{
    guard(detail, || {{
        // SAFETY: the caller keeps the promises of the function contract.
        let out = unsafe {{ out_ref(out)? }};
        if out_gradient.is_null() {{
            return Err(err(RM_MACHDESIGN_NULL_POINTER));
        }}
        if (out_gradient as usize) % align_of::<f64>() != 0 {{
            return Err(err(RM_MACHDESIGN_BAD_ARGUMENT));
        }}
        let v = unsafe {{ f64_array::<{n}>(values)? }};
        let s = unsafe {{ f64_array::<{n}>(std_devs)? }};
        let c = unsafe {{ corr_matrix::<{n}>(correlation)? }};
        let p = {mod}::{name}_propagate(&v, &s, c.as_ref()).map_err(uncertain_status)?;
        *out = p.output.into();
        // SAFETY: not null and aligned; the caller promises {n} writable doubles.
        unsafe {{ core::slice::from_raw_parts_mut(out_gradient, {n}) }}.copy_from_slice(&p.gradient);
        Ok(())
    }})
}}

'''


def build():
    out = [HEAD]
    for mod, name, args in TABLE:
        a = args.split()
        out.append(U.format(name=name, mod=mod, n=len(a), args=", ".join(a)))
    out.append("/// The forms of the table: name and number of inputs. A test compares it with the crate.\n")
    out.append("pub const UNCERTAIN_TABLE: &[(&str, usize)] = &[\n")
    for _, name, args in TABLE:
        out.append(f'    ("{name}", {len(args.split())}),\n')
    out.append("];\n")
    run = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"], input="".join(out),
                         capture_output=True, text=True, check=False)
    if run.returncode != 0:
        sys.exit("capi calls_u: rustfmt failed:\n" + run.stderr)
    return run.stdout[run.stdout.index("//! Generated"):]


def main():
    text = build()
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            sys.exit("capi/src/calls_u.rs differs from tools/gen_capi_uncertain.py")
        return
    OUT.write_text(text)
    print(f"{OUT}: written; {len(OPEN)} forms are open")


if __name__ == "__main__":
    main()
