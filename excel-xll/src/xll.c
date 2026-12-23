/* Excel XLL over the static library of capi/. 64-bit Windows only. */
#include <stdint.h>
#include <string.h>
#include <windows.h> // NOLINT(misc-include-cleaner): the API comes in through windows.h

#include "ricemath_sht.h"
#include "udf_list.h"
#include "xll_abi.h"

#define XLL_API __declspec(dllexport)
#define XLL_MAX_CELLS 131072U
#define XLL_MAX_TEXT 255U
#define XLL_MAX_EXACT 9007199254740992.0

static _Thread_local XLOPER12 g_result;
static _Thread_local XLOPER12 g_cells[XLL_MAX_CELLS];
static _Thread_local double g_values[XLL_MAX_CELLS];

static xll_excel12v_fn g_excel12v;

static int excel_call(int function, int count, XLOPER12 **opers, XLOPER12 *result)
{
    if (g_excel12v == NULL) {
        return xlretFailed;
    }
    return g_excel12v(function, count, opers, result);
}

static void free_oper(XLOPER12 *oper)
{
    XLOPER12 *args[1] = {oper};
    XLOPER12 unused;
    memset(&unused, 0, sizeof unused);
    (void)excel_call(xlFree, 1, args, &unused);
}

/* ---- results ---- */

static XLOPER12 *result_error(int32_t code)
{
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeErr;
    g_result.val.err = code;
    return &g_result;
}

static XLOPER12 *result_number(double value)
{
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeNum;
    g_result.val.num = value;
    return &g_result;
}

/* A rows x columns array. The source holds the columns one after the other. */
static XLOPER12 *result_multi(const double *values, uint32_t rows, uint32_t columns)
{
    uint32_t total = rows * columns;
    if (rows == 0U || columns == 0U || total > XLL_MAX_CELLS) {
        return result_error(xlerrNum);
    }
    for (uint32_t i = 0U; i < rows; i++) {
        for (uint32_t j = 0U; j < columns; j++) {
            XLOPER12 *cell = &g_cells[(i * columns) + j];
            memset(cell, 0, sizeof *cell);
            cell->xltype = xltypeNum;
            cell->val.num = values[((size_t)j * rows) + i];
        }
    }
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeMulti;
    g_result.val.array.lparray = g_cells;
    g_result.val.array.rows = (int32_t)rows;
    g_result.val.array.columns = (int32_t)columns;
    return &g_result;
}

/* An invalid input gives #NUM!; every other status gives #VALUE!. */
static XLOPER12 *result_status(int32_t status)
{
    return result_error(status == RM_SHT_INVALID ? xlerrNum : xlerrValue);
}

/* ---- arguments ---- */

/* A whole number from 0 to 2^53 in a double, else 0. */
static int to_size(double value, size_t *out)
{
    if (!(value >= 0.0) || value > XLL_MAX_EXACT) {
        return 0;
    }
    uint64_t whole = (uint64_t)value;
    if ((double)whole != value) {
        return 0;
    }
    *out = (size_t)whole;
    return 1;
}

static int is_type(const XLOPER12 *oper, uint32_t type)
{
    return oper != NULL && (oper->xltype & 0x0FFFU) == type;
}

/* Copies the numeric cells. Returns 0 for success. */
static int copy_cells(const XLOPER12 *cells, size_t total, double *out, size_t capacity, size_t *count)
{
    if (cells == NULL || total > capacity) {
        return 1;
    }
    for (size_t i = 0U; i < total; i++) {
        if (!is_type(&cells[i], xltypeNum)) {
            return 1;
        }
        out[i] = cells[i].val.num;
    }
    *count = total;
    return 0;
}

static size_t cell_total(const XLOPER12 *multi)
{
    return (size_t)multi->val.array.rows * (size_t)multi->val.array.columns;
}

/* Asks Excel for the range as an array, copies the numbers, frees the array. */
static int read_coerced(const XLOPER12 *arg, double *out, size_t capacity, size_t *count)
{
    XLOPER12 coerced;
    XLOPER12 target;
    XLOPER12 *args[2];
    int status = 1;

    memset(&coerced, 0, sizeof coerced);
    memset(&target, 0, sizeof target);
    target.xltype = xltypeInt;
    target.val.w = xltypeMulti;
    args[0] = (XLOPER12 *)(uintptr_t)arg;
    args[1] = &target;
    if (excel_call(xlCoerce, 2, args, &coerced) == xlretSuccess && is_type(&coerced, xltypeMulti)) {
        status = copy_cells(coerced.val.array.lparray, cell_total(&coerced), out, capacity, count);
    }
    free_oper(&coerced);
    return status;
}

/* Reads numbers row by row from a range argument. Returns 0 for success. */
static int read_numbers(const XLOPER12 *arg, double *out, size_t capacity, size_t *count)
{
    *count = 0U;
    if (arg == NULL) {
        return 1;
    }
    if (is_type(arg, xltypeNum)) {
        return copy_cells(arg, 1U, out, capacity, count);
    }
    if (is_type(arg, xltypeMulti)) {
        return copy_cells(arg->val.array.lparray, cell_total(arg), out, capacity, count);
    }
    return read_coerced(arg, out, capacity, count);
}

/* ---- UDF bodies, one for each shape ---- */

#define XLL_ARGS_COLUMN double m, double cosine, double count
#define XLL_BODY_COLUMN(name)                                                              \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_COLUMN);                                      \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_COLUMN)                    \
    {                                                                                      \
        size_t order = 0U;                                                                 \
        size_t length = 0U;                                                                \
        rm_sht_detail detail;                                                              \
        if (!to_size(m, &order) || !to_size(count, &length) || length == 0U ||             \
            length > XLL_MAX_CELLS) {                                                      \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        memset(&detail, 0, sizeof detail);                                                 \
        rm_sht_##name##_args args = {order, cosine, {g_values, length}};                   \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_multi(g_values, (uint32_t)length, 1U)          \
                                   : result_status(status);                                \
    }

#define XLL_ARGS_SCALAR double m, double degree, double x
#define XLL_BODY_SCALAR(name)                                                              \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_SCALAR);                                      \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_SCALAR)                        \
    {                                                                                      \
        size_t order = 0U;                                                                 \
        size_t deg = 0U;                                                                   \
        double value = 0.0;                                                                \
        rm_sht_detail detail;                                                              \
        if (!to_size(m, &order) || !to_size(degree, &deg)) {                               \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        memset(&detail, 0, sizeof detail);                                                 \
        rm_sht_##name##_args args = {order, deg, x, {&value, 1U}};                         \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_number(value) : result_status(status);         \
    }

#define XLL_ARGS_RINGS double count
#define XLL_BODY_RINGS(name)                                                               \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_RINGS);                                       \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_RINGS)                                             \
    {                                                                                      \
        size_t length = 0U;                                                                \
        rm_sht_detail detail;                                                              \
        if (!to_size(count, &length) || length == 0U || length > XLL_MAX_CELLS / 2U) {     \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        memset(&detail, 0, sizeof detail);                                                 \
        rm_sht_##name##_args args = {{g_values, length}, {&g_values[length], length}};     \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        return result_multi(g_values, (uint32_t)length, 2U);                                  \
    }

#define XLL_ARGS_POLAR const XLOPER12 *value, const XLOPER12 *variance
#define XLL_BODY_POLAR(name)                                                               \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_POLAR);                                       \
    XLL_API XLOPER12 *xll_##name(XLL_ARGS_POLAR)          \
    {                                                                                      \
        double v[2];                                                                       \
        double s[3];                                                                       \
        size_t nv = 0U;                                                                    \
        size_t ns = 0U;                                                                    \
        rm_sht_polar_result out;                                                           \
        rm_sht_detail detail;                                                              \
        if (read_numbers(value, v, 2U, &nv) != 0 || nv != 2U ||                            \
            read_numbers(variance, s, 3U, &ns) != 0 || ns != 3U) {                         \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        memset(&detail, 0, sizeof detail);                                                 \
        memset(&out, 0, sizeof out);                                                       \
        rm_sht_##name##_args args = {{v[0], v[1]}, {s[0], s[1], s[2]}, {&out, 1U}};        \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        g_values[0] = out.amplitude;                                                       \
        g_values[1] = out.amplitude_std_dev;                                               \
        g_values[2] = out.phase;                                                           \
        g_values[3] = out.phase_std_dev;                                                   \
        return result_multi(g_values, 1U, 4U);                                             \
    }

#define XLL_DEFINE(name, id, shape, types, argnames, help) XLL_BODY_##shape(name)
XLL_UDF_LIST(XLL_DEFINE)
#undef XLL_DEFINE

/* ---- registration ---- */

typedef struct {
    const char *procedure;
    const char *types;
    const char *name;
    const char *arguments;
    const char *help;
} xll_row;

#define XLL_ROW(name, id, shape, types, argnames, help) \
    {"xll_" #name, types, "SHT." id, argnames, help},
static const xll_row g_rows[] = {XLL_UDF_LIST(XLL_ROW)};
#undef XLL_ROW

#define XLL_FIELDS 10U

/* A counted text: the first unit is the length. The text is cut at XLL_MAX_TEXT. */
static void make_text(XLOPER12 *oper, XCHAR *buffer, const char *text)
{
    size_t length = 0U;
    while (length < XLL_MAX_TEXT && text[length] != '\0') {
        buffer[length + 1U] = (XCHAR)(unsigned char)text[length];
        length++;
    }
    buffer[0] = (XCHAR)length;
    memset(oper, 0, sizeof *oper);
    oper->xltype = xltypeStr;
    oper->val.str = buffer;
}

static void make_missing(XLOPER12 *oper)
{
    memset(oper, 0, sizeof *oper);
    oper->xltype = xltypeMissing;
}

static void register_row(const XLOPER12 *dll, const xll_row *row)
{
    static const char *const category = "ricemath sht";
    XLOPER12 fields[XLL_FIELDS];
    XCHAR text[XLL_FIELDS][XLL_MAX_TEXT + 2U];
    XLOPER12 *args[XLL_FIELDS];
    XLOPER12 result;

    fields[0] = *dll;
    make_text(&fields[1], text[1], row->procedure);
    make_text(&fields[2], text[2], row->types);
    make_text(&fields[3], text[3], row->name);
    make_text(&fields[4], text[4], row->arguments);
    memset(&fields[5], 0, sizeof fields[5]);
    fields[5].xltype = xltypeNum;
    fields[5].val.num = 1.0;
    make_text(&fields[6], text[6], category);
    make_missing(&fields[7]);
    make_missing(&fields[8]);
    make_text(&fields[9], text[9], row->help);
    for (size_t i = 0U; i < XLL_FIELDS; i++) {
        args[i] = &fields[i];
    }
    memset(&result, 0, sizeof result);
    (void)excel_call(xlfRegister, (int)XLL_FIELDS, args, &result);
    free_oper(&result);
}

XLL_API int xlAutoOpen(void);
XLL_API int xlAutoOpen(void)
{
    XLOPER12 dll;
    FARPROC found = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (found == NULL) {
        return 0;
    }
    memcpy(&g_excel12v, &found, sizeof found);
    memset(&dll, 0, sizeof dll);
    if (excel_call(xlGetName, 0, NULL, &dll) != xlretSuccess) {
        return 0;
    }
    for (size_t i = 0U; i < sizeof g_rows / sizeof g_rows[0]; i++) {
        register_row(&dll, &g_rows[i]);
    }
    free_oper(&dll);
    return 1;
}

XLL_API int xlAutoClose(void);
XLL_API int xlAutoClose(void)
{
    return 1;
}

XLL_API int xlAutoFree12(XLOPER12 *oper);
XLL_API int xlAutoFree12(XLOPER12 *oper)
{
    (void)oper;
    return 1;
}

XLL_API XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
XLL_API XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action)
{
    static _Thread_local XCHAR name[XLL_MAX_TEXT + 2U];
    const char *text = "ricemath sht";
    if (!(is_type(action, xltypeNum) && action->val.num == 1.0) &&
        !(is_type(action, xltypeInt) && action->val.w == 1)) {
        return result_error(xlerrValue);
    }
    memset(&g_result, 0, sizeof g_result);
    make_text(&g_result, name, text);
    return &g_result;
}
