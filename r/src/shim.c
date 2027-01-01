/* Registered .Call wrappers over the C library. No parsing here: the library parses the settings text. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include <stdio.h>
#include "shim.h"

#define MAX_INPUTS 32

/* Result of a call: list(status, argument, reason, line, start, end, value). R code raises the condition. */
static SEXP result(int status, const rm_machdesign_detail* d, SEXP value)
{
    static const char* names[] = {"status", "argument", "reason", "line", "start", "end", "value"};
    SEXP out = PROTECT(allocVector(VECSXP, 7)), nm = PROTECT(allocVector(STRSXP, 7));
    for (int i = 0; i < 7; i++) SET_STRING_ELT(nm, i, mkChar(names[i]));
    setAttrib(out, R_NamesSymbol, nm);
    SET_VECTOR_ELT(out, 0, ScalarInteger(status));
    SET_VECTOR_ELT(out, 1, ScalarString(status && d->argument ? mkCharLen((const char*)d->argument, (int)d->argument_len) : mkChar("")));
    SET_VECTOR_ELT(out, 2, ScalarString(status && d->reason ? mkCharLen((const char*)d->reason, (int)d->reason_len) : mkChar("")));
    SET_VECTOR_ELT(out, 3, ScalarInteger((int)d->line));
    SET_VECTOR_ELT(out, 4, ScalarInteger((int)d->start));
    SET_VECTOR_ELT(out, 5, ScalarInteger((int)d->end));
    SET_VECTOR_ELT(out, 6, value);
    UNPROTECT(2);
    return out;
}

static const rm_r_entry* find(SEXP name)
{
    const char* want = CHAR(STRING_ELT(name, 0));
    for (const rm_r_entry* e = rm_r_table; e->name; e++)
        if (strcmp(e->name, want) == 0) return e;
    error("unknown function %s", want);
    return NULL;
}

/* Length of the recycled inputs: 0 when one is empty, else the longest. */
static R_xlen_t common_length(SEXP list, int count)
{
    R_xlen_t n = 1;
    if (count > MAX_INPUTS) error("too many inputs");
    for (int i = 0; i < count; i++) {
        R_xlen_t k = XLENGTH(VECTOR_ELT(list, i));
        if (k == 0) return 0;
        if (k > n) n = k;
    }
    return n;
}

static const uint8_t* bytes(SEXP raw) { return RAW(raw); }

static SEXP check_settings(SEXP st)
{
    if (TYPEOF(st) != RAWSXP || (size_t)XLENGTH(st) != rm_machdesign_settings_size()) error("settings: wrong object");
    return st;
}

/* rm_r_call(name, settings raw, lead int, key string or NULL, inputs list of double vectors) */
SEXP rm_r_call(SEXP name, SEXP st, SEXP lead, SEXP key, SEXP inputs)
{
    const rm_r_entry* e = find(name);
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    R_xlen_t n = common_length(inputs, e->nin);
    const char* k = key == R_NilValue ? "" : CHAR(STRING_ELT(key, 0));
    int32_t l = lead == R_NilValue ? 0 : asInteger(lead);
    SEXP outs = PROTECT(allocVector(VECSXP, e->nout));
    double* cols[MAX_INPUTS];
    for (int j = 0; j < e->nout; j++) {
        SET_VECTOR_ELT(outs, j, allocVector(REALSXP, n));
        cols[j] = REAL(VECTOR_ELT(outs, j));
    }
    for (R_xlen_t i = 0; i < n; i++) {
        double x[MAX_INPUTS], o[MAX_INPUTS];
        int32_t fl[MAX_INPUTS];
        memset(&d, 0, sizeof d);
        for (int j = 0; j < e->nin; j++) {
            SEXP v = VECTOR_ELT(inputs, j);
            x[j] = REAL(v)[i % XLENGTH(v)];
        }
        int status = e->plain(bytes(check_settings(st)), l, (const uint8_t*)k, strlen(k), x, o, fl, &d);
        if (status != 0) {
            SEXP r = result(status, &d, ScalarInteger((int)(i + 1)));
            UNPROTECT(1);
            return r;
        }
        for (int j = 0; j < e->nout; j++) cols[j][i] = o[j];
    }
    SEXP r = result(0, &d, outs);
    UNPROTECT(1);
    return r;
}

/* rm_r_call_u(name, values list, std_devs list): value, std_dev, warning kind and input of each element. */
SEXP rm_r_call_u(SEXP name, SEXP values, SEXP sds)
{
    const rm_r_entry* e = find(name);
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    if (!e->unc) error("%s has no form with uncertain numbers", e->name);
    R_xlen_t n = common_length(values, e->nin);
    SEXP out = PROTECT(allocVector(VECSXP, 4));
    SET_VECTOR_ELT(out, 0, allocVector(REALSXP, n));
    SET_VECTOR_ELT(out, 1, allocVector(REALSXP, n));
    SET_VECTOR_ELT(out, 2, allocVector(INTSXP, n));
    SET_VECTOR_ELT(out, 3, allocVector(STRSXP, n));
    for (R_xlen_t i = 0; i < n; i++) {
        rm_machdesign_measured in[MAX_INPUTS];
        rm_machdesign_uncertain u;
        for (int j = 0; j < e->nin; j++) {
            SEXP v = VECTOR_ELT(values, j), s = VECTOR_ELT(sds, j);
            in[j].value = REAL(v)[i % XLENGTH(v)];
            in[j].std_dev = REAL(s)[i % XLENGTH(s)];
        }
        int status = e->unc(in, &u, &d);
        if (status != 0) {
            SEXP r = result(status, &d, ScalarInteger((int)(i + 1)));
            UNPROTECT(1);
            return r;
        }
        REAL(VECTOR_ELT(out, 0))[i] = u.value;
        REAL(VECTOR_ELT(out, 1))[i] = u.std_dev;
        INTEGER(VECTOR_ELT(out, 2))[i] = u.warning_kind;
        SET_STRING_ELT(VECTOR_ELT(out, 3), i,
                       u.warning_input ? mkCharLen((const char*)u.warning_input, (int)u.warning_input_len) : mkChar(""));
    }
    SEXP r = result(0, &d, out);
    UNPROTECT(1);
    return r;
}

SEXP rm_r_settings_default(void)
{
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    if (rm_machdesign_settings_align() > 8) error("settings: alignment of the library is more than 8");
    SEXP st = PROTECT(allocVector(RAWSXP, (R_xlen_t)rm_machdesign_settings_size()));
    int status = rm_machdesign_settings_default(RAW(st), &d);
    SEXP r = result(status, &d, st);
    UNPROTECT(1);
    return r;
}

/* rm_r_settings_apply(settings, form 0 yaml / 1 env text / 2 env variable, text raw, value raw or NULL):
   works on a copy; value is list(settings, count). */
SEXP rm_r_settings_apply(SEXP st, SEXP form, SEXP text, SEXP val)
{
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    SEXP copy = PROTECT(duplicate(check_settings(st)));
    size_t applied = 0;
    int32_t used = 0, f = asInteger(form);
    int status;
    if (f == 0) status = rm_machdesign_settings_apply_yaml(RAW(copy), bytes(text), (size_t)XLENGTH(text), &applied, &d);
    else if (f == 1) status = rm_machdesign_settings_apply_env_text(RAW(copy), bytes(text), (size_t)XLENGTH(text), &applied, &d);
    else {
        status = rm_machdesign_settings_apply_env_var(RAW(copy), bytes(text), (size_t)XLENGTH(text), bytes(val),
                                                     (size_t)XLENGTH(val), &used, &d);
        applied = (size_t)used;
    }
    SEXP value = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(value, 0, copy);
    SET_VECTOR_ELT(value, 1, ScalarInteger((int)applied));
    SEXP r = result(status, &d, value);
    UNPROTECT(2);
    return r;
}

SEXP rm_r_settings_yaml(SEXP st)
{
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    size_t needed = 0;
    int status = rm_machdesign_settings_yaml(bytes(check_settings(st)), NULL, 0, &needed, &d);
    SEXP buf = PROTECT(allocVector(RAWSXP, (R_xlen_t)needed));
    if (status == 0) status = rm_machdesign_settings_yaml(bytes(st), RAW(buf), needed, &needed, &d);
    SEXP r = result(status, &d, buf);
    UNPROTECT(1);
    return r;
}

/* rm_r_settings_get(settings, key) -> c(value, std_dev);  rm_r_settings_set(settings, key, value, std_dev) -> copy */
SEXP rm_r_settings_get(SEXP st, SEXP key)
{
    rm_machdesign_detail d;
    rm_machdesign_measured m = {0, 0};
    memset(&d, 0, sizeof d);
    const char* k = CHAR(STRING_ELT(key, 0));
    int status = rm_machdesign_settings_get(bytes(check_settings(st)), (const uint8_t*)k, strlen(k), &m, &d);
    SEXP v = PROTECT(allocVector(REALSXP, 2));
    REAL(v)[0] = m.value;
    REAL(v)[1] = m.std_dev;
    SEXP r = result(status, &d, v);
    UNPROTECT(1);
    return r;
}

SEXP rm_r_settings_set(SEXP st, SEXP key, SEXP value, SEXP sd)
{
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    SEXP copy = PROTECT(duplicate(check_settings(st)));
    const char* k = CHAR(STRING_ELT(key, 0));
    int status = rm_machdesign_settings_set(RAW(copy), (const uint8_t*)k, strlen(k), asReal(value), asReal(sd), &d);
    SEXP r = result(status, &d, copy);
    UNPROTECT(1);
    return r;
}

/* rm_r_settings_check(settings) -> TRUE when valid. */
SEXP rm_r_settings_check(SEXP st)
{
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    int status = rm_machdesign_settings_validate(bytes(check_settings(st)), &d);
    SEXP t = PROTECT(ScalarLogical(1));
    SEXP r = result(status, &d, t);
    UNPROTECT(1);
    return r;
}

/* rm_r_settings_fingerprint(settings) -> the 64 bit fingerprint as 16 hex digits (a double holds 53 bits only). */
SEXP rm_r_settings_fingerprint(SEXP st)
{
    rm_machdesign_detail d;
    char hex[17];
    uint64_t v = 0;
    memset(&d, 0, sizeof d);
    int status = rm_machdesign_settings_fingerprint(bytes(check_settings(st)), &v, &d);
    snprintf(hex, sizeof hex, "%016llx", (unsigned long long)v);
    SEXP s = PROTECT(ScalarString(mkChar(hex)));
    SEXP r = result(status, &d, s);
    UNPROTECT(1);
    return r;
}

/* rm_r_settings_set_fraction(settings, key, num, den) -> copy; num and den are whole numbers below 2^53. */
SEXP rm_r_settings_set_fraction(SEXP st, SEXP key, SEXP num, SEXP den)
{
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    SEXP copy = PROTECT(duplicate(check_settings(st)));
    const char* k = CHAR(STRING_ELT(key, 0));
    int status = rm_machdesign_settings_set_fraction(RAW(copy), (const uint8_t*)k, strlen(k), (int64_t)asReal(num),
                                                     (int64_t)asReal(den), &d);
    SEXP r = result(status, &d, copy);
    UNPROTECT(1);
    return r;
}

/* rm_r_settings_set_named(settings, key, set_key) -> copy */
SEXP rm_r_settings_set_named(SEXP st, SEXP key, SEXP set_key)
{
    rm_machdesign_detail d;
    memset(&d, 0, sizeof d);
    SEXP copy = PROTECT(duplicate(check_settings(st)));
    const char* k = CHAR(STRING_ELT(key, 0));
    const char* n = CHAR(STRING_ELT(set_key, 0));
    int status = rm_machdesign_settings_set_named(RAW(copy), (const uint8_t*)k, strlen(k), (const uint8_t*)n, strlen(n), &d);
    SEXP r = result(status, &d, copy);
    UNPROTECT(1);
    return r;
}

/* rm_r_settings_info(index or NULL): the count, or c(key, unit, citation) of one setting. */
SEXP rm_r_settings_info(SEXP index)
{
    if (index == R_NilValue) return ScalarInteger((int)rm_machdesign_settings_info_count());
    rm_machdesign_detail d;
    rm_machdesign_setting_info info;
    memset(&d, 0, sizeof d);
    memset(&info, 0, sizeof info);
    int status = rm_machdesign_settings_info((size_t)asInteger(index), &info, &d);
    SEXP v = PROTECT(allocVector(STRSXP, 3));
    if (status == 0) {
        SET_STRING_ELT(v, 0, mkCharLen((const char*)info.key, (int)info.key_len));
        SET_STRING_ELT(v, 1, info.unit ? mkCharLen((const char*)info.unit, (int)info.unit_len) : mkChar(""));
        SET_STRING_ELT(v, 2, info.citation ? mkCharLen((const char*)info.citation, (int)info.citation_len) : mkChar(""));
    }
    SEXP r = result(status, &d, v);
    UNPROTECT(1);
    return r;
}

static const R_CallMethodDef methods[] = {
    {"rm_r_call", (DL_FUNC)&rm_r_call, 5},
    {"rm_r_call_u", (DL_FUNC)&rm_r_call_u, 3},
    {"rm_r_settings_default", (DL_FUNC)&rm_r_settings_default, 0},
    {"rm_r_settings_apply", (DL_FUNC)&rm_r_settings_apply, 4},
    {"rm_r_settings_yaml", (DL_FUNC)&rm_r_settings_yaml, 1},
    {"rm_r_settings_get", (DL_FUNC)&rm_r_settings_get, 2},
    {"rm_r_settings_set", (DL_FUNC)&rm_r_settings_set, 4},
    {"rm_r_settings_info", (DL_FUNC)&rm_r_settings_info, 1},
    {"rm_r_settings_check", (DL_FUNC)&rm_r_settings_check, 1},
    {"rm_r_settings_fingerprint", (DL_FUNC)&rm_r_settings_fingerprint, 1},
    {"rm_r_settings_set_fraction", (DL_FUNC)&rm_r_settings_set_fraction, 4},
    {"rm_r_settings_set_named", (DL_FUNC)&rm_r_settings_set_named, 3},
    {NULL, NULL, 0}};

void R_init_ricemathmachdesign(DllInfo* dll)
{
    R_registerRoutines(dll, NULL, methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
