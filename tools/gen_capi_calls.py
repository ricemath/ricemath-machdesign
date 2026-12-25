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

use super::*;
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

def _arg_f(name):
    return [f"{name}: f64"], []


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
    "f": _arg_f, "u32": _arg_u32, "opt": _arg_opt, "slice": _arg_slice, "settings": _arg_settings,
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
