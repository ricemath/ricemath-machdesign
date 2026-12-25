/* C99 smoke test of the C library. Built and run by tools/gate.sh. */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_machdesign.h"

#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)
#define S(t) ((const uint8_t *)(t)), (sizeof(t) - 1)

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
    }
    puts("smoke ok");
    return 0;
}
