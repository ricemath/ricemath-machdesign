/* Host test of the add-in: it runs the same engine and the same generated entries that Excel calls, with XLOPER12
 * values that this program builds. Usage: host <work folder for the temporary file>
 * It reads the tsv files of tests/data and spec/config_cases.tsv in place (run it from the repository root). */
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../src/engine.h"

extern LPXLOPER12 mmd_von_mises_stress(LPXLOPER12, LPXLOPER12, LPXLOPER12, LPXLOPER12, LPXLOPER12, LPXLOPER12);

static int failures, checks;
#define CHECK(cond, ...) \
    do { \
        checks++; \
        if (!(cond)) { \
            failures++; \
            fprintf(stderr, "FAIL %s:%d ", __FILE__, __LINE__); \
            fprintf(stderr, __VA_ARGS__); \
            fputc('\n', stderr); \
        } \
    } while (0)

/* ---- Builders --------------------------------------------------------------------------------------- */

typedef struct {
    XLOPER12 x;
    XCHAR buf[65536];
} text_arg;

static void num(XLOPER12 *x, double v) {
    memset(x, 0, sizeof *x);
    x->xltype = xltypeNum;
    x->val.num = v;
}

static void text(text_arg *t, const char *s) {
    size_t n = strlen(s);
    memset(&t->x, 0, sizeof t->x);
    for (size_t i = 0; i < n; i++) t->buf[1 + i] = (unsigned char)s[i];
    t->buf[0] = (XCHAR)n;
    t->x.xltype = xltypeStr;
    t->x.val.str = t->buf;
}

static int is_err(const XLOPER12 *r, int code) {
    return r && (r->xltype & XLTYPE_MASK) == xltypeErr && r->val.err == code;
}

static int is_num(const XLOPER12 *r) { return r && (r->xltype & XLTYPE_MASK) == xltypeNum; }

static const xl_fn *find(const char *name) {
    for (int i = 0; i < xl_fn_count; i++) {
        if (strcmp(xl_fns[i].c_name, name) == 0) return &xl_fns[i];
    }
    return NULL;
}

static const xl_ufn *find_u(const char *name) {
    for (int i = 0; i < xl_ufn_count; i++) {
        if (strcmp(xl_ufns[i].c_name, name) == 0) return &xl_ufns[i];
    }
    return NULL;
}

static uint64_t bits(double d) {
    uint64_t u;
    memcpy(&u, &d, 8);
    return u;
}

static int close_to(double got, double want) {
    if (want == 0.0) return fabs(got) <= 1e-12;
    return fabs(got - want) <= 1e-9 * fabs(want);
}

/* Same names as the Python replay test: a fixture id without its number, and the function it checks. */
static const char *const ALIASES[][2] = {
    {"shaft_goodman", "shaft_diameter_de_goodman"}, {"shaft_elliptic", "shaft_diameter_de_elliptic"},
    {"shaft_safety_goodman", "shaft_safety_factor_de_goodman"}, {"shaft_safety_elliptic", "shaft_safety_factor_de_elliptic"},
    {"gear_bending", "gear_tooth_bending_stress"}, {"gear_contact", "gear_tooth_contact_stress"},
    {"elastic", "elastic_coefficient"}, {"bearing_life", "bearing_l10_life"}, {"bearing_hours", "bearing_l10_hours"},
    {"bearing_load", "bearing_equivalent_radial_load"}, {"spring_rate", "helical_spring_rate"},
    {"spring_stress", "helical_spring_stress"}, {"spring_stress_k", "helical_spring_stress_k"},
    {"spring_direct_shear_factor", "helical_spring_direct_shear_factor"}, {"intensity", "mode_i_stress_intensity"},
    {"critical", "critical_crack_length"}, {"neuber", "notch_sensitivity_neuber"}, {"peterson", "notch_sensitivity_peterson"},
    {"notch_factor", "fatigue_notch_factor"}, {"c_si", "paris_c_to_si"}, {"sines", "sines_criterion"},
    {"crossland", "crossland_criterion"}, {"rect_rn", "neutral_radius_rectangle"}, {"circle_rn", "neutral_radius_circle"},
    {"trap_rn", "neutral_radius_trapezoid"}, {"t_rn", "neutral_radius_t_section"}, {"rect_e", "curved_beam_eccentricity_rectangle"},
    {"circle_e", "curved_beam_eccentricity_circle"}, {"screw_raise", "power_screw_raise_torque"},
    {"screw_lower", "power_screw_lower_torque"}, {"screw_eff", "power_screw_efficiency"}, {"fit_p", "interference_fit_pressure"},
    {"clutch_wear", "clutch_torque_uniform_wear"}, {"clutch_pressure", "clutch_torque_uniform_pressure"},
};

static const char *const DATA[] = {"stress", "fatigue", "mach_cbs", "mach_drive", "mach_fracture", "mach_joint"};

/* ---- Reference rows --------------------------------------------------------------------------------- */

static int parse_list(char *s, double *out, int cap) {
    int n = 0;
    for (char *tok = strtok(s, ","); tok; tok = strtok(NULL, ",")) {
        char *end;
        if (n >= cap) return -1;
        out[n] = strtod(tok, &end);
        if (*end) return -1;
        n++;
    }
    return n;
}

static void replay_rows(int *rows_out, int *u_rows_out) {
    int rows = 0, urows = 0;
    for (size_t f = 0; f < sizeof DATA / sizeof DATA[0]; f++) {
        char path[128], line[8192];
        snprintf(path, sizeof path, "tests/data/%s.tsv", DATA[f]);
        FILE *fp = fopen(path, "r");
        CHECK(fp != NULL, "cannot open %s", path);
        if (!fp) continue;
        while (fgets(line, sizeof line, fp)) {
            char *cols[5] = {0};
            int nc = 0;
            for (char *p = strtok(line, "\t\n"); p && nc < 5; p = strtok(NULL, "\t\n")) cols[nc++] = p;
            if (nc < 3 || strchr(cols[2], ',')) continue;
            char name[96];
            snprintf(name, sizeof name, "%s", cols[0]);
            size_t len = strlen(name);
            while (len > 0 && name[len - 1] >= '0' && name[len - 1] <= '9') name[--len] = 0;
            for (size_t a = 0; a < sizeof ALIASES / sizeof ALIASES[0]; a++) {
                if (strcmp(name, ALIASES[a][0]) == 0) {
                    snprintf(name, sizeof name, "%s", ALIASES[a][1]);
                    break;
                }
            }
            const xl_fn *fn = find(name);
            double in[32], want = strtod(cols[2], NULL);
            char inputs[4096];
            snprintf(inputs, sizeof inputs, "%s", cols[1]);
            if (!fn || fn->n_out != 1 || parse_list(inputs, in, 32) != fn->n_in || !isfinite(want)) continue;
            XLOPER12 args[32];
            LPXLOPER12 ptr[32];
            for (int i = 0; i < fn->n_in; i++) {
                num(&args[i], in[i]);
                ptr[i] = &args[i];
            }
            LPXLOPER12 r = xl_run(fn, ptr, fn->n_in);
            CHECK(is_num(r), "%s: no number", cols[0]);
            if (is_num(r)) {
                CHECK(close_to(r->val.num, want), "%s: %.17g vs %.17g", cols[0], r->val.num, want);
                double raw[16] = {0};
                rm_machdesign_detail d;
                if (!fn->optional_settings) CHECK(fn->call(NULL, in, raw, &d) == 0 && bits(raw[0]) == bits(r->val.num), "%s: bits", cols[0]);
                rows++;
                const xl_ufn *uf = find_u(name);
                if (uf) {
                    XLOPER12 vals, devs, zero[32];
                    XLOPER12 vcells[32], dcells[32];
                    for (int i = 0; i < fn->n_in; i++) {
                        num(&vcells[i], in[i]);
                        num(&dcells[i], 0.0);
                    }
                    (void)zero;
                    memset(&vals, 0, sizeof vals);
                    memset(&devs, 0, sizeof devs);
                    vals.xltype = devs.xltype = xltypeMulti;
                    vals.val.array.lparray = vcells;
                    devs.val.array.lparray = dcells;
                    vals.val.array.rows = devs.val.array.rows = 1;
                    vals.val.array.columns = devs.val.array.columns = fn->n_in;
                    LPXLOPER12 ua[2] = {&vals, &devs};
                    LPXLOPER12 u = xl_run_u(uf, ua, 2);
                    int good = u && (u->xltype & XLTYPE_MASK) == xltypeMulti && u->val.array.columns == 3;
                    CHECK(good, "%s: uncertain form", name);
                    if (good) {
                        CHECK(bits(u->val.array.lparray[0].val.num) == bits(r->val.num), "%s: uncertain value bits", cols[0]);
                        CHECK(u->val.array.lparray[1].val.num == 0.0, "%s: exact input gives std 0", cols[0]);
                        urows++;
                    }
                    xlAutoFree12(u);
                }
            }
            xlAutoFree12(r);
        }
        fclose(fp);
    }
    *rows_out = rows;
    *u_rows_out = urows;
}

/* ---- Invalid input ---------------------------------------------------------------------------------- */

static void invalid_inputs(void) {
    for (int i = 0; i < xl_fn_count; i++) {
        const xl_fn *f = &xl_fns[i];
        XLOPER12 args[33];
        LPXLOPER12 ptr[33];
        text_arg t;
        text(&t, "x");
        for (int k = 0; k < f->n_in; k++) {
            num(&args[k], NAN);
            ptr[k] = &args[k];
        }
        LPXLOPER12 r = xl_run(f, ptr, f->n_in);
        CHECK(is_err(r, xlerrNum) || is_err(r, xlerrValue), "%s: NaN input gives an error", f->c_name);
        xlAutoFree12(r);
        ptr[0] = &t.x;
        if (f->n_in > 0) {
            r = xl_run(f, ptr, f->n_in);
            CHECK(is_err(r, xlerrValue), "%s: text input gives #VALUE!", f->c_name);
            xlAutoFree12(r);
        }
        r = xl_run(f, ptr, f->n_in > 0 ? f->n_in - 1 : 0);
        CHECK(f->n_in == 0 || is_err(r, xlerrValue), "%s: missing input gives #VALUE!", f->c_name);
        xlAutoFree12(r);
    }
    for (int i = 0; i < xl_ufn_count; i++) {
        const xl_ufn *f = &xl_ufns[i];
        XLOPER12 vals, devs, cells[64], dcells[64];
        for (int k = 0; k < f->n; k++) {
            num(&cells[k], NAN);
            num(&dcells[k], 0.0);
        }
        memset(&vals, 0, sizeof vals);
        memset(&devs, 0, sizeof devs);
        vals.xltype = devs.xltype = xltypeMulti;
        vals.val.array.lparray = cells;
        devs.val.array.lparray = dcells;
        vals.val.array.rows = devs.val.array.rows = 1;
        vals.val.array.columns = devs.val.array.columns = f->n;
        LPXLOPER12 a[2] = {&vals, &devs};
        LPXLOPER12 r = xl_run_u(f, a, 2);
        CHECK(is_err(r, xlerrNum) || is_err(r, xlerrValue), "%s_u: NaN input gives an error", f->c_name);
        xlAutoFree12(r);
        text_arg t;
        text(&t, "x");
        a[0] = &t.x;
        r = xl_run_u(f, a, 2);
        CHECK(is_err(r, xlerrValue), "%s_u: text input gives #VALUE!", f->c_name);
        xlAutoFree12(r);
    }
}

/* ---- Uncertain numbers ------------------------------------------------------------------------------ */

static void uncertain_cases(void) {
    const xl_ufn *u = find_u("bolt_torque");
    CHECK(u && u->n == 3, "bolt_torque has an uncertain form");
    if (!u) return;
    XLOPER12 v[3], s[3], c[9], vals, devs, corr;
    double vv[3] = {0.2, 0.01, 1000.0}, ss[3] = {0.02, 0.001, 0.0};
    for (int i = 0; i < 3; i++) {
        num(&v[i], vv[i]);
        num(&s[i], ss[i]);
    }
    memset(&vals, 0, sizeof vals);
    memset(&devs, 0, sizeof devs);
    memset(&corr, 0, sizeof corr);
    vals.xltype = devs.xltype = corr.xltype = xltypeMulti;
    vals.val.array.lparray = v;
    devs.val.array.lparray = s;
    vals.val.array.rows = devs.val.array.rows = 1;
    vals.val.array.columns = devs.val.array.columns = 3;
    LPXLOPER12 a[3] = {&vals, &devs, NULL};
    LPXLOPER12 indep = xl_run_u(u, a, 2);
    CHECK(indep && indep->val.array.columns == 3, "uncertain result has three cells");
    double independent_sd = indep ? indep->val.array.lparray[1].val.num : 0.0;
    CHECK(indep && fabs(indep->val.array.lparray[0].val.num - 2.0) < 1e-12, "value 2");
    CHECK(indep && (indep->val.array.lparray[2].xltype & XLTYPE_MASK) == xltypeStr && indep->val.array.lparray[2].val.str[0] == 0, "no warning");
    xlAutoFree12(indep);
    for (int i = 0; i < 9; i++) num(&c[i], i % 4 == 0 ? 1.0 : 0.0);
    corr.val.array.lparray = c;
    corr.val.array.rows = corr.val.array.columns = 3;
    a[2] = &corr;
    LPXLOPER12 eye = xl_run_u(u, a, 3);
    CHECK(eye && bits(eye->val.array.lparray[1].val.num) == bits(independent_sd), "identity matrix gives the independent std");
    xlAutoFree12(eye);
    num(&c[1], 1.0);
    num(&c[3], 1.0);
    LPXLOPER12 full = xl_run_u(u, a, 3);
    CHECK(full && full->val.array.lparray[1].val.num > independent_sd, "correlation raises the std");
    xlAutoFree12(full);
    corr.val.array.rows = corr.val.array.columns = 2;
    LPXLOPER12 bad = xl_run_u(u, a, 3);
    CHECK(is_err(bad, xlerrValue), "a matrix of the wrong size gives #VALUE!");
    xlAutoFree12(bad);
    num(&s[0], -1.0);
    a[2] = NULL;
    bad = xl_run_u(u, a, 2);
    CHECK(is_err(bad, xlerrNum), "a negative std gives #NUM!");
    xlAutoFree12(bad);
}

/* ---- Settings --------------------------------------------------------------------------------------- */

static char *unescape(const char *s) {
    char *o = malloc(strlen(s) + 1), *p = o;
    for (; *s; s++) {
        if (s[0] == '\\' && s[1] == 'n') { *p++ = '\n'; s++; }
        else if (s[0] == '\\' && s[1] == 'r') { *p++ = '\r'; s++; }
        else if (s[0] == '\\' && s[1] == 't') { *p++ = '\t'; s++; }
        else *p++ = *s;
    }
    *p = 0;
    return o;
}

static void check_values(const char *id, const text_arg *settings, char *checks_text) {
    for (char *chk = strtok(checks_text, ";"); chk; chk = strtok(NULL, ";")) {
        char *eq = strchr(chk, '=');
        if (!eq) continue;
        *eq = 0;
        double v = strtod(eq + 1, &eq), sd = strtod(eq, NULL);
        text_arg k;
        text(&k, chk);
        LPXLOPER12 args[2] = {&k.x, (LPXLOPER12)&settings->x};
        LPXLOPER12 r = xl_settings_get(args, 2);
        int ok = r && (r->xltype & XLTYPE_MASK) == xltypeMulti && r->val.array.columns == 2;
        CHECK(ok, "%s: get %s", id, chk);
        if (ok) {
            CHECK(close_to(r->val.array.lparray[0].val.num, v) && close_to(r->val.array.lparray[1].val.num, sd), "%s: %s value", id, chk);
        }
        xlAutoFree12(r);
    }
}

static int config_cases(void) {
    FILE *fp = fopen("spec/config_cases.tsv", "r");
    static char line[16384];
    int cases = 0;
    CHECK(fp != NULL, "cannot open spec/config_cases.tsv");
    if (!fp) return 0;
    xlAutoFree12(xl_settings_set_default(NULL, 0));
    while (fgets(line, sizeof line, fp)) {
        if (line[0] == '#' || line[0] == '\n') continue;
        char *cols[5] = {0};
        char *p = line;
        for (int i = 0; i < 5 && p; i++) {
            cols[i] = p;
            p = strchr(p, '\t');
            if (p) *p++ = 0;
        }
        if (!cols[3] || strcmp(cols[0], "id") == 0) continue;
        char *nl = strchr(cols[3], '\n');
        if (nl) *nl = 0;
        if (cols[4] && (nl = strchr(cols[4], '\n'))) *nl = 0;
        char *body = unescape(cols[2]);
        text_arg t;
        if (strlen(body) > 60000) { free(body); continue; }
        text(&t, body);
        LPXLOPER12 args[1] = {&t.x};
        LPXLOPER12 r = strcmp(cols[1], "yaml") == 0 ? xl_settings_yaml(args, 1) : xl_settings_from_env_text(args, 1);
        int expect_ok = strncmp(cols[3], "ok", 2) == 0;
        cases++;
        if (expect_ok) {
            int ok = r && (r->xltype & XLTYPE_MASK) == xltypeStr;
            CHECK(ok, "%s: expected ok", cols[0]);
            if (ok && cols[4] && cols[4][0]) {
                static char yaml[200000];
                int n = xl_text_utf8(r, yaml, sizeof yaml);
                CHECK(n > 0, "%s: yaml text", cols[0]);
                /* The written text is itself a settings argument: pass it back to read each value. */
                static text_arg big;
                if (n > 0 && n < 60000) {
                    text(&big, yaml);
                    check_values(cols[0], &big, cols[4]);
                } else if (n > 0) {
                    CHECK(0, "%s: yaml text too long for the test buffer", cols[0]);
                }
            }
        } else {
            CHECK(is_err(r, xlerrValue), "%s: expected #VALUE! for %s", cols[0], cols[3]);
        }
        xlAutoFree12(r);
        free(body);
    }
    fclose(fp);
    return cases;
}

static void settings_calls(const char *dir) {
    static text_arg a, b;
    static char yaml[200000];
    /* The default settings come back as text that applies again and gives the same text. */
    xlAutoFree12(xl_settings_set_default(NULL, 0));
    LPXLOPER12 d1 = xl_settings_yaml(NULL, 0);
    CHECK(d1 && (d1->xltype & XLTYPE_MASK) == xltypeStr && xl_text_utf8(d1, yaml, sizeof yaml) > 0 && strstr(yaml, "machdesign"), "default yaml");
    text(&a, yaml);
    LPXLOPER12 args[2] = {&a.x, NULL};
    LPXLOPER12 d2 = xl_settings_yaml(args, 1);
    char yaml2[200000];
    CHECK(d2 && xl_text_utf8(d2, yaml2, sizeof yaml2) > 0 && strcmp(yaml, yaml2) == 0, "yaml round trip");
    xlAutoFree12(d1);
    xlAutoFree12(d2);

    /* From a file. */
    char path[512];
    snprintf(path, sizeof path, "%s/mmd_host_settings.yml", dir);
    FILE *fp = fopen(path, "w");
    CHECK(fp != NULL, "write the settings file");
    if (fp) {
        fputs("machdesign:\n  constants.speed_of_light: 3e8\n", fp);
        fclose(fp);
        text(&a, path);
        args[0] = &a.x;
        LPXLOPER12 r = xl_settings_from_file(args, 1);
        CHECK(r && (r->xltype & XLTYPE_MASK) == xltypeStr, "from file");
        if (r && xl_text_utf8(r, yaml, sizeof yaml) > 0) {
            text(&b, yaml);
            text(&a, "constants.speed_of_light");
            LPXLOPER12 g[2] = {&a.x, &b.x};
            LPXLOPER12 m = xl_settings_get(g, 2);
            CHECK(m && close_to(m->val.array.lparray[0].val.num, 3e8), "file value");
            xlAutoFree12(m);
        }
        xlAutoFree12(r);
        remove(path);
        text(&a, path);
        args[0] = &a.x;
        r = xl_settings_from_file(args, 1);
        CHECK(is_err(r, xlerrValue), "missing file gives #VALUE!");
        xlAutoFree12(r);
    }

    /* From the variables RICEMATH_MACHDESIGN_*. */
    setenv("RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT", "2.9e8", 1);
    LPXLOPER12 e = xl_settings_from_env(NULL, 0);
    CHECK(e && (e->xltype & XLTYPE_MASK) == xltypeStr, "from env");
    if (e && xl_text_utf8(e, yaml, sizeof yaml) > 0) {
        text(&b, yaml);
        text(&a, "constants.speed_of_light");
        LPXLOPER12 g[2] = {&a.x, &b.x};
        LPXLOPER12 m = xl_settings_get(g, 2);
        CHECK(m && close_to(m->val.array.lparray[0].val.num, 2.9e8), "env value");
        xlAutoFree12(m);
    }
    xlAutoFree12(e);
    unsetenv("RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT");

    /* Set the default: a get without a settings argument sees it; a settings argument starts from it. */
    text(&a, "machdesign:\n  constants.speed_of_light: 3e8\n");
    args[0] = &a.x;
    xlAutoFree12(xl_settings_set_default(args, 1));
    text(&a, "constants.speed_of_light");
    LPXLOPER12 g1[1] = {&a.x};
    LPXLOPER12 m = xl_settings_get(g1, 1);
    CHECK(m && close_to(m->val.array.lparray[0].val.num, 3e8), "default was set");
    xlAutoFree12(m);
    xlAutoFree12(xl_settings_set_default(NULL, 0));
    m = xl_settings_get(g1, 1);
    CHECK(m && close_to(m->val.array.lparray[0].val.num, 299792458.0), "default was reset");
    xlAutoFree12(m);
    text(&b, "machdesign:\n  constants.nothing: 1\n");
    LPXLOPER12 g2[2] = {&a.x, &b.x};
    m = xl_settings_get(g2, 2);
    CHECK(is_err(m, xlerrValue), "bad settings text gives #VALUE!");
    xlAutoFree12(m);

    /* A settings argument of a function: the endurance limit ratio. */
    const xl_fn *fn = find("endurance_limit_estimate");
    CHECK(fn && fn->optional_settings, "endurance_limit_estimate has a settings argument");
    if (fn) {
        XLOPER12 sut;
        num(&sut, 500e6);
        text(&b, "machdesign:\n  endurance_limit.ratio: 0.4\n");
        LPXLOPER12 call[2] = {&sut, &b.x};
        LPXLOPER12 r = xl_run(fn, call, 2);
        CHECK(is_num(r) && close_to(r->val.num, 200e6), "settings argument changes the result");
        xlAutoFree12(r);
        r = xl_run(fn, call, 1);
        CHECK(is_num(r) && close_to(r->val.num, 250e6), "default result");
        xlAutoFree12(r);
        text(&b, "machdesign:\n  nothing: 1\n");
        r = xl_run(fn, call, 2);
        CHECK(is_err(r, xlerrValue), "bad settings text in a call gives #VALUE!");
        xlAutoFree12(r);
    }

    /* Describe: a row for each setting. */
    LPXLOPER12 ds = xl_settings_describe(NULL, 0);
    CHECK(ds && (ds->xltype & XLTYPE_MASK) == xltypeMulti && ds->val.array.rows == (int)rm_machdesign_settings_info_count() &&
              ds->val.array.columns == 6 && (ds->val.array.lparray[0].xltype & XLTYPE_MASK) == xltypeStr,
          "describe table");
    xlAutoFree12(ds);
}

/* The examples of excel-xll/README.md. */
static void page_examples(void) {
    const xl_fn *fn = find("helical_spring_stress");
    const xl_ufn *uf = find_u("helical_spring_stress");
    CHECK(fn && uf, "the example functions exist");
    if (!fn || !uf) return;
    XLOPER12 a[3];
    LPXLOPER12 p[3] = {&a[0], &a[1], &a[2]};
    num(&a[0], 100.0);
    num(&a[1], 0.02);
    num(&a[2], 0.002);
    LPXLOPER12 r = xl_run(fn, p, 3);
    CHECK(is_num(r) && fabs(r->val.num - 668450760.98596) < 1e-4, "page example value");
    xlAutoFree12(r);
    XLOPER12 vals, devs, vc[3], dc[3];
    double v[3] = {100.0, 0.02, 0.002}, s[3] = {2.0, 0.0, 0.0};
    for (int i = 0; i < 3; i++) {
        num(&vc[i], v[i]);
        num(&dc[i], s[i]);
    }
    memset(&vals, 0, sizeof vals);
    memset(&devs, 0, sizeof devs);
    vals.xltype = devs.xltype = xltypeMulti;
    vals.val.array.lparray = vc;
    devs.val.array.lparray = dc;
    vals.val.array.rows = devs.val.array.rows = 1;
    vals.val.array.columns = devs.val.array.columns = 3;
    LPXLOPER12 ua[2] = {&vals, &devs};
    r = xl_run_u(uf, ua, 2);
    CHECK(r && r->val.array.columns == 3 && fabs(r->val.array.lparray[1].val.num - 13369015.2197192) < 1e-4, "page example std");
    xlAutoFree12(r);
}

static void registration_and_exports(void) {
    int total = xl_registration_count();
    CHECK(total == xl_fn_count + xl_ufn_count + 7, "registration count %d", total);
    for (int i = 0; i < total; i++) {
        xl_registration r;
        CHECK(xl_registration_get(i, &r), "registration %d", i);
        CHECK(strncmp(r.excel_name, "MACHDESIGN_", 11) == 0 && strlen(r.excel_name) < 255, "excel name %s", r.excel_name);
        CHECK((int)strlen(r.type_text) == r.n_args + 1 && r.n_args <= 255, "type text of %s", r.excel_name);
        CHECK(strlen(r.args) <= 255 && strlen(r.help) <= 255 && r.help[0], "texts of %s", r.excel_name);
        CHECK(r.n_args == 0 || r.args[0], "argument text of %s", r.excel_name);
        for (int j = 0; j < i; j++) {
            xl_registration o;
            xl_registration_get(j, &o);
            CHECK(strcmp(o.excel_name, r.excel_name) != 0 && strcmp(o.c_name, r.c_name) != 0, "duplicate %s", r.excel_name);
        }
    }
    /* An export is the same code as the table entry. */
    XLOPER12 a[6];
    double v[6] = {80e6, -20e6, 30e6, 25e6, -10e6, 15e6};
    for (int i = 0; i < 6; i++) num(&a[i], v[i]);
    LPXLOPER12 r = mmd_von_mises_stress(&a[0], &a[1], &a[2], &a[3], &a[4], &a[5]);
    CHECK(is_num(r) && close_to(r->val.num, 101734949.746879022), "export von_mises_stress");
    xlAutoFree12(r);
}

int main(int argc, char **argv) {
    int rows = 0, urows = 0;
    const char *dir = argc > 1 ? argv[1] : ".";
    CHECK(xl_fn_count > 50 && xl_ufn_count > 40, "the lists are not empty");
    replay_rows(&rows, &urows);
    CHECK(rows > 60, "replayed rows: %d", rows);
    CHECK(urows > 40, "replayed uncertain rows: %d", urows);
    invalid_inputs();
    uncertain_cases();
    int cases = config_cases();
    CHECK(cases > 30, "config cases: %d", cases);
    settings_calls(dir);
    registration_and_exports();
    page_examples();
    printf("excel-xll host test: %d functions, %d uncertain forms, %d reference rows, %d uncertain rows, %d config cases, %d checks, %d failures\n",
           xl_fn_count, xl_ufn_count, rows, urows, cases, checks, failures);
    return failures ? 1 : 0;
}
