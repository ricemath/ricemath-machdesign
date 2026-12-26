/* The portable part of the add-in: it reads XLOPER12 arguments, calls the C library and builds XLOPER12 results.
 * It has no call to Excel, so a test program on any host runs the same code. */
#ifndef MMD_ENGINE_H
#define MMD_ENGINE_H

#include <stddef.h>
#include <stdint.h>

#include "ricemath_machdesign.h"
#include "xl_decl.h"

typedef int32_t (*xl_call_fn)(const uint8_t *settings, const double *in, double *out, rm_machdesign_detail *detail);
typedef int32_t (*xl_propagate_fn)(const double *, const double *, const double *, rm_machdesign_uncertain *, double *,
                                   rm_machdesign_detail *);

typedef struct {
    const char *c_name;
    const char *excel_name;
    int n_in;
    int n_out;
    int optional_settings; /* 1: one more argument, the settings text */
    xl_call_fn call;
} xl_fn;

typedef struct {
    const char *c_name;
    const char *excel_name;
    int n;
    xl_propagate_fn propagate;
} xl_ufn;

extern const xl_fn xl_fns[];
extern const int xl_fn_count;
extern const xl_ufn xl_ufns[];
extern const int xl_ufn_count;

LPXLOPER12 xl_run(const xl_fn *f, LPXLOPER12 *args, int argc);
LPXLOPER12 xl_run_u(const xl_ufn *f, LPXLOPER12 *args, int argc);
LPXLOPER12 xl_settings_yaml(LPXLOPER12 *args, int argc);
LPXLOPER12 xl_settings_from_file(LPXLOPER12 *args, int argc);
LPXLOPER12 xl_settings_from_env(LPXLOPER12 *args, int argc);
LPXLOPER12 xl_settings_from_env_text(LPXLOPER12 *args, int argc);
LPXLOPER12 xl_settings_set_default(LPXLOPER12 *args, int argc);
LPXLOPER12 xl_settings_get(LPXLOPER12 *args, int argc);
LPXLOPER12 xl_settings_describe(LPXLOPER12 *args, int argc);

/* Frees a result that has the bit xlbitDLLFree. */
XLL_EXPORT void xlAutoFree12(LPXLOPER12 p);

/* Registration text of the entries, for the add-in and for tests. */
typedef struct {
    char c_name[96];
    char excel_name[96];
    char type_text[300];
    char args[300];
    char help[300];
    int n_args;
} xl_registration;
int xl_registration_count(void);
int xl_registration_get(int index, xl_registration *out);

/* Value of an XLOPER12 result for tests: a text to UTF-8 and the sizes. */
int xl_text_utf8(const XLOPER12 *x, char *buf, size_t cap);

#endif
