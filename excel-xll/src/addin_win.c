/* The Windows part: Excel calls these exports. It registers each function of the lists with Excel. */
#include <windows.h>

#include <stdio.h>
#include <string.h>

#include "engine.h"

typedef int(__stdcall *excel12v_fn)(int, LPXLOPER12, int, LPXLOPER12 *);

static excel12v_fn excel12v(void) {
    static excel12v_fn fn;
    if (!fn) {
        HMODULE h = GetModuleHandleA("XLCALL32.DLL");
        if (!h) h = LoadLibraryA("XLCALL32.DLL");
        if (h) fn = (excel12v_fn)(void *)GetProcAddress(h, "Excel12v");
    }
    return fn;
}

static void set_str(XLOPER12 *x, const char *s) {
    size_t n = strlen(s), k = 0;
    static XCHAR pool[600][400];
    static int used;
    XCHAR *w = pool[used++ % 600];
    for (; k < n && k < 398; k++) w[1 + k] = (unsigned char)s[k];
    w[0] = (XCHAR)k;
    x->xltype = xltypeStr;
    x->val.str = w;
}

XLL_EXPORT int __stdcall xlAutoOpen(void) {
    excel12v_fn call = excel12v();
    XLOPER12 dll, res, a[10];
    if (!call) return 0;
    call(xlGetName, &dll, 0, NULL);
    for (int i = 0; i < xl_registration_count(); i++) {
        xl_registration r;
        LPXLOPER12 p[10];
        xl_registration_get(i, &r);
        memset(a, 0, sizeof a);
        a[0] = dll;
        set_str(&a[1], r.c_name);
        set_str(&a[2], r.type_text);
        set_str(&a[3], r.excel_name);
        set_str(&a[4], r.args);
        a[5].xltype = xltypeNum;
        a[5].val.num = 1;
        set_str(&a[6], "Machine design");
        a[7].xltype = xltypeMissing;
        a[8].xltype = xltypeMissing;
        set_str(&a[9], r.help);
        for (int k = 0; k < 10; k++) p[k] = &a[k];
        call(xlfRegister, &res, 10, p);
    }
    LPXLOPER12 f = &dll;
    call(xlFree, NULL, 1, &f);
    return 1;
}

XLL_EXPORT int __stdcall xlAutoClose(void) { return 1; }

XLL_EXPORT int __stdcall xlAutoRemove(void) { return 1; }
