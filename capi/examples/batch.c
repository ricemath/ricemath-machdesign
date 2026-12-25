/* Complete example: a settings block from .yml text, a batch call and a status check.
   Built and run by tools/gate.sh; the output is compared with capi/examples/batch.expected. */
#include <stdio.h>
#include "ricemath_machdesign.h"

int main(void)
{
    static const char yml[] = "machdesign:\n  constants.speed_of_light: 3e8\n";
    uint8_t block[512] __attribute__((aligned(16)));
    rm_machdesign_detail d;
    size_t applied = 0, bad_index = 0, i;
    int32_t bad_status = 0, st;
    double sut[4] = {600e6, 1000e6, -1.0, 2000e6};
    double se[4] = {0, 0, 0, 0};
    double short_out[3] = {0, 0, 0};

    if (rm_machdesign_settings_size() > sizeof block) return 1;
    st = rm_machdesign_settings_default(block, &d);
    if (st != RM_MACHDESIGN_OK) return 1;
    st = rm_machdesign_settings_apply_yaml(block, (const uint8_t *)yml, sizeof yml - 1, &applied, &d);
    printf("apply_yaml status %d, %zu setting(s)\n", st, applied);

    st = rm_machdesign_endurance_limit_estimate_batch(block, sut, 4, se, 4, &bad_index, &bad_status, &d);
    printf("batch status %d, first bad index %zu, its status %d\n", st, bad_index, bad_status);
    for (i = 0; i < 4; i++) {
        if (se[i] != se[i]) printf("se[%zu] = invalid\n", i);
        else printf("se[%zu] = %.1f MPa\n", i, se[i] / 1e6);
    }

    st = rm_machdesign_endurance_limit_estimate_batch(block, sut, 4, short_out, 3, NULL, NULL, &d);
    printf("length error status %d (argument %.*s), output unchanged: %s\n", st, (int)d.argument_len,
           (const char *)d.argument, short_out[0] == 0 ? "yes" : "no");
    return 0;
}
