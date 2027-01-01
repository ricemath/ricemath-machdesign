/* MEX gateway of the MATLAB package ricemath.machdesign. One entry point for all functions.
 *
 * ricemath_machdesign_mex(op, ...) -- the .m files of +ricemath/+machdesign/ are the only callers.
 * The table of functions is matlab/generated/table.inc (written by tools/gen_matlab.py).
 */
#include <stdint.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "mex.h"
#include "ricemath_machdesign.h"

#ifdef _WIN32
#define RM_ENVIRON _environ
#else
extern char** environ;
#define RM_ENVIRON environ
#endif

typedef int32_t (*plain_fn)(const void*, const int32_t*, const uint8_t*, size_t, const double*, double*, int32_t*,
                            rm_machdesign_detail*);
typedef int32_t (*u_fn)(const rm_machdesign_measured*, rm_machdesign_uncertain*, rm_machdesign_detail*);
typedef int32_t (*prop_fn)(const double*, const double*, const double*, rm_machdesign_uncertain*, double*,
                           rm_machdesign_detail*);
typedef struct {
    const char* name;
    plain_fn plain;
    u_fn u;
    prop_fn prop;
    int uses_settings;
    const char* lead; /* one letter for each leading argument: e (enum) or k (calibration key) */
    const char* lead_names; /* the names of the leading arguments, separated by a space */
    int n_in, n_out, n_flags;
} entry;
typedef struct {
    const char* arg;
    const char* name;
    int32_t value;
} enum_entry;
typedef struct {
    int32_t code;
    const char* name;
} kind_entry;

#include "../generated/table.inc"

static const entry* find(const char* name) {
    size_t i;
    for (i = 0; i < N_TABLE; i++)
        if (strcmp(TABLE[i].name, name) == 0) return &TABLE[i];
    mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "unknown function: %s", name);
    return NULL;
}

static const char* kind_name(int32_t code) {
    size_t i;
    for (i = 0; i < N_KINDS; i++)
        if (KINDS[i].code == code) return KINDS[i].name;
    return "unknown_error";
}

/* Raise the error of a failed call: identifier ricemath:machdesign:<kind>; the message names the argument. */
static void fail(const char* where, int32_t status, const rm_machdesign_detail* d, size_t index, int has_index) {
    char id[96], msg[512], arg[160], reason[200], at[48];
    int n;
    arg[0] = reason[0] = at[0] = 0;
    if (d->argument && d->argument_len) {
        n = (int)(d->argument_len < sizeof arg - 1 ? d->argument_len : sizeof arg - 1);
        memcpy(arg, d->argument, (size_t)n);
        arg[n] = 0;
    }
    if (d->reason && d->reason_len) {
        n = (int)(d->reason_len < sizeof reason - 1 ? d->reason_len : sizeof reason - 1);
        memcpy(reason, d->reason, (size_t)n);
        reason[n] = 0;
    }
    if (has_index) snprintf(at, sizeof at, " (element %lu)", (unsigned long)(index + 1));
    if (d->line) snprintf(at + strlen(at), sizeof at - strlen(at), " (line %lu)", (unsigned long)d->line);
    snprintf(id, sizeof id, "ricemath:machdesign:%s", kind_name(status));
    snprintf(msg, sizeof msg, "%s: argument %s%s%s%s", where, arg[0] ? arg : "(none)", at, reason[0] ? ": " : "",
             reason);
    mexErrMsgIdAndTxt(id, "%s", msg);
}

static char* text_of(const mxArray* a, const char* what) {
    if (!mxIsChar(a)) mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "%s must be text", what);
    return mxArrayToString(a);
}

static mxArray* string_n(const uint8_t* p, size_t n) {
    char* tmp = (char*)mxMalloc(n + 1);
    mxArray* r;
    if (p && n) memcpy(tmp, p, n);
    tmp[n] = 0;
    r = mxCreateString(tmp);
    mxFree(tmp);
    return r;
}

/* The settings block of the caller as aligned memory. */
static uint8_t* block_of(const mxArray* a) {
    size_t size = rm_machdesign_settings_size(), align = rm_machdesign_settings_align();
    uint8_t* mem;
    if (!mxIsUint8(a) || mxGetNumberOfElements(a) != size)
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "settings must be a settings block (uint8, %lu elements)",
                          (unsigned long)size);
    mem = (uint8_t*)mxMalloc(size + align);
    mem += (align - ((uintptr_t)mem % align)) % align;
    memcpy(mem, mxGetData(a), size);
    return mem;
}

static mxArray* block_out(const uint8_t* mem) {
    size_t size = rm_machdesign_settings_size();
    mxArray* r = mxCreateNumericMatrix(1, size, mxUINT8_CLASS, mxREAL);
    memcpy(mxGetData(r), mem, size);
    return r;
}

static double scalar_of(const mxArray* a) {
    if (!mxIsNumeric(a) || mxGetNumberOfElements(a) != 1) mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "number expected");
    return mxGetScalar(a);
}

/* The aggregate forms keep arrays intact rather than broadcasting each element. */
static const double* vector_of(const mxArray* a) {
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a))
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "input must be a full real double array");
    return mxGetPr(a);
}

static double real_scalar_of(const mxArray* a) {
    vector_of(a);
    return scalar_of(a);
}

static const double* optional_of(const mxArray* a) {
    const double* p = vector_of(a);
    if (mxIsEmpty(a)) return NULL;
    if (mxGetNumberOfElements(a) != 1)
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "optional input must be scalar or empty");
    return p;
}

static uint32_t count_of(const mxArray* a) {
    double v = real_scalar_of(a);
    if (!isfinite(v) || v < 0 || v > UINT32_MAX || floor(v) != v)
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "count must be an integer in uint32 range");
    return (uint32_t)v;
}

static int64_t integer_of(const mxArray* a) {
    int64_t v;
    if (!mxIsInt64(a) || mxIsComplex(a) || mxGetNumberOfElements(a) != 1)
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "fraction requires scalar int64 integers");
    memcpy(&v, mxGetData(a), sizeof v);
    return v;
}

#include "../generated/special.inc"

static void op_call(int nlhs, mxArray* plhs[], int nrhs, const mxArray* prhs[]) {
    const entry* e;
    const uint8_t* block = NULL;
    const uint8_t* key = (const uint8_t*)"";
    char* keytext = NULL;
    int32_t enums[8];
    int ne = 0, i, k = 0;
    size_t n = 1, j, klen = 0;
    const mxArray* lead;
    const mxArray* ins;
    const double* in[16];
    size_t in_n[16];
    double* out[8];
    int32_t flags[8];
    double args[16], res[8];
    mwSize ndim = 2;
    const mwSize* dims0 = NULL;
    mwSize dflt[2] = {1, 1};
    (void)nrhs;
    e = find(text_of(prhs[1], "name"));
    if (e->uses_settings) block = block_of(prhs[2]);
    lead = prhs[3];
    ins = prhs[4];
    if ((int)mxGetNumberOfElements(lead) != (int)strlen(e->lead) || (int)mxGetNumberOfElements(ins) != e->n_in)
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "%s: wrong number of arguments", e->name);
    for (i = 0; e->lead[i]; i++) {
        const mxArray* a = mxGetCell(lead, i);
        if (e->lead[i] == 'k') {
            keytext = text_of(a, "set_key");
            key = (const uint8_t*)keytext;
            klen = strlen(keytext);
        } else if (ne < 8) {
            enums[ne++] = (int32_t)scalar_of(a);
        }
    }
    for (i = 0; i < e->n_in; i++) {
        const mxArray* a = mxGetCell(ins, i);
        if (!mxIsNumeric(a) && !mxIsLogical(a)) mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "%s: input %d must be numeric", e->name, i + 1);
        if (mxIsComplex(a) || !mxIsDouble(a)) mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "%s: input %d must be real double", e->name, i + 1);
        in[i] = mxGetPr(a);
        in_n[i] = mxGetNumberOfElements(a);
        if (in_n[i] != 1) {
            if (n != 1 && in_n[i] != n) mexErrMsgIdAndTxt("ricemath:machdesign:length_mismatch", "%s: the arrays have different sizes", e->name);
            n = in_n[i];
            dims0 = mxGetDimensions(a);
            ndim = mxGetNumberOfDimensions(a);
        }
    }
    if (n == 0 && dims0 == NULL) n = 1;
    if (!dims0) dims0 = dflt;
    if (nlhs > e->n_out) mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "%s: too many outputs", e->name);
    for (k = 0; k < e->n_out; k++) {
        mxArray* o = mxCreateNumericArray(ndim, dims0, mxDOUBLE_CLASS, mxREAL);
        out[k] = mxGetPr(o);
        if (k < (nlhs > 0 ? nlhs : 1)) plhs[k] = o;
        else mxDestroyArray(o), out[k] = NULL;
    }
    for (k = 0; k < e->n_out; k++)
        if (!out[k]) out[k] = res + k; /* an output that the caller did not ask for goes to a scratch place */
    for (j = 0; j < n; j++) {
        rm_machdesign_detail d;
        int32_t status;
        memset(&d, 0, sizeof d);
        for (i = 0; i < e->n_in; i++) args[i] = in_n[i] == 1 ? in[i][0] : in[i][j];
        status = e->plain(block, enums, key, klen, args, res, flags, &d);
        if (status != 0) fail(e->name, status, &d, j, n > 1);
        for (k = 0; k < e->n_out; k++)
            if (out[k] != res + k) out[k][j] = res[k];
    }
}

static void op_unc(int nlhs, mxArray* plhs[], const mxArray* prhs[]) {
    const entry* e = find(text_of(prhs[1], "name"));
    size_t n = (size_t)e->n_in, i;
    const double* v = mxGetPr(prhs[2]);
    const double* s = mxGetPr(prhs[3]);
    rm_machdesign_uncertain r;
    rm_machdesign_detail d;
    int32_t status;
    (void)nlhs;
    memset(&d, 0, sizeof d);
    memset(&r, 0, sizeof r);
    if (!e->u || e->uses_settings || e->n_in == 0)
        mexErrMsgIdAndTxt("ricemath:machdesign:unavailable", "%s: no form with uncertain numbers", e->name);
    if (mxGetNumberOfElements(prhs[2]) != n || mxGetNumberOfElements(prhs[3]) != n)
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "%s: wrong number of inputs", e->name);
    if (mxIsEmpty(prhs[4])) {
        rm_machdesign_measured* m = (rm_machdesign_measured*)mxMalloc(n * sizeof *m);
        for (i = 0; i < n; i++) m[i].value = v[i], m[i].std_dev = s[i];
        status = e->u(m, &r, &d);
        mxFree(m);
    } else {
        double grad[16];
        if (mxGetNumberOfElements(prhs[4]) != n * n)
            mexErrMsgIdAndTxt("ricemath:machdesign:bad_correlation", "%s: argument correlation: must be %lu x %lu", e->name, (unsigned long)n, (unsigned long)n);
        {   /* MATLAB arrays run down the columns; the library reads row by row (the matrix is symmetric, but be exact) */
            double* c = (double*)mxMalloc(n * n * sizeof *c);
            const double* p = mxGetPr(prhs[4]);
            size_t a, b;
            for (a = 0; a < n; a++)
                for (b = 0; b < n; b++) c[a * n + b] = p[b * n + a];
            status = e->prop(v, s, c, &r, grad, &d);
            mxFree(c);
        }
    }
    if (status != 0) fail(e->name, status, &d, 0, 0);
    plhs[0] = mxCreateDoubleScalar(r.value);
    plhs[1] = mxCreateDoubleScalar(r.std_dev);
    plhs[2] = mxCreateDoubleScalar((double)r.warning_kind);
    plhs[3] = string_n(r.warning_input, r.warning_input_len);
}

static void op_info(int nlhs, mxArray* plhs[], int nrhs, const mxArray* prhs[]) {
    size_t i;
    (void)nlhs;
    if (nrhs < 2) {
        plhs[0] = mxCreateCellMatrix(1, N_TABLE);
        for (i = 0; i < N_TABLE; i++) mxSetCell(plhs[0], i, mxCreateString(TABLE[i].name));
        return;
    }
    {
        const entry* e = find(text_of(prhs[1], "name"));
        plhs[0] = mxCreateString(e->lead);
        plhs[1] = mxCreateString(e->lead_names);
        plhs[2] = mxCreateDoubleScalar(e->n_in);
        plhs[3] = mxCreateDoubleScalar(e->n_out);
        plhs[4] = mxCreateDoubleScalar(e->u != NULL);
        plhs[5] = mxCreateDoubleScalar(e->uses_settings);
    }
}

static void op_enum(mxArray* plhs[], const mxArray* prhs[]) {
    char* arg = text_of(prhs[1], "argument");
    char* val = text_of(prhs[2], "value");
    size_t i;
    for (i = 0; i < N_ENUMS; i++)
        if (strcmp(ENUMS[i].arg, arg) == 0 && strcmp(ENUMS[i].name, val) == 0) {
            plhs[0] = mxCreateDoubleScalar(ENUMS[i].value);
            return;
        }
    mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "argument %s: unknown value %s", arg, val);
}

static void op_settings(int nlhs, mxArray* plhs[], int nrhs, const mxArray* prhs[], const char* op) {
    rm_machdesign_detail d;
    int32_t status = 0;
    uint8_t* b;
    (void)nlhs;
    (void)nrhs;
    memset(&d, 0, sizeof d);
    if (strcmp(op, "settings_default") == 0) {
        size_t size = rm_machdesign_settings_size(), align = rm_machdesign_settings_align();
        b = (uint8_t*)mxMalloc(size + align);
        b += (align - ((uintptr_t)b % align)) % align;
        status = rm_machdesign_settings_default(b, &d);
        if (status) fail(op, status, &d, 0, 0);
        plhs[0] = block_out(b);
        return;
    }
    if (strcmp(op, "settings_info_count") == 0) {
        plhs[0] = mxCreateDoubleScalar((double)rm_machdesign_settings_info_count());
        return;
    }
    if (strcmp(op, "settings_info") == 0) {
        rm_machdesign_setting_info in;
        status = rm_machdesign_settings_info((size_t)scalar_of(prhs[1]) - 1, &in, &d);
        if (status) fail(op, status, &d, 0, 0);
        plhs[0] = string_n(in.key, in.key_len);
        plhs[1] = string_n(in.unit, in.unit_len);
        plhs[2] = string_n(in.citation, in.citation_len);
        plhs[3] = string_n(in.locator, in.locator_len);
        plhs[4] = string_n(in.text, in.text_len);
        plhs[5] = mxCreateDoubleScalar(in.exact);
        return;
    }
    b = block_of(prhs[1]);
    if (strcmp(op, "settings_apply_yaml") == 0 || strcmp(op, "settings_apply_env_text") == 0) {
        char* t = text_of(prhs[2], "text");
        size_t applied = 0;
        status = strcmp(op, "settings_apply_yaml") == 0
                     ? rm_machdesign_settings_apply_yaml(b, (const uint8_t*)t, strlen(t), &applied, &d)
                     : rm_machdesign_settings_apply_env_text(b, (const uint8_t*)t, strlen(t), &applied, &d);
        if (status) fail(op, status, &d, 0, 0);
        plhs[0] = block_out(b);
        plhs[1] = mxCreateDoubleScalar((double)applied);
    } else if (strcmp(op, "settings_apply_env_var") == 0) {
        char* nm = text_of(prhs[2], "name");
        char* val = text_of(prhs[3], "value");
        int32_t used = 0;
        status = rm_machdesign_settings_apply_env_var(b, (const uint8_t*)nm, strlen(nm), (const uint8_t*)val, strlen(val), &used, &d);
        if (status) fail(nm, status, &d, 0, 0);
        plhs[0] = block_out(b);
        plhs[1] = mxCreateDoubleScalar(used);
    } else if (strcmp(op, "settings_get") == 0) {
        char* key = text_of(prhs[2], "key");
        rm_machdesign_measured m;
        status = rm_machdesign_settings_get(b, (const uint8_t*)key, strlen(key), &m, &d);
        if (status) fail(key, status, &d, 0, 0);
        plhs[0] = mxCreateDoubleScalar(m.value);
        plhs[1] = mxCreateDoubleScalar(m.std_dev);
    } else if (strcmp(op, "settings_set") == 0) {
        char* key = text_of(prhs[2], "key");
        status = rm_machdesign_settings_set(b, (const uint8_t*)key, strlen(key), scalar_of(prhs[3]), scalar_of(prhs[4]), &d);
        if (status) fail(key, status, &d, 0, 0);
        plhs[0] = block_out(b);
    } else if (strcmp(op, "settings_set_named") == 0) {
        char* key = text_of(prhs[2], "key");
        char* set = text_of(prhs[3], "set_key");
        status = rm_machdesign_settings_set_named(b, (const uint8_t*)key, strlen(key), (const uint8_t*)set, strlen(set), &d);
        if (status) fail(key, status, &d, 0, 0);
        plhs[0] = block_out(b);
    } else if (strcmp(op, "settings_validate") == 0) {
        status = rm_machdesign_settings_validate(b, &d);
        if (status) fail(op, status, &d, 0, 0);
        plhs[0] = mxCreateDoubleScalar(1);
    } else if (strcmp(op, "settings_yaml") == 0) {
        size_t need = 0;
        uint8_t* buf;
        status = rm_machdesign_settings_yaml(b, NULL, 0, &need, &d);
        if (status != 0 && status != RM_MACHDESIGN_BAD_ARGUMENT) fail(op, status, &d, 0, 0);
        memset(&d, 0, sizeof d);
        buf = (uint8_t*)mxMalloc(need + 1);
        status = rm_machdesign_settings_yaml(b, buf, need, &need, &d);
        if (status) fail(op, status, &d, 0, 0);
        plhs[0] = string_n(buf, need);
    } else {
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "unknown operation: %s", op);
    }
}

static void op_environ(mxArray* plhs[]) {
    char** p;
    size_t n = 0, i = 0;
    static const char prefix[] = "RICEMATH_MACHDESIGN_";
    for (p = RM_ENVIRON; p && *p; p++)
        if (strncmp(*p, prefix, sizeof prefix - 1) == 0) n++;
    plhs[0] = mxCreateCellMatrix(n, 2);
    for (p = RM_ENVIRON; p && *p; p++) {
        const char* eq;
        if (strncmp(*p, prefix, sizeof prefix - 1) != 0) continue;
        eq = strchr(*p, '=');
        if (!eq) continue;
        mxSetCell(plhs[0], i, string_n((const uint8_t*)*p, (size_t)(eq - *p)));
        mxSetCell(plhs[0], n + i, mxCreateString(eq + 1));
        i++;
    }
}

void mexFunction(int nlhs, mxArray* plhs[], int nrhs, const mxArray* prhs[]) {
    char* op;
    /* The caller may ask for fewer outputs than an operation makes: work in a local array, then copy. */
    mxArray* local[16];
    int i, keep = nlhs > 0 ? nlhs : 1;
    mxArray** real_plhs = plhs;
    if (nrhs < 1) mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "operation expected");
    op = text_of(prhs[0], "operation");
    if (strcmp(op, "special") == 0 && nrhs < 2)
        mexErrMsgIdAndTxt("ricemath:machdesign:bad_argument", "function name expected");
    for (i = 0; i < 16; i++) local[i] = NULL;
    plhs = local;
    if (strcmp(op, "call") == 0) op_call(nlhs, plhs, nrhs, prhs);
    else if (strcmp(op, "special") == 0) op_special(nlhs, plhs, nrhs, prhs);
    else if (strcmp(op, "unc") == 0) op_unc(nlhs, plhs, prhs);
    else if (strcmp(op, "info") == 0) op_info(nlhs, plhs, nrhs, prhs);
    else if (strcmp(op, "enum") == 0) op_enum(plhs, prhs);
    else if (strcmp(op, "environ") == 0) op_environ(plhs);
    else op_settings(nlhs, plhs, nrhs, prhs, op);
    for (i = 0; i < keep; i++) real_plhs[i] = local[i];
    for (i = keep; i < 16; i++)
        if (local[i]) mxDestroyArray(local[i]);
}
