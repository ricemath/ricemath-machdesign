/* The portable part of the add-in (see engine.h). All numbers come from the C library; this file only reads and
 * writes XLOPER12 values, maps status codes to Excel errors and keeps the default settings of the add-in. */
#include "engine.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#include <wchar.h>
#else
extern char **environ;
#endif

#define SMAX 8192
#define NMAX 32
#define OMAX 16
#define ENV_PREFIX "RICEMATH_MACHDESIGN_"

typedef struct {
    _Alignas(16) uint8_t b[SMAX];
} block;

static block g_default;
static int g_ready;

/* ---- Results ---------------------------------------------------------------------------------------- */

static LPXLOPER12 fresh(uint32_t type) {
    LPXLOPER12 r = calloc(1, sizeof(XLOPER12));
    if (r) r->xltype = type | xlbitDLLFree;
    return r;
}

static LPXLOPER12 error(int code) {
    LPXLOPER12 r = fresh(xltypeErr);
    if (r) r->val.err = code;
    return r;
}

static void set_num(XLOPER12 *x, double v) {
    if (isfinite(v)) {
        x->xltype = xltypeNum;
        x->val.num = v;
    } else {
        x->xltype = xltypeErr;
        x->val.err = xlerrNum;
    }
}

static void set_text(XLOPER12 *x, const char *s, size_t n) {
    XCHAR *w = malloc((n + 1) * sizeof(XCHAR) + sizeof(XCHAR));
    size_t k = 0, i = 0;
    if (!w) {
        x->xltype = xltypeErr;
        x->val.err = xlerrValue;
        return;
    }
    while (i < n && k < 32767) {
        unsigned char c = (unsigned char)s[i];
        uint32_t cp;
        int more;
        if (c < 0x80) { cp = c; more = 0; }
        else if ((c & 0xE0) == 0xC0) { cp = c & 0x1F; more = 1; }
        else if ((c & 0xF0) == 0xE0) { cp = c & 0x0F; more = 2; }
        else { cp = c & 0x07; more = 3; }
        i++;
        while (more-- > 0 && i < n) cp = (cp << 6) | ((unsigned char)s[i++] & 0x3F);
        if (cp >= 0x10000) {
            cp -= 0x10000;
            w[1 + k++] = (XCHAR)(0xD800 + (cp >> 10));
            w[1 + k++] = (XCHAR)(0xDC00 + (cp & 0x3FF));
        } else {
            w[1 + k++] = (XCHAR)cp;
        }
    }
    w[0] = (XCHAR)k;
    x->xltype = xltypeStr;
    x->val.str = w;
}

static LPXLOPER12 text_result(const char *s, size_t n) {
    LPXLOPER12 r = fresh(0);
    if (!r) return NULL;
    set_text(r, s, n);
    return r;
}

static LPXLOPER12 grid(int rows, int cols) {
    LPXLOPER12 r = fresh(xltypeMulti);
    if (!r) return NULL;
    r->val.array.lparray = calloc((size_t)rows * (size_t)cols, sizeof(XLOPER12));
    if (!r->val.array.lparray) {
        free(r);
        return NULL;
    }
    r->val.array.rows = rows;
    r->val.array.columns = cols;
    return r;
}

static void free_deep(XLOPER12 *p, int top) {
    uint32_t t = p->xltype & XLTYPE_MASK;
    if (t == xltypeStr) {
        free(p->val.str);
    } else if (t == xltypeMulti) {
        int n = p->val.array.rows * p->val.array.columns;
        for (int i = 0; i < n; i++) free_deep(&p->val.array.lparray[i], 0);
        free(p->val.array.lparray);
    }
    if (top) free(p);
}

void xlAutoFree12(LPXLOPER12 p) {
    if (p && (p->xltype & xlbitDLLFree)) free_deep(p, 1);
}

int xl_text_utf8(const XLOPER12 *x, char *buf, size_t cap) {
    size_t n = 0;
    if ((x->xltype & XLTYPE_MASK) != xltypeStr || cap == 0) return -1;
    for (size_t i = 0; i < x->val.str[0]; i++) {
        uint32_t cp = x->val.str[1 + i];
        if (cp >= 0xD800 && cp < 0xDC00 && i + 1 < x->val.str[0]) cp = 0x10000 + ((cp - 0xD800) << 10) + (x->val.str[1 + ++i] - 0xDC00);
        char tmp[4];
        int k = 0;
        if (cp < 0x80) tmp[k++] = (char)cp;
        else if (cp < 0x800) { tmp[k++] = (char)(0xC0 | (cp >> 6)); tmp[k++] = (char)(0x80 | (cp & 0x3F)); }
        else if (cp < 0x10000) { tmp[k++] = (char)(0xE0 | (cp >> 12)); tmp[k++] = (char)(0x80 | ((cp >> 6) & 0x3F)); tmp[k++] = (char)(0x80 | (cp & 0x3F)); }
        else { tmp[k++] = (char)(0xF0 | (cp >> 18)); tmp[k++] = (char)(0x80 | ((cp >> 12) & 0x3F)); tmp[k++] = (char)(0x80 | ((cp >> 6) & 0x3F)); tmp[k++] = (char)(0x80 | (cp & 0x3F)); }
        if (n + (size_t)k + 1 > cap) return -1;
        memcpy(buf + n, tmp, (size_t)k);
        n += (size_t)k;
    }
    buf[n] = 0;
    return (int)n;
}

/* ---- Arguments -------------------------------------------------------------------------------------- */

static int is_absent(const XLOPER12 *a) {
    return !a || (a->xltype & XLTYPE_MASK) == xltypeMissing || (a->xltype & XLTYPE_MASK) == xltypeNil;
}

static int arg_double(const XLOPER12 *a, double *out) {
    if (!a) return 0;
    switch (a->xltype & XLTYPE_MASK) {
    case xltypeNum: *out = a->val.num; return 1;
    case xltypeInt: *out = (double)a->val.w; return 1;
    default: return 0;
    }
}

/* Text of an argument as UTF-8 in a new block (caller frees); NULL when the argument is not a text. */
static char *arg_utf8(const XLOPER12 *a, size_t *len) {
    if (!a || (a->xltype & XLTYPE_MASK) != xltypeStr) return NULL;
    size_t cap = (size_t)a->val.str[0] * 3 + 8;
    char *buf = malloc(cap);
    if (!buf) return NULL;
    int n = xl_text_utf8(a, buf, cap);
    if (n < 0) {
        free(buf);
        return NULL;
    }
    *len = (size_t)n;
    return buf;
}

static int map_status(int32_t status) {
    switch (status) {
    case RM_MACHDESIGN_OUT_OF_RANGE:
    case RM_MACHDESIGN_NOT_FINITE:
    case RM_MACHDESIGN_BAD_STD_DEV: return xlerrNum;
    case RM_MACHDESIGN_UNAVAILABLE: return xlerrNA;
    default: return xlerrValue;
    }
}

/* ---- Settings --------------------------------------------------------------------------------------- */

static int32_t init_default(void) {
    rm_machdesign_detail d;
    if (g_ready) return 0;
    if (rm_machdesign_settings_size() > SMAX || rm_machdesign_settings_align() > 16) return RM_MACHDESIGN_INTERNAL;
    int32_t s = rm_machdesign_settings_default(g_default.b, &d);
    if (s == 0) g_ready = 1;
    return s;
}

/* A copy of the default settings with the YAML text of the argument applied. */
static int32_t settings_from_arg(const XLOPER12 *a, block *out) {
    rm_machdesign_detail d;
    int32_t s = init_default();
    if (s) return s;
    *out = g_default;
    if (is_absent(a)) return 0;
    size_t n = 0;
    char *t = arg_utf8(a, &n);
    if (!t) return RM_MACHDESIGN_BAD_ARGUMENT;
    if (n > 0) {
        size_t applied = 0;
        s = rm_machdesign_settings_apply_yaml(out->b, (const uint8_t *)t, n, &applied, &d);
    }
    free(t);
    return s;
}

/* ---- Functions -------------------------------------------------------------------------------------- */

LPXLOPER12 xl_run(const xl_fn *f, LPXLOPER12 *args, int argc) {
    double in[NMAX], out[OMAX] = {0};
    rm_machdesign_detail d;
    block b;
    const uint8_t *sp = NULL;
    if (f->n_in > NMAX || f->n_out > OMAX || argc < f->n_in) return error(xlerrValue);
    for (int i = 0; i < f->n_in; i++) {
        if (!arg_double(args[i], &in[i])) return error(xlerrValue);
    }
    if (f->optional_settings) {
        int32_t s = settings_from_arg(argc > f->n_in ? args[f->n_in] : NULL, &b);
        if (s) return error(map_status(s));
        sp = b.b;
    }
    int32_t status = f->call(sp, in, out, &d);
    if (status) return error(map_status(status));
    if (f->n_out == 1) {
        LPXLOPER12 r = fresh(0);
        if (r) set_num(r, out[0]);
        return r;
    }
    LPXLOPER12 r = grid(1, f->n_out);
    if (!r) return NULL;
    for (int i = 0; i < f->n_out; i++) set_num(&r->val.array.lparray[i], out[i]);
    return r;
}

/* Read n numbers from a range or a single cell. */
static int read_range(const XLOPER12 *a, int n, double *out) {
    if (!a) return 0;
    uint32_t t = a->xltype & XLTYPE_MASK;
    if (t == xltypeMulti) {
        if (a->val.array.rows * a->val.array.columns != n) return 0;
        for (int i = 0; i < n; i++) {
            if (!arg_double(&a->val.array.lparray[i], &out[i])) return 0;
        }
        return 1;
    }
    return n == 1 && arg_double(a, &out[0]);
}

LPXLOPER12 xl_run_u(const xl_ufn *f, LPXLOPER12 *args, int argc) {
    double values[NMAX], devs[NMAX], corr[NMAX * NMAX], grad[NMAX];
    rm_machdesign_detail d;
    rm_machdesign_uncertain u;
    int n = f->n;
    if (n > NMAX || argc < 2) return error(xlerrValue);
    if (!read_range(args[0], n, values) || !read_range(args[1], n, devs)) return error(xlerrValue);
    const double *c = NULL;
    if (argc > 2 && !is_absent(args[2])) {
        if (!read_range(args[2], n * n, corr)) return error(xlerrValue);
        c = corr;
    }
    int32_t status = f->propagate(values, devs, c, &u, grad, &d);
    if (status) return error(map_status(status));
    LPXLOPER12 r = grid(1, 3);
    if (!r) return NULL;
    set_num(&r->val.array.lparray[0], u.value);
    set_num(&r->val.array.lparray[1], u.std_dev);
    char w[160] = "";
    if (u.warning_kind == RM_MACHDESIGN_WARNING_NEAR_LIMIT || u.warning_kind == RM_MACHDESIGN_WARNING_OUTSIDE_CALIBRATION) {
        size_t k = (size_t)snprintf(w, sizeof w, "%s", u.warning_kind == RM_MACHDESIGN_WARNING_NEAR_LIMIT ? "near_limit" : "outside_calibration");
        if (u.warning_input && u.warning_input_len > 0 && k + u.warning_input_len + 3 < sizeof w) {
            k += (size_t)snprintf(w + k, sizeof w - k, ": %.*s", (int)u.warning_input_len, (const char *)u.warning_input);
        }
    }
    set_text(&r->val.array.lparray[2], w, strlen(w));
    return r;
}

/* ---- Settings calls --------------------------------------------------------------------------------- */

static LPXLOPER12 yaml_result(const block *b) {
    rm_machdesign_detail d;
    size_t need = 0;
    (void)rm_machdesign_settings_yaml(b->b, NULL, 0, &need, &d);
    char *buf = malloc(need + 1);
    if (!buf) return NULL;
    int32_t s = rm_machdesign_settings_yaml(b->b, (uint8_t *)buf, need, &need, &d);
    LPXLOPER12 r = s ? error(xlerrValue) : text_result(buf, need);
    free(buf);
    return r;
}

LPXLOPER12 xl_settings_yaml(LPXLOPER12 *args, int argc) {
    block b;
    int32_t s = settings_from_arg(argc > 0 ? args[0] : NULL, &b);
    return s ? error(map_status(s)) : yaml_result(&b);
}

static FILE *open_file(const XLOPER12 *path) {
#ifdef _WIN32
    wchar_t w[1024];
    size_t n = path->val.str[0];
    if (n >= 1024) return NULL;
    for (size_t i = 0; i < n; i++) w[i] = path->val.str[1 + i];
    w[n] = 0;
    return _wfopen(w, L"rb");
#else
    size_t n = 0;
    char *p = arg_utf8(path, &n);
    FILE *f = p ? fopen(p, "rb") : NULL;
    free(p);
    return f;
#endif
}

LPXLOPER12 xl_settings_from_file(LPXLOPER12 *args, int argc) {
    block b;
    rm_machdesign_detail d;
    if (argc < 1 || !args[0] || (args[0]->xltype & XLTYPE_MASK) != xltypeStr) return error(xlerrValue);
    int32_t s = settings_from_arg(argc > 1 ? args[1] : NULL, &b);
    if (s) return error(map_status(s));
    FILE *f = open_file(args[0]);
    if (!f) return error(xlerrValue);
    size_t cap = 1 << 20, n = 0;
    char *buf = malloc(cap);
    if (!buf) {
        fclose(f);
        return NULL;
    }
    n = fread(buf, 1, cap, f);
    int too_big = !feof(f);
    fclose(f);
    size_t applied = 0;
    s = too_big ? RM_MACHDESIGN_BAD_ARGUMENT : rm_machdesign_settings_apply_yaml(b.b, (const uint8_t *)buf, n, &applied, &d);
    free(buf);
    return s ? error(map_status(s)) : yaml_result(&b);
}

LPXLOPER12 xl_settings_from_env(LPXLOPER12 *args, int argc) {
    block b;
    rm_machdesign_detail d;
    int32_t s = settings_from_arg(argc > 0 ? args[0] : NULL, &b);
    if (s) return error(map_status(s));
    for (char **e = environ; e && *e; e++) {
        const char *eq = strchr(*e, '=');
        if (!eq || strncmp(*e, ENV_PREFIX, strlen(ENV_PREFIX)) != 0) continue;
        int32_t used = 0;
        s = rm_machdesign_settings_apply_env_var(b.b, (const uint8_t *)*e, (size_t)(eq - *e), (const uint8_t *)(eq + 1), strlen(eq + 1), &used, &d);
        if (s) return error(map_status(s));
    }
    return yaml_result(&b);
}

LPXLOPER12 xl_settings_from_env_text(LPXLOPER12 *args, int argc) {
    block b;
    rm_machdesign_detail d;
    size_t n = 0, applied = 0;
    if (argc < 1) return error(xlerrValue);
    int32_t s = settings_from_arg(argc > 1 ? args[1] : NULL, &b);
    if (s) return error(map_status(s));
    char *t = arg_utf8(args[0], &n);
    if (!t) return error(xlerrValue);
    s = rm_machdesign_settings_apply_env_text(b.b, (const uint8_t *)t, n, &applied, &d);
    free(t);
    return s ? error(map_status(s)) : yaml_result(&b);
}

LPXLOPER12 xl_settings_set_default(LPXLOPER12 *args, int argc) {
    block b;
    rm_machdesign_detail d;
    int32_t s = rm_machdesign_settings_default(b.b, &d);
    if (s) return error(map_status(s));
    if (argc > 0 && !is_absent(args[0])) {
        size_t n = 0, applied = 0;
        char *t = arg_utf8(args[0], &n);
        if (!t) return error(xlerrValue);
        s = n ? rm_machdesign_settings_apply_yaml(b.b, (const uint8_t *)t, n, &applied, &d) : 0;
        free(t);
        if (s) return error(map_status(s));
    }
    g_default = b;
    g_ready = 1;
    return yaml_result(&b);
}

LPXLOPER12 xl_settings_get(LPXLOPER12 *args, int argc) {
    block b;
    rm_machdesign_detail d;
    rm_machdesign_measured m;
    size_t n = 0;
    if (argc < 1) return error(xlerrValue);
    int32_t s = settings_from_arg(argc > 1 ? args[1] : NULL, &b);
    if (s) return error(map_status(s));
    char *k = arg_utf8(args[0], &n);
    if (!k) return error(xlerrValue);
    s = rm_machdesign_settings_get(b.b, (const uint8_t *)k, n, &m, &d);
    free(k);
    if (s) return error(map_status(s));
    LPXLOPER12 r = grid(1, 2);
    if (!r) return NULL;
    set_num(&r->val.array.lparray[0], m.value);
    set_num(&r->val.array.lparray[1], m.std_dev);
    return r;
}

LPXLOPER12 xl_settings_describe(LPXLOPER12 *args, int argc) {
    rm_machdesign_detail d;
    (void)args;
    (void)argc;
    int32_t s = init_default();
    if (s) return error(map_status(s));
    int rows = (int)rm_machdesign_settings_info_count();
    LPXLOPER12 r = grid(rows > 0 ? rows : 1, 6);
    if (!r) return NULL;
    for (int i = 0; i < rows; i++) {
        rm_machdesign_setting_info info;
        rm_machdesign_measured m = {0, 0};
        XLOPER12 *row = &r->val.array.lparray[i * 6];
        if (rm_machdesign_settings_info((size_t)i, &info, &d) != 0) {
            for (int c = 0; c < 6; c++) { row[c].xltype = xltypeErr; row[c].val.err = xlerrValue; }
            continue;
        }
        (void)rm_machdesign_settings_get(g_default.b, info.key, info.key_len, &m, &d);
        set_text(&row[0], (const char *)info.key, info.key_len);
        set_num(&row[1], m.value);
        set_num(&row[2], m.std_dev);
        set_text(&row[3], (const char *)info.unit, info.unit_len);
        set_text(&row[4], (const char *)info.citation, info.citation_len);
        set_text(&row[5], (const char *)info.locator, info.locator_len);
    }
    return r;
}

/* ---- Registration text ------------------------------------------------------------------------------ */

typedef struct {
    const char *proc, *excel, *args, *help;
    int n;
} reg_row;

static const reg_row REGS[] = {
#define RM_UDF(c, x, n, req, a, h) {"mmd_" #c, x, a, h, n},
#define RM_SET(c, x, n, req, a, h) {"mmd_" #c, x, a, h, n},
#include "udf_list.h"
#undef RM_UDF
#undef RM_SET
#define RM_UDF_U(c, x, n, a, h) {"mmd_" #c "_u", x, "values,std_devs,correlation", h, 3},
#include "udf_u_list.h"
#undef RM_UDF_U
};

int xl_registration_count(void) { return (int)(sizeof REGS / sizeof REGS[0]); }

int xl_registration_get(int index, xl_registration *out) {
    if (index < 0 || index >= xl_registration_count()) return 0;
    const reg_row *r = &REGS[index];
    snprintf(out->c_name, sizeof out->c_name, "%s", r->proc);
    snprintf(out->excel_name, sizeof out->excel_name, "%s", r->excel);
    snprintf(out->args, sizeof out->args, "%s", r->args);
    snprintf(out->help, sizeof out->help, "%s", r->help);
    out->n_args = r->n;
    out->type_text[0] = 'Q';
    for (int i = 0; i < r->n; i++) out->type_text[1 + i] = 'Q';
    out->type_text[1 + r->n] = 0;
    return 1;
}
