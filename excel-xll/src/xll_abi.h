/* Own declarations of the Excel C API that this XLL uses.
 * Source: interface facts of the public Excel C API reference, written in own words.
 * No Microsoft SDK file is added, read or copied.
 * 64-bit Windows only: the layout below is the 64-bit layout. */
#ifndef XLL_ABI_H
#define XLL_ABI_H

#include <stddef.h>
#include <stdint.h>

typedef wchar_t XCHAR;

/* Type codes of XLOPER12.xltype. */
enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800,
    xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000
};

/* Error codes of an xltypeErr value. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of Excel12v. */
enum {
    xlretSuccess = 0,
    xlretAbort = 1,
    xlretInvXlfn = 2,
    xlretInvCount = 4,
    xlretInvXloper = 8,
    xlretStackOvfl = 16,
    xlretFailed = 32,
    xlretUncalced = 64
};

/* Function numbers. xlFree, xlCoerce and xlGetName are special numbers:
 * the bit xlSpecial is set. Without it Excel reads another function. */
enum {
    xlSpecial = 0x4000,
    xlFree = xlSpecial, /* function number 0 */
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial,
    xlfRegister = 149
};

/* Layout derivation (64-bit):
 * - The value union is 24 bytes: its largest members (a reference with a count,
 *   a 4-integer rectangle and padding) fit in 24 bytes, and its pointers
 *   align it to 8 bytes.
 * - xltype is a 32-bit field at offset 24.
 * - The structure ends with 4 bytes of padding: 24 + 4 + 4 = 32 bytes. */
typedef struct xloper12 XLOPER12;

struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct {
            XLOPER12 *lparray;
            int32_t rows;
            int32_t columns;
        } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};

_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype is at offset 24");
_Static_assert(sizeof(XCHAR) == 2, "XCHAR is a 16-bit unit");

/* The call-back that the host exports from its executable: Excel12v. */
typedef int (*xll_excel12v_fn)(int function, int count, XLOPER12 **opers, XLOPER12 *result);

#endif
