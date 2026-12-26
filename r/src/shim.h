/* The .Call interface of the package ricemathmachdesign over the C library. */
#ifndef RM_R_SHIM_H
#define RM_R_SHIM_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_machdesign.h"

typedef int (*rm_r_plain_fn)(const uint8_t* st, int32_t lead, const uint8_t* key, size_t keylen, const double* x,
                             double* o, int32_t* fl, rm_machdesign_detail* d);
typedef int (*rm_r_unc_fn)(const rm_machdesign_measured* in, rm_machdesign_uncertain* out, rm_machdesign_detail* d);

typedef struct {
    const char* name;
    rm_r_plain_fn plain;
    int nin, nout, nflags;
    rm_r_unc_fn unc;
} rm_r_entry;

/* Written by tools/gen_r.py; ends with a row of zeros. */
extern const rm_r_entry rm_r_table[];
#endif
