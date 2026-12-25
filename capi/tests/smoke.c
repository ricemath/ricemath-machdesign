/* C99 smoke test of the C library. Built and run by tools/gate.sh. */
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
    puts("smoke ok");
    return 0;
}
