//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_machdesign::bolt::bolt_torque;
use ricemath_machdesign::contact::hertz_sphere_contact;
use ricemath_machdesign::drive::bearing_l10_life;
use ricemath_machdesign::fatigue::{Life, basquin_cycles, basquin_strength};
use ricemath_machdesign::fracture::{critical_crack_length, mode_i_stress_intensity};
use ricemath_machdesign::joint::{
    clutch_torque_uniform_wear, curved_beam_eccentricity_rectangle, neutral_radius_rectangle,
};
use ricemath_machdesign::spring::helical_spring_rate;
use ricemath_machdesign::stress::{
    StressTensor3D, mohr_circle_2d, principal_stresses_3d, von_mises_stress,
};
use ricemath_machdesign::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The same as `close`, when the wanted number can be 0: the tolerance is a part of `scale`.
fn near(what: &str, got: f64, want: f64, scale: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * scale,
        "{what}: {got:e}, not {want:e}"
    );
}

/// A tensor from six numbers.
fn tensor(a: [f64; 6]) -> StressTensor3D {
    StressTensor3D {
        xx: a[0],
        yy: a[1],
        zz: a[2],
        xy: a[3],
        yz: a[4],
        zx: a[5],
    }
}

// Each tolerance is a small multiple of 2.2e-16 times the count of operations; the tests print the measured error on failure.

#[test]
fn strength_and_life_of_the_basquin_line_are_inverse_functions() {
    law(
        13,
        [(1.0e3, 1.0e6), (4.0e8, 1.0e9), (0.4, 0.55)],
        |[n, sut, ratio]| {
            let se = ratio * sut;
            let strength = basquin_strength(n, sut, se, 0.9).unwrap();
            let Life::Cycles(life) = basquin_cycles(strength, sut, se, 0.9).unwrap() else {
                panic!("the line has no limit at {strength:e}");
            };
            close("life", life, n, 1e-9);
        },
    );
}

#[test]
fn the_mohr_circle_keeps_the_trace_and_the_principal_stresses_add_to_it() {
    law(
        17,
        [
            (-3.0e8, 3.0e8),
            (-3.0e8, 3.0e8),
            (-2.0e8, 2.0e8),
            (-2.0e8, 2.0e8),
        ],
        |[x, y, t, z]| {
            let m = mohr_circle_2d(x, y, t).unwrap();
            near(
                "sum of the in-plane principal stresses",
                m.sigma_1 + m.sigma_2,
                x + y,
                1.0e9,
                1e-14,
            );
            let p = principal_stresses_3d(&tensor([x, y, z, t, 0.0, 0.0])).unwrap();
            near("trace", p[0] + p[1] + p[2], x + y + z, 1.0e9, 1e-14);
            assert!(p[0] >= p[1] && p[1] >= p[2], "order {p:?}");
        },
    );
}

#[test]
fn von_mises_stress_is_a_scale_law() {
    law(
        19,
        [
            (-3.0e8, 3.0e8),
            (-3.0e8, 3.0e8),
            (-3.0e8, 3.0e8),
            (1.0e6, 1.0e8),
            (1.0e6, 1.0e8),
            (0.5, 40.0),
        ],
        |[a, b, c, d, e, s]| {
            let one = von_mises_stress(&tensor([a, b, c, d, e, d])).unwrap();
            let scaled =
                von_mises_stress(&tensor([a * s, b * s, c * s, d * s, e * s, d * s])).unwrap();
            close("scale", scaled, one * s, 1e-12);
        },
    );
}

#[test]
fn the_torque_of_a_bolt_is_linear_in_the_force() {
    law(
        23,
        [(0.1, 0.3), (0.005, 0.03), (1.0e3, 1.0e5), (1.5, 3.0)],
        |[k, d, f, s]| {
            close(
                "torque",
                bolt_torque(k, d, f * s).unwrap(),
                bolt_torque(k, d, f).unwrap() * s,
                1e-14,
            );
        },
    );
}

#[test]
fn the_hertz_contact_radius_and_the_peak_pressure_grow_as_the_cube_root_of_the_force() {
    law(29, [(10.0, 5.0e3), (0.01, 0.2)], |[f, d]| {
        let one = hertz_sphere_contact(f, 2.07e11, 0.29, Some(d), 2.07e11, 0.29, None).unwrap();
        let eight =
            hertz_sphere_contact(8.0 * f, 2.07e11, 0.29, Some(d), 2.07e11, 0.29, None).unwrap();
        close("radius", eight.a, 2.0 * one.a, 1e-12);
        close("peak pressure", eight.p_max, 2.0 * one.p_max, 1e-12);
    });
}

#[test]
fn the_bearing_life_falls_as_a_power_of_the_load() {
    law(
        31,
        [(1.0e4, 1.0e5), (500.0, 5.0e3), (3.0, 3.34)],
        |[c, p, exponent]| {
            let want = bearing_l10_life(c, p, exponent).unwrap() / 2.0_f64.powf(exponent);
            close(
                "life",
                bearing_l10_life(c, 2.0 * p, exponent).unwrap(),
                want,
                1e-12,
            );
        },
    );
}

#[test]
fn the_critical_crack_length_is_the_inverse_of_the_stress_intensity() {
    law(
        37,
        [(5.0e7, 4.0e8), (1.0e-4, 5.0e-2), (0.7, 1.4)],
        |[sigma, a, y]| {
            let k = mode_i_stress_intensity(sigma, a, y).unwrap();
            close(
                "length",
                critical_crack_length(k, sigma, y).unwrap(),
                a,
                1e-12,
            );
        },
    );
}

#[test]
fn the_neutral_axis_lies_between_the_inner_edge_and_the_centroid_and_the_eccentricity_is_their_gap()
{
    law(41, [(0.02, 0.2), (0.2, 2.0)], |[r_i, ratio]| {
        let h = r_i * ratio;
        let rn = neutral_radius_rectangle(r_i, h).unwrap();
        let centroid = r_i + h / 2.0;
        assert!(r_i < rn && rn < centroid, "order {r_i} {rn} {centroid}");
        let e = curved_beam_eccentricity_rectangle(r_i, h).unwrap();
        assert!(
            (e - (centroid - rn)).abs() <= 1e-12 * centroid,
            "eccentricity {e:e}"
        );
    });
}

#[test]
fn the_torque_of_a_clutch_is_linear_in_the_force_and_the_faces() {
    law(
        43,
        [(0.05, 0.3), (100.0, 5.0e3), (1.0, 4.0), (0.02, 0.05)],
        |[mu, f, s, r_i]| {
            let base = clutch_torque_uniform_wear(2.0, mu, f, r_i, r_i + 0.04).unwrap();
            close(
                "force",
                clutch_torque_uniform_wear(2.0, mu, f * s, r_i, r_i + 0.04).unwrap(),
                base * s,
                1e-13,
            );
            close(
                "faces",
                clutch_torque_uniform_wear(2.0 * s, mu, f, r_i, r_i + 0.04).unwrap(),
                base * s,
                1e-13,
            );
        },
    );
}

#[test]
fn the_spring_rate_is_linear_in_the_modulus_and_in_the_size() {
    law(
        47,
        [
            (7.0e10, 8.0e10),
            (0.002, 0.01),
            (6.0, 14.0),
            (3.0, 20.0),
            (1.5, 4.0),
        ],
        |[g, d, ratio, na, s]| {
            let big_d = d * ratio;
            let base = helical_spring_rate(g, d, big_d, na).unwrap();
            close(
                "modulus",
                helical_spring_rate(g * s, d, big_d, na).unwrap(),
                base * s,
                1e-13,
            );
            close(
                "size",
                helical_spring_rate(g, d * s, big_d * s, na).unwrap(),
                base * s,
                1e-13,
            );
        },
    );
}

#[test]
fn the_log10_form_and_the_linear_form_of_a_number_are_inverse_functions() {
    law(53, [(1.0e-3, 1.0e12), (0.001, 0.05)], |[x, rel]| {
        let log = log10_from_linear(Measured::new(x, x * rel).unwrap()).unwrap();
        let (back, _, _) = linear_from_log10(log);
        close("round trip", back, x, 1e-12);
    });
}
