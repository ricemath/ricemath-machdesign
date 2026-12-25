/* C99 smoke test of the C library. Built and run by tools/gate.sh. */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_machdesign.h"

#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)
#define S(t) ((const uint8_t *)(t)), (sizeof(t) - 1)

static double geometry(double a_m) { return 1.12 + 0.0 * a_m; }

int main(void)
{
    uint8_t block[512] __attribute__((aligned(16)));
    rm_machdesign_detail d;
    rm_machdesign_measured m;
    size_t n = 0;
    uint64_t f1 = 0, f2 = 0;
    uint8_t buf[4096];

    CHECK(rm_machdesign_settings_size() <= sizeof block);
    CHECK(rm_machdesign_settings_align() <= 16);
    CHECK(rm_machdesign_settings_default(NULL, &d) == RM_MACHDESIGN_NULL_POINTER);
    CHECK(rm_machdesign_settings_default(block, &d) == RM_MACHDESIGN_OK);
    CHECK(rm_machdesign_settings_get(block, S("constants.speed_of_light"), &m, &d) == 0);
    CHECK(m.value == 299792458.0 && m.std_dev == 0.0);
    CHECK(rm_machdesign_settings_apply_yaml(block, S("machdesign:\n  constants.speed_of_light: 3e8\n"), &n, &d) == 0);
    CHECK(n == 1);
    CHECK(rm_machdesign_settings_get(block, S("constants.speed_of_light"), &m, NULL) == 0);
    CHECK(m.value == 3e8);
    CHECK(rm_machdesign_settings_apply_yaml(block, S("machdesign:\n  constants.gravity: 1\n"), &n, &d)
          == RM_MACHDESIGN_CONFIG_UNKNOWN_KEY);
    CHECK(d.line == 2 && d.kind == RM_MACHDESIGN_CONFIG_UNKNOWN_KEY);
    CHECK(rm_machdesign_settings_get(NULL, S("x"), &m, NULL) == RM_MACHDESIGN_NULL_POINTER);
    CHECK(rm_machdesign_settings_yaml(block, NULL, 0, &n, &d) == 0);
    CHECK(n > 0 && n <= sizeof buf);
    CHECK(rm_machdesign_settings_yaml(block, buf, sizeof buf, &n, &d) == 0);
    CHECK(strncmp((const char *)buf, "machdesign:\n", 12) == 0);
    CHECK(rm_machdesign_settings_fingerprint(block, &f1, &d) == 0);
    CHECK(rm_machdesign_settings_default(block, &d) == 0);
    CHECK(rm_machdesign_settings_fingerprint(block, &f2, &d) == 0);
    CHECK(f1 != f2);
    CHECK(rm_machdesign_settings_validate(block, &d) == 0);
    CHECK(rm_machdesign_settings_info_count() > 0);
    {
        double a, b, c, e, g, h;
        int32_t nl = -1, used[6];
        const double t[1] = {0.02}, md[1] = {200e9}, applied[2] = {1e4, 5e4}, fail[2] = {1e5, 1e6};
        double sa = 0.8, sz = 0.9;
        /* stress */
        CHECK(rm_machdesign_von_mises_stress(100e6, 0, 0, 0, 0, 0, &a, NULL) == 0 && a == 100e6);
        CHECK(rm_machdesign_principal_stresses_3d(1, 2, 3, 0, 0, 0, &a, &b, &c, &d) == 0 && a == 3);
        CHECK(rm_machdesign_stress_invariants_3d(1, 2, 3, 0, 0, 0, &a, &b, &c, &d) == 0 && a == 6);
        CHECK(rm_machdesign_octahedral_shear_stress(1, 2, 3, &a, &d) == 0);
        CHECK(rm_machdesign_tresca_stress(1, 2, 3, &a, &d) == 0 && a == 2);
        CHECK(rm_machdesign_stress_transform_2d(10, 0, 0, 0, &a, &b, &c, &d) == 0 && a == 10);
        CHECK(rm_machdesign_mohr_circle_2d(10, 0, 0, &a, &b, &c, &e, &g, &h, &d) == 0 && c == 10);
        CHECK(rm_machdesign_von_mises_safety_factor(100e6, 0, 0, 0, 0, 0, 300e6, &a, &nl, &d) == 0 && a == 3.0 && nl == 0);
        CHECK(rm_machdesign_tresca_safety_factor(0, 0, 0, 250e6, &a, &nl, &d) == 0 && nl == 1);
        CHECK(rm_machdesign_max_normal_stress_safety_factor(100e6, 0, 200e6, 400e6, &a, &nl, &d) == 0 && a == 2.0);
        CHECK(rm_machdesign_coulomb_mohr_safety_factor(100e6, 0, 200e6, 400e6, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_modified_mohr_safety_factor(100e6, 0, 200e6, 400e6, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_von_mises_stress(NAN, 0, 0, 0, 0, 0, &a, &d) == RM_MACHDESIGN_NOT_FINITE);
        /* fatigue */
        CHECK(rm_machdesign_endurance_limit_estimate(600e6, &a, &d) == 0 && a == 300e6);
        CHECK(rm_machdesign_endurance_limit_estimate_with(block, 600e6, &b, &d) == 0);
        CHECK(rm_machdesign_size_factor(S("nasa_rp1123"), 0.0076, &a, &d) == 0);
        CHECK(rm_machdesign_size_factor(S("nope"), 0.0076, &a, &d) == RM_MACHDESIGN_CONFIG_UNKNOWN_SET);
        CHECK(rm_machdesign_surface_factor(600e6, 1, 1, &a, &d) == 0);
        CHECK(rm_machdesign_marin_endurance_limit(300e6, &sa, &sz, NULL, NULL, NULL, NULL, &a, used, &d) == 0);
        CHECK(used[0] == 1 && used[2] == 0);
        CHECK(rm_machdesign_basquin_strength(1e5, 600e6, 300e6, 0.9, &a, &d) == 0);
        CHECK(rm_machdesign_basquin_cycles(400e6, 600e6, 300e6, 0.9, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_modified_goodman(100e6, 100e6, 200e6, 600e6, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_soderberg(100e6, 100e6, 200e6, 400e6, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_gerber(100e6, 100e6, 200e6, 600e6, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_elliptic(100e6, 100e6, 200e6, 400e6, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_langer_first_cycle(100e6, 100e6, 400e6, &a, &nl, &d) == 0);
        CHECK(rm_machdesign_palmgren_miner_damage(applied, 2, fail, 2, &a, &d) == 0 && a > 0);
        CHECK(rm_machdesign_palmgren_miner_damage(NULL, 2, fail, 2, &a, &d) == RM_MACHDESIGN_NULL_POINTER);
        /* contact */
        {
            double d1 = 0.02;
            CHECK(rm_machdesign_hertz_sphere_contact(1000, 200e9, 0.3, &d1, 200e9, 0.3, &d1, &a, &b, &c, &d) == 0);
            CHECK(rm_machdesign_hertz_sphere_contact(1000, 200e9, 0.3, NULL, 200e9, 0.3, NULL, &a, &b, &c, &d)
                  == RM_MACHDESIGN_OUT_OF_RANGE);
            CHECK(rm_machdesign_hertz_cylinder_contact(1000, 200e9, 0.3, &d1, 200e9, 0.3, NULL, 0.05, &a, &b, &d) == 0);
        }
        /* bolt */
        CHECK(rm_machdesign_bolt_stiffness(1e-4, 8e-5, 200e9, 0.01, 0.02, &a, &d) == 0);
        CHECK(rm_machdesign_clamped_member_stiffness(0.01, 0.015, t, md, 1, &a, &d) == 0);
        CHECK(rm_machdesign_clamped_member_stiffness_with(block, 0.01, 0.015, t, md, 1, &b, &d) == 0 && a == b);
        CHECK(rm_machdesign_clamped_member_stiffness(0.01, 0.015, t, md, 0, &a, &d) != 0);
        CHECK(rm_machdesign_bolted_joint(1e8, 4e8, 10e3, 5e3, 8e-5, 600e6, 2, &a, &b, &c, &e, &g, &d) == 0);
        CHECK(rm_machdesign_bolt_torque(0.2, 0.01, 10e3, &a, &d) == 0 && a == 20.0);
        /* spring */
        CHECK(rm_machdesign_helical_spring_direct_shear_factor(8, &a, &d) == 0);
        CHECK(rm_machdesign_helical_spring_stress(100, 0.016, 0.002, &a, &d) == 0);
        CHECK(rm_machdesign_helical_spring_stress_k(100, 0.016, 0.002, 1.2, &a, &d) == 0);
        CHECK(rm_machdesign_helical_spring_rate(80e9, 0.002, 0.016, 10, &a, &d) == 0);
        CHECK(rm_machdesign_helical_spring_active_coils(RM_MACHDESIGN_END_SQUARED_GROUND, 12, &a, &d) == 0);
        CHECK(rm_machdesign_helical_spring_active_coils(77, 12, &a, &d) == RM_MACHDESIGN_BAD_ARGUMENT);
        CHECK(rm_machdesign_helical_spring_solid_length(RM_MACHDESIGN_END_PLAIN, 0.002, 12, &a, &d) == 0);
        CHECK(rm_machdesign_helical_spring_surge_frequency(RM_MACHDESIGN_HOLD_ONE_FREE, 80e9, 0.002, 0.016, 10, 7850, &a, &d) == 0);
        /* drive */
        {
            double fo, o1, o2, o3, o4, o5, o6, o7, o8;
            int32_t fl, wi, sl;
            CHECK(rm_machdesign_shaft_diameter_de_goodman(100, 0, 0, 150, 200e6, 600e6, 1.8, 1.4, 2, &a, &d) == 0);
            CHECK(rm_machdesign_shaft_diameter_de_elliptic(100, 0, 0, 150, 200e6, 450e6, 1.8, 1.4, 2, &a, &d) == 0);
            CHECK(rm_machdesign_shaft_safety_factor_de_goodman(0.03, 100, 40, 60, 150, 200e6, 600e6, 1.8, 1.4, &a, &d) == 0);
            CHECK(rm_machdesign_shaft_safety_factor_de_elliptic(0.03, 100, 40, 60, 150, 200e6, 450e6, 1.8, 1.4, &a, &d) == 0);
            CHECK(rm_machdesign_shaft_diameter_de_goodman(100, 0, 0, 150, 200e6, 600e6, 1.8, 1.4, -2, &b, &d) != 0);
            CHECK(rm_machdesign_gear_tooth_bending_stress(1000, 0.02, 0.004, 0.3, 1.2, &a, &d) == 0);
            CHECK(rm_machdesign_gear_tooth_contact_stress(1000, 0.02, 0.05, 0.1, 0.3491, 187027, 1.2, &a, &d) == 0);
            CHECK(rm_machdesign_elastic_coefficient(200e9, 0.3, 200e9, 0.3, &a, &d) == 0);
            CHECK(rm_machdesign_bearing_equivalent_radial_load(1000, 500, 0.56, 1.5, 1.2, &a, &fl, &d) == 0 && fl == 0);
            CHECK(rm_machdesign_bearing_l10_life(5000, 1000, 3, &a, &d) == 0 && a == 125.0);
            CHECK(rm_machdesign_bearing_l10_life_with(block, RM_MACHDESIGN_BEARING_BALL, 5000, 1000, &b, &d) == 0 && b == a);
            CHECK(rm_machdesign_bearing_l10_life_with(block, 7, 5000, 1000, &b, &d) == RM_MACHDESIGN_BAD_ARGUMENT);
            CHECK(rm_machdesign_bearing_l10_hours(5000, 1000, 3, 25, &a, &d) == 0);
            CHECK(rm_machdesign_bearing_l10_hours_with(block, RM_MACHDESIGN_BEARING_ROLLER, 5000, 1000, 25, &b, &d) == 0);
            /* fracture */
            CHECK(rm_machdesign_fatigue_notch_factor(2.5, 0.8, &a, &d) == 0);
            CHECK(rm_machdesign_notch_sensitivity_peterson(0.002, 0.0005, &a, &d) == 0);
            CHECK(rm_machdesign_notch_sensitivity_neuber(0.004, 0.001, &a, &d) == 0);
            CHECK(rm_machdesign_mode_i_stress_intensity(100e6, 0.001, 1.12, &a, &d) == 0);
            CHECK(rm_machdesign_critical_crack_length(50e6, 100e6, 1.12, &a, &d) == 0);
            CHECK(rm_machdesign_paris_c_to_si(1e-11, 3, &c, &d) == 0);
            CHECK(rm_machdesign_paris_cycles(1e-3, 1e-2, 100e6, 1.12, c, 3, &a, &d) == 0);
            CHECK(rm_machdesign_paris_cycles_with_geometry(1e-3, 1e-2, 100e6, c, 3, NULL, 64, geometry, &b, &d) == 0);
            CHECK(rm_machdesign_paris_cycles_with_geometry(1e-3, 1e-2, 100e6, c, 3, NULL, 64, NULL, &b, &d)
                  == RM_MACHDESIGN_NULL_POINTER);
            CHECK(rm_machdesign_sines_criterion(100e6, 50e6, 0.4, 150e6, &a, &d) == 0);
            CHECK(rm_machdesign_crossland_criterion(100e6, 80e6, 0.5, 150e6, &a, &d) == 0);
            CHECK(rm_machdesign_sines_beta(300e6, &a, &d) == 0);
            CHECK(rm_machdesign_crossland_alpha(200e6, 300e6, &a, &d) == 0);
            CHECK(rm_machdesign_sines_beta(-1, &a, &d) != 0);
            /* joint */
            CHECK(rm_machdesign_curved_beam_stress(100, 20, 4e-4, 0.06, 5.5973e-4, 0.05, 0.07, &o1, &o2, &d) == 0);
            CHECK(rm_machdesign_neutral_radius_rectangle(0.05, 0.02, &a, &d) == 0);
            CHECK(rm_machdesign_neutral_radius_circle(0.05, 0.02, &a, &d) == 0);
            CHECK(rm_machdesign_neutral_radius_trapezoid(0.05, 0.02, 0.03, 0.01, &a, &d) == 0);
            CHECK(rm_machdesign_neutral_radius_t_section(0.05, 0.03, 0.005, 0.006, 0.02, &a, &d) == 0);
            CHECK(rm_machdesign_curved_beam_eccentricity_rectangle(0.05, 0.02, &a, &d) == 0);
            CHECK(rm_machdesign_curved_beam_eccentricity_circle(0.05, 0.02, &a, &d) == 0);
            CHECK(rm_machdesign_interference_fit_pressure(20e-6, 0.025, 0, 0.05, 200e9, 0.3, 200e9, 0.3, &a, &d) == 0);
            CHECK(rm_machdesign_interference_fit_stresses(20e-6, 0.025, 0, 0.05, 200e9, 0.3, 200e9, 0.3,
                                                          &fo, &o1, &o2, &o3, &o4, &d) == 0);
            CHECK(rm_machdesign_interference_fit_capacity(60e6, 0.15, 0.025, 0.04, &a, &b, &d) == 0);
            {
                rm_machdesign_weld w[2] = {{0, 0, 0.1, 0, 0.006}, {0, 0.1, 0.1, 0.1, 0.006}};
                CHECK(rm_machdesign_fillet_weld_group_stress(w, 2, 0, 500, 0, 0, 0, 0,
                                                             &fo, &o1, &o2, &o3, &o4, &o5, &o6, &o7, &o8, &wi, &d) == 0);
                CHECK(rm_machdesign_fillet_weld_group_stress(NULL, 2, 0, 500, 0, 0, 0, 0,
                                                             &fo, &o1, &o2, &o3, &o4, &o5, &o6, &o7, &o8, &wi, &d)
                      == RM_MACHDESIGN_NULL_POINTER);
            }
            CHECK(rm_machdesign_power_screw_raise_torque(5000, 0.023, 0.004, 0.12, 0.2531, 0, 0, &a, &d) == 0);
            CHECK(rm_machdesign_power_screw_lower_torque(5000, 0.023, 0.004, 0.12, 0.2531, 0, 0, &a, &d) == 0);
            CHECK(rm_machdesign_power_screw_efficiency(5000, 0.004, 10.38, &a, &d) == 0);
            CHECK(rm_machdesign_power_screw_self_locking(0.023, 0.004, 0.5, 0.2531, &sl, &d) == 0 && sl == 1);
            CHECK(rm_machdesign_clutch_torque_uniform_wear(2, 0.3, 1000, 0.05, 0.1, &a, &d) == 0);
            CHECK(rm_machdesign_clutch_torque_uniform_pressure(2, 0.3, 1000, 0.05, 0.1, &a, &d) == 0);
            CHECK(rm_machdesign_clutch_torque_uniform_pressure(2, 0.3, 1000, 0.1, 0.05, &a, &d) != 0);
        }
    }
    {
        rm_machdesign_detail ud;
        rm_machdesign_uncertain ur;
        rm_machdesign_measured m[3] = {{600e6, 0}, {400e6, 0}, {0, 0}};
        double vals[3] = {5000, 0.023, 0.004}, sds[3] = {50, 0, 0}, grad[3];
        (void)m;
        CHECK(rm_machdesign_bolt_torque_propagate(vals, sds, NULL, &ur, grad, &ud) == 0);
        CHECK(ur.std_dev >= 0 && ur.warning_kind == RM_MACHDESIGN_WARNING_NONE);
        CHECK(rm_machdesign_bolt_torque_propagate(NULL, sds, NULL, &ur, grad, &ud) == RM_MACHDESIGN_NULL_POINTER);
    }
    puts("smoke ok");
    return 0;
}
