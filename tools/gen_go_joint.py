#!/usr/bin/env python3
"""Write go/joint_gen.go: the plain, Propagate and U forms of the module joint.

The evaluations (go/joint.go) are written by hand from src/joint.rs. Use --check to
compare the file on disk with the generated text."""
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "go", "joint_gen.go")

SCREW = ["force", "d", "lead", "mu", "alpha", "collar_mu", "collar_d"]
# (rust name, eval, inputs, doc of the result, result fields or None, type name)
SINGLE = [
    ("neutral_radius_rectangle", "rectRn", ["r_i", "h"], "the neutral radius r_n of a curved rectangular beam in m (r_i, h in m, above 0)"),
    ("neutral_radius_circle", "circleRn", ["r_c", "radius"], "the neutral radius r_n of a curved round beam in m (r_c, radius in m; radius below r_c)"),
    ("neutral_radius_trapezoid", "trapRn", ["r_i", "h", "b_i", "b_o"], "the neutral radius r_n of a curved trapezoid beam in m (b_i the width at the inner fibre, b_o at the outer fibre, both 0 or more and not both 0)"),
    ("neutral_radius_t_section", "tRn", ["r_i", "flange_width", "flange_thickness", "web_thickness", "web_height"], "the neutral radius r_n of a curved T beam in m (the flange is at the inner fibre; lengths in m, above 0)"),
    ("curved_beam_eccentricity_rectangle", "rectE", ["r_i", "h"], "the eccentricity e = r_c - r_n of a curved rectangular beam in m (r_i, h in m, above 0)"),
    ("curved_beam_eccentricity_circle", "circleE", ["r_c", "radius"], "the eccentricity e = r_c - r_n of a curved round beam in m (radius below r_c)"),
    ("interference_fit_pressure", "pressureEval", ["delta", "r", "r_i", "r_o", "e_i", "nu_i", "e_o", "nu_o"], "the contact pressure of a press fit in Pa (delta the radial interference in m, r the contact radius, r_i the bore of the shaft, r_o the outer radius of the hub, e_i and e_o in Pa, nu_i and nu_o in (-1, 0.5])"),
    ("power_screw_raise_torque", "raiseEval", SCREW, "the torque in N m to raise the load (force in N, d and lead in m, mu the thread friction, alpha the thread half angle in rad below pi/2, collar_mu and collar_d the collar friction and mean diameter, 0 or more)"),
    ("power_screw_lower_torque", "lowerEval", SCREW, "the torque in N m to lower the load; a negative value means that the screw overhauls (inputs as for PowerScrewRaiseTorque)"),
    ("power_screw_efficiency", "efficiencyEval", ["force", "lead", "torque"], "the efficiency F lead / (2 pi T) (force in N, lead in m, torque in N m, all above 0)"),
    ("clutch_torque_uniform_wear", "wearEval", ["faces", "mu", "force", "r_i", "r_o"], "the torque in N m of a disc clutch with uniform wear (faces above 0, mu 0 or more, force in N, r_i 0 or more and not above r_o, r_o in m)"),
    ("clutch_torque_uniform_pressure", "pressureClutchEval", ["faces", "mu", "force", "r_i", "r_o"], "the torque in N m of a disc clutch with uniform pressure (inputs as for ClutchTorqueUniformWear)"),
]
MULTI = [
    ("curved_beam_stress", "curvedEval", ["moment", "force", "area", "r_c", "e", "r_i", "r_o"], "CurvedBeamStressResult", ["Inner", "Outer"],
     "the bending stresses in Pa at the inner and the outer fibre of a curved beam (moment in N m, force in N, area in m^2, r_c, e, r_i, r_o in m; positive moment gives tension at the inner fibre)"),
    ("interference_fit_stresses", "stressesEval", ["delta", "r", "r_i", "r_o", "e_i", "nu_i", "e_o", "nu_o"], "FitStresses", ["Pressure", "HubContactHoop", "HubOuterHoop", "ShaftContactHoop", "ShaftBoreHoop"],
     "the pressure and the hoop stresses of a press fit in Pa (inputs as for InterferenceFitPressure)"),
    ("interference_fit_capacity", "capacityEval", ["pressure", "mu", "r", "length"], "FitCapacity", ["AxialForce", "Torque"],
     "the axial force in N and the torque in N m that a press fit carries (pressure in Pa, mu 0 or more, r and length in m)"),
]


def pascal(s):
    return "".join(p[:1].upper() + p[1:] for p in s.split("_"))


def camel(s):
    p = pascal(s)
    return p[:1].lower() + p[1:]


def single(rust, ev, args, doc):
    n, go, k = len(args), pascal(rust), None
    pa = ", ".join(camel(a) for a in args)
    return f"""// {go} gives {doc}.
func {go}({pa} float64) (float64, error) {{
	res, err := {ev}([]float64{{{pa}}})
	return res.value, err
}}

// {go}Propagate is the form with correlated inputs ({", ".join(args)}). A nil correlation means independent inputs.
func {go}Propagate(values, stdDevs [{n}]float64, correlation [][]float64) (Propagated, error) {{
	res, err := {ev}(values[:])
	return propagate(res, err, stdDevs[:], correlation)
}}

// {go}U is the form with standard deviations (inputs independent).
func {go}U({pa} Measured) (Uncertain, error) {{
	return uForm({ev}, {pa})
}}

"""


def multi(rust, ev, args, typ, fields, doc):
    n, go = len(args), pascal(rust)
    pa = ", ".join(camel(a) for a in args)
    fl = ", ".join(fields)
    vals = ", ".join(f"res[{i}].value" for i in range(len(fields)))
    pr = ", ".join(f"p[{i}]" for i in range(len(fields)))
    us = ", ".join(f"p[{i}].Output" for i in range(len(fields)))
    vv = ", ".join(camel(a) + ".value" for a in args)
    ss = ", ".join(camel(a) + ".stdDev" for a in args)
    return f"""// {typ} is the result of {go}.
type {typ} struct{{ {fl} float64 }}

// {typ}Uncertain is {typ} with an Uncertain for each entry.
type {typ}Uncertain struct{{ {fl} Uncertain }}

// {typ}Propagated is {typ} with a Propagated for each entry.
type {typ}Propagated struct{{ {fl} Propagated }}

// {go} gives {doc}.
func {go}({pa} float64) ({typ}, error) {{
	res, err := {ev}([]float64{{{pa}}})
	if err != nil {{
		return {typ}{{}}, err
	}}
	return {typ}{{{vals}}}, nil
}}

// {go}Propagate is the form with correlated inputs ({", ".join(args)}). A nil correlation means independent inputs.
func {go}Propagate(values, stdDevs [{n}]float64, correlation [][]float64) ({typ}Propagated, error) {{
	res, err := {ev}(values[:])
	p, err := propagateN(res, err, stdDevs[:], correlation)
	if err != nil {{
		return {typ}Propagated{{}}, err
	}}
	return {typ}Propagated{{{pr}}}, nil
}}

// {go}U is the form with standard deviations (inputs independent).
func {go}U({pa} Measured) ({typ}Uncertain, error) {{
	p, err := {go}Propagate([{n}]float64{{{vv}}}, [{n}]float64{{{ss}}}, nil)
	if err != nil {{
		return {typ}Uncertain{{}}, err
	}}
	return {typ}Uncertain{{{", ".join(f"p.{f}.Output" for f in fields)}}}, nil
}}

"""


def build():
    out = "// Code generated by tools/gen_go_joint.py; DO NOT EDIT.\n\npackage machdesign\n\n"
    for s in SINGLE:
        out += single(*s)
    for m in MULTI:
        out += multi(*m)
    return out.rstrip("\n") + "\n"


def main():
    text = build()
    if "--check" in sys.argv:
        with open(OUT, encoding="utf-8") as f:
            if f.read() != text:
                sys.exit("go/joint_gen.go is out of date: run tools/gen_go_joint.py")
        return
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(text)


main()
