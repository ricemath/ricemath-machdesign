/* Declarations of the part of the Excel C API (the XLOPER12 type) that this add-in uses.
 * Written for this add-in from the public description of the Excel 2007 C API. */
#ifndef MMD_XL_DECL_H
#define MMD_XL_DECL_H

#include <stdint.h>

typedef uint16_t XCHAR;
typedef int32_t RW;
typedef int32_t COL;

typedef struct xloper12 {
    union {
        double num;
        XCHAR *str; /* first XCHAR is the length */
        int32_t w;
        int32_t err;
        struct {
            struct xloper12 *lparray;
            RW rows;
            COL columns;
        } array;
    } val;
    uint32_t xltype;
} XLOPER12, *LPXLOPER12;

#define xltypeNum 0x0001
#define xltypeStr 0x0002
#define xltypeBool 0x0004
#define xltypeErr 0x0010
#define xltypeMulti 0x0040
#define xltypeMissing 0x0080
#define xltypeNil 0x0100
#define xltypeInt 0x0800
#define xlbitXLFree 0x1000
#define xlbitDLLFree 0x4000
#define XLTYPE_MASK 0x0FFF

#define xlerrNull 0
#define xlerrDiv0 7
#define xlerrValue 15
#define xlerrRef 23
#define xlerrName 29
#define xlerrNum 36
#define xlerrNA 42

#define xlCommand 0x8000
#define xlSpecial 0x4000
#define xlfRegister (149 | xlCommand)
#define xlGetName (9 | xlSpecial)
#define xlFree (0 | xlSpecial)

#ifdef _WIN32
#define XLL_EXPORT __declspec(dllexport)
#else
#define XLL_EXPORT
#endif

#endif
