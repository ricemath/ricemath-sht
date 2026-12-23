/* Excel XLL over the static library of capi/. 64-bit Windows only. */
#include <stdint.h>
#include <string.h>
#include <windows.h>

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

typedef union {
    FARPROC proc;
    void (*generic)(void);
} xll_proc_union;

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
static int read_coerced(XLOPER12 *arg, double *out, size_t capacity, size_t *count)
{
    XLOPER12 coerced;
    XLOPER12 target;
    XLOPER12 *args[2];
    int status = 1;

    memset(&coerced, 0, sizeof coerced);
    memset(&target, 0, sizeof target);
    target.xltype = xltypeInt;
    target.val.w = xltypeMulti;
    args[0] = arg;
    args[1] = &target;
    if (excel_call(xlCoerce, 2, args, &coerced) == xlretSuccess && is_type(&coerced, xltypeMulti)) {
        status = copy_cells(coerced.val.array.lparray, cell_total(&coerced), out, capacity, count);
    }
    free_oper(&coerced);
    return status;
}

/* Reads numbers row by row from a range argument. Returns 0 for success. */
static int read_numbers(XLOPER12 *arg, double *out, size_t capacity, size_t *count)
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

#define XLL_ARGS_POLAR XLOPER12 *value, XLOPER12 *variance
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

/* ---- buffers and helpers of the transform UDFs ---- */

#define XLL_MAX_COMPLEX 16384U

static _Thread_local double g_pack[XLL_MAX_CELLS];
static _Thread_local double g_in[XLL_MAX_CELLS];
static _Thread_local double g_std[XLL_MAX_CELLS];
static _Thread_local double g_scratch[XLL_MAX_CELLS];
static _Thread_local double g_extra[XLL_MAX_CELLS];
static _Thread_local double g_extra2[XLL_MAX_CELLS];
static _Thread_local rm_sht_complex g_c1[XLL_MAX_COMPLEX];
static _Thread_local rm_sht_complex g_c2[XLL_MAX_COMPLEX];
static _Thread_local rm_sht_complex g_c3[XLL_MAX_COMPLEX];
static _Thread_local rm_sht_complex g_c4[XLL_MAX_COMPLEX];
static _Thread_local rm_sht_complexvariance g_cv[XLL_MAX_COMPLEX];

/* A whole number that fits in int32_t, else 0. */
static int to_int(double value, int32_t *out)
{
    if (!(value >= -2147483648.0) || value > 2147483647.0) {
        return 0;
    }
    int32_t whole = (int32_t)value;
    if ((double)whole != value) {
        return 0;
    }
    *out = whole;
    return 1;
}

/* A length from 0 to a limit. */
static int to_length(double value, size_t limit, size_t *out)
{
    return to_size(value, out) && *out <= limit;
}

/* Complex numbers from a range: re, im per pair, row by row. Returns 0 for success. */
static int load_complex(XLOPER12 *arg, rm_sht_complex *dst, size_t *count)
{
    size_t total = 0U;
    if (read_numbers(arg, g_pack, (size_t)XLL_MAX_COMPLEX * 2U, &total) != 0 || total == 0U || total % 2U != 0U) {
        return 1;
    }
    *count = total / 2U;
    for (size_t i = 0U; i < *count; i++) {
        dst[i].re = g_pack[2U * i];
        dst[i].im = g_pack[(2U * i) + 1U];
    }
    return 0;
}

static int load_real(XLOPER12 *arg, double *dst, size_t *count)
{
    return read_numbers(arg, dst, XLL_MAX_CELLS, count) != 0 || *count == 0U;
}

/* A grid from a range of three numbers: kind, count, longitudes. Returns 0 for success. */
static int load_grid(XLOPER12 *arg, rm_sht_grid *grid)
{
    double v[3];
    size_t total = 0U;
    size_t count = 0U;
    size_t longitudes = 0U;
    int32_t kind = 0;
    if (read_numbers(arg, v, 3U, &total) != 0 || total != 3U || !to_int(v[0], &kind) ||
        !to_size(v[1], &count) || !to_size(v[2], &longitudes)) {
        return 1;
    }
    grid->kind = kind;
    grid->count = count;
    grid->longitudes = longitudes;
    return 0;
}

static void pack_real(size_t columns, size_t column, const double *src, size_t rows)
{
    for (size_t i = 0U; i < rows; i++) {
        g_pack[(i * columns) + column] = src[i];
    }
}

static void pack_complex(size_t columns, size_t column, const rm_sht_complex *src, size_t rows)
{
    for (size_t i = 0U; i < rows; i++) {
        g_pack[(i * columns) + column] = src[i].re;
        g_pack[(i * columns) + column + 1U] = src[i].im;
    }
}

static void pack_variance(size_t columns, size_t column, const rm_sht_complexvariance *src, size_t rows)
{
    for (size_t i = 0U; i < rows; i++) {
        g_pack[(i * columns) + column] = src[i].re;
        g_pack[(i * columns) + column + 1U] = src[i].im;
        g_pack[(i * columns) + column + 2U] = src[i].covariance;
    }
}

/* The array of g_pack, row by row. */
static XLOPER12 *result_rows(size_t rows, size_t columns)
{
    size_t total = rows * columns;
    if (rows == 0U || columns == 0U || total > XLL_MAX_CELLS) {
        return result_error(xlerrNum);
    }
    for (size_t i = 0U; i < total; i++) {
        memset(&g_cells[i], 0, sizeof g_cells[i]);
        g_cells[i].xltype = xltypeNum;
        g_cells[i].val.num = g_pack[i];
    }
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeMulti;
    g_result.val.array.lparray = g_cells;
    g_result.val.array.rows = (int32_t)rows;
    g_result.val.array.columns = (int32_t)columns;
    return &g_result;
}

static XLOPER12 *result_column(const double *values, size_t rows)
{
    if (rows == 0U || rows > XLL_MAX_CELLS) {
        return result_error(xlerrNum);
    }
    pack_real(1U, 0U, values, rows);
    return result_rows(rows, 1U);
}

static XLOPER12 *result_size(size_t value)
{
    return result_number((double)value);
}

/* g_pack holds the complex numbers already when the status is 0. */
static XLOPER12 *result_complex(int32_t status, size_t rows)
{
    if (status != RM_SHT_OK) {
        return result_status(status);
    }
    return result_rows(rows, 2U);
}

#define XLL_INIT_DETAIL(detail) memset(&(detail), 0, sizeof(detail))
#define XLL_EXPORT(name, ...)                                                              \
    XLL_API XLOPER12 *xll_##name(__VA_ARGS__);                                             \
    XLL_API XLOPER12 *xll_##name(__VA_ARGS__)

/* ---- shapes of the transform UDFs ---- */

#define XLL_BODY_WIGNER(name)                                                              \
    XLL_EXPORT(name, double l, double beta, double out)                                    \
    {                                                                                      \
        size_t degree = 0U;                                                                \
        size_t length = 0U;                                                                \
        rm_sht_detail detail;                                                              \
        if (!to_size(l, &degree) || !to_length(out, XLL_MAX_CELLS, &length)) {             \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {degree, beta, {g_values, length}};                    \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_column(g_values, length) : result_status(status); \
    }

#define XLL_BODY_SPIN_COLUMN(name)                                                         \
    XLL_EXPORT(name, double spin, double m, double theta, double out)                      \
    {                                                                                      \
        int32_t s = 0;                                                                     \
        int32_t order = 0;                                                                 \
        size_t length = 0U;                                                                \
        rm_sht_detail detail;                                                              \
        if (!to_int(spin, &s) || !to_int(m, &order) || !to_length(out, XLL_MAX_CELLS, &length)) { \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {s, order, theta, {g_values, length}};                 \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_column(g_values, length) : result_status(status); \
    }

#define XLL_BODY_SPIN_VALUE(name)                                                          \
    XLL_EXPORT(name, double spin, double m, double degree, double theta)                   \
    {                                                                                      \
        int32_t s = 0;                                                                     \
        int32_t order = 0;                                                                 \
        size_t deg = 0U;                                                                   \
        double value = 0.0;                                                                \
        rm_sht_detail detail;                                                              \
        if (!to_int(spin, &s) || !to_int(m, &order) || !to_size(degree, &deg)) {           \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {s, order, deg, theta, {&value, 1U}};                  \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_number(value) : result_status(status);         \
    }

#define XLL_BODY_EQ_RINGS(name)                                                            \
    XLL_EXPORT(name, double n_side, double out)                                            \
    {                                                                                      \
        size_t side = 0U;                                                                  \
        size_t length = 0U;                                                                \
        rm_sht_detail detail;                                                              \
        if (!to_size(n_side, &side) || !to_length(out, XLL_MAX_CELLS, &length)) {          \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {side, {g_values, length}};                            \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                 \
        }                                                                                  \
        pack_real(1U, 0U, g_values, length);                                               \
        return length % 3U == 0U ? result_rows(length / 3U, 3U) : result_rows(length, 1U); \
    }

#define XLL_BODY_SIZE1(name)                                                               \
    XLL_EXPORT(name, double x)                                                             \
    {                                                                                      \
        size_t v = 0U;                                                                     \
        size_t out = 0U;                                                                   \
        rm_sht_detail detail;                                                              \
        if (!to_size(x, &v)) {                                                             \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {v, {&out, 1U}};                                       \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_size(out) : result_status(status);             \
    }

#define XLL_BODY_SIZE3(name)                                                               \
    XLL_EXPORT(name, double top, double l, double m)                                       \
    {                                                                                      \
        size_t t = 0U;                                                                     \
        size_t degree = 0U;                                                                \
        size_t order = 0U;                                                                 \
        size_t out = 0U;                                                                   \
        rm_sht_detail detail;                                                              \
        if (!to_size(top, &t) || !to_size(l, &degree) || !to_size(m, &order)) {            \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {t, degree, order, {&out, 1U}};                        \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_size(out) : result_status(status);             \
    }

#define XLL_BODY_SIZE3S(name)                                                              \
    XLL_EXPORT(name, double top, double l, double m)                                       \
    {                                                                                      \
        size_t t = 0U;                                                                     \
        size_t degree = 0U;                                                                \
        int32_t order = 0;                                                                 \
        size_t out = 0U;                                                                   \
        rm_sht_detail detail;                                                              \
        if (!to_size(top, &t) || !to_size(l, &degree) || !to_int(m, &order)) {             \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {t, degree, order, {&out, 1U}};                        \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_size(out) : result_status(status);             \
    }

#define XLL_BODY_SIZE_GRID(name)                                                           \
    XLL_EXPORT(name, XLOPER12 *grid, double top)                                           \
    {                                                                                      \
        rm_sht_grid g;                                                                     \
        size_t t = 0U;                                                                     \
        size_t out = 0U;                                                                   \
        rm_sht_detail detail;                                                              \
        if (load_grid(grid, &g) != 0) {                                                    \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t)) {                                                           \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {g, t, {&out, 1U}};                                    \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_size(out) : result_status(status);             \
    }

#define XLL_BODY_RING_WEIGHTS(name)                                                        \
    XLL_EXPORT(name, XLOPER12 *rings, double cosines, double weights)                      \
    {                                                                                      \
        rm_sht_grid g;                                                                     \
        size_t nc = 0U;                                                                    \
        size_t nw = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_grid(rings, &g) != 0) {                                                   \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_length(cosines, XLL_MAX_CELLS / 2U, &nc) || !to_size(weights, &nw) || nc != nw) { \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {g, {g_values, nc}, {g_extra, nw}};                    \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        pack_real(2U, 0U, g_values, nc);                                                   \
        pack_real(2U, 1U, g_extra, nc);                                                    \
        return result_rows(nc, 2U);                                                        \
    }

#define XLL_BODY_POWER(name)                                                               \
    XLL_EXPORT(name, XLOPER12 *coefficients, double top, double out)                       \
    {                                                                                      \
        size_t n = 0U;                                                                     \
        size_t t = 0U;                                                                     \
        size_t length = 0U;                                                                \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0) {                                   \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(out, XLL_MAX_CELLS, &length)) {                \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_c1, n}, t, {g_values, length}};                    \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_column(g_values, length) : result_status(status); \
    }

#define XLL_BODY_POWER_U(name)                                                             \
    XLL_EXPORT(name, XLOPER12 *coefficients, XLOPER12 *std_dev, double top, double out,    \
               double uncertainty, double noise_bias)                                      \
    {                                                                                      \
        size_t n = 0U;                                                                     \
        size_t ns = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t lo = 0U;                                                                    \
        size_t lu = 0U;                                                                    \
        size_t lb = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0 || load_real(std_dev, g_std, &ns) != 0) { \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(out, XLL_MAX_CELLS / 3U, &lo) ||               \
            !to_size(uncertainty, &lu) || !to_size(noise_bias, &lb) || lo != lu || lo != lb) { \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_c1, n}, {g_std, ns}, t, {g_values, lo},            \
                                     {g_extra, lu}, {g_extra2, lb}};                       \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        pack_real(3U, 0U, g_values, lo);                                                   \
        pack_real(3U, 1U, g_extra, lo);                                                    \
        pack_real(3U, 2U, g_extra2, lo);                                                   \
        return result_rows(lo, 3U);                                                        \
    }

#define XLL_BODY_ROTATE(name)                                                              \
    XLL_EXPORT(name, XLOPER12 *coefficients, double top, double alpha, double beta,        \
               double gamma, double scratch)                                               \
    {                                                                                      \
        size_t n = 0U;                                                                     \
        size_t t = 0U;                                                                     \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0) {                                   \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(scratch, XLL_MAX_CELLS, &ls)) {                \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_c1, n}, t, alpha, beta, gamma, {g_scratch, ls}};   \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status == RM_SHT_OK) {                                                         \
            pack_complex(2U, 0U, g_c1, n);                                                 \
        }                                                                                  \
        return result_complex(status, n);                                                  \
    }

#define XLL_BODY_ROTATE_U(name)                                                            \
    XLL_EXPORT(name, XLOPER12 *coefficients, XLOPER12 *std_dev, double top, double alpha,  \
               double beta, double gamma, double uncertainty, double scratch)              \
    {                                                                                      \
        size_t n = 0U;                                                                     \
        size_t ns = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t lu = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0 || load_real(std_dev, g_std, &ns) != 0) { \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(uncertainty, XLL_MAX_COMPLEX, &lu) || lu != n || \
            !to_length(scratch, XLL_MAX_CELLS, &ls)) {                                     \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_c1, n}, {g_std, ns}, t, alpha, beta, gamma,        \
                                     {g_cv, lu}, {g_scratch, ls}};                         \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        pack_complex(5U, 0U, g_c1, n);                                                     \
        pack_variance(5U, 2U, g_cv, n);                                                    \
        return result_rows(n, 5U);                                                         \
    }

#define XLL_BODY_SYNTH_AT(name)                                                            \
    XLL_EXPORT(name, XLOPER12 *coefficients, double top, double longitude, double cosine)  \
    {                                                                                      \
        size_t n = 0U;                                                                     \
        size_t t = 0U;                                                                     \
        double value = 0.0;                                                                \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0) {                                   \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t)) {                                                           \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_c1, n}, t, longitude, cosine, {&value, 1U}};       \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_number(value) : result_status(status);         \
    }

#define XLL_BODY_SYNTH(name)                                                               \
    XLL_EXPORT(name, XLOPER12 *coefficients, double top, XLOPER12 *grid, double map,       \
               double scratch)                                                             \
    {                                                                                      \
        rm_sht_grid g;                                                                     \
        size_t n = 0U;                                                                     \
        size_t t = 0U;                                                                     \
        size_t lm = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0 || load_grid(grid, &g) != 0) {       \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(map, XLL_MAX_CELLS, &lm) ||                    \
            !to_length(scratch, XLL_MAX_CELLS, &ls)) {                                     \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_c1, n}, t, g, {g_values, lm}, {g_scratch, ls}};    \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        return status == RM_SHT_OK ? result_column(g_values, lm) : result_status(status);  \
    }

#define XLL_BODY_ANALYSIS(name)                                                            \
    XLL_EXPORT(name, XLOPER12 *map, XLOPER12 *grid, double top, double coefficients,       \
               double scratch)                                                             \
    {                                                                                      \
        rm_sht_grid g;                                                                     \
        size_t nm = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t lc = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_real(map, g_in, &nm) != 0 || load_grid(grid, &g) != 0) {                  \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(coefficients, XLL_MAX_COMPLEX, &lc) ||         \
            !to_length(scratch, XLL_MAX_CELLS, &ls)) {                                     \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_in, nm}, g, t, {g_c1, lc}, {g_scratch, ls}};       \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status == RM_SHT_OK) {                                                         \
            pack_complex(2U, 0U, g_c1, lc);                                                \
        }                                                                                  \
        return result_complex(status, lc);                                                 \
    }

#define XLL_BODY_SYNTH_U(name)                                                             \
    XLL_EXPORT(name, XLOPER12 *coefficients, XLOPER12 *std_dev, double top, XLOPER12 *grid, \
               double map, double uncertainty, double scratch)                             \
    {                                                                                      \
        rm_sht_grid g;                                                                     \
        size_t n = 0U;                                                                     \
        size_t ns = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t lm = 0U;                                                                    \
        size_t lu = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0 || load_real(std_dev, g_std, &ns) != 0 || \
            load_grid(grid, &g) != 0) {                                                    \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(map, XLL_MAX_CELLS / 2U, &lm) ||               \
            !to_size(uncertainty, &lu) || lu != lm || !to_length(scratch, XLL_MAX_CELLS, &ls)) { \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_c1, n}, {g_std, ns}, t, g, {g_values, lm},         \
                                     {g_extra, lu}, {g_scratch, ls}};                      \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        pack_real(2U, 0U, g_values, lm);                                                   \
        pack_real(2U, 1U, g_extra, lm);                                                    \
        return result_rows(lm, 2U);                                                        \
    }

#define XLL_BODY_ANALYSIS_U(name)                                                          \
    XLL_EXPORT(name, XLOPER12 *map, XLOPER12 *std_dev, XLOPER12 *grid, double top,         \
               double coefficients, double variance, double scratch)                       \
    {                                                                                      \
        rm_sht_grid g;                                                                     \
        size_t nm = 0U;                                                                    \
        size_t ns = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t lc = 0U;                                                                    \
        size_t lv = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_real(map, g_in, &nm) != 0 || load_real(std_dev, g_std, &ns) != 0 ||       \
            load_grid(grid, &g) != 0) {                                                    \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_size(top, &t) || !to_length(coefficients, XLL_MAX_COMPLEX, &lc) ||         \
            !to_size(variance, &lv) || lv != lc || !to_length(scratch, XLL_MAX_CELLS, &ls)) { \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {{g_in, nm}, {g_std, ns}, g, t, {g_c1, lc},            \
                                     {g_cv, lv}, {g_scratch, ls}};                         \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        pack_complex(5U, 0U, g_c1, lc);                                                    \
        pack_variance(5U, 2U, g_cv, lc);                                                   \
        return result_rows(lc, 5U);                                                        \
    }

#define XLL_BODY_SPIN_SYNTH(name)                                                          \
    XLL_EXPORT(name, double spin, XLOPER12 *coefficients, double top, double n_side,       \
               double map, double scratch)                                                 \
    {                                                                                      \
        int32_t s = 0;                                                                     \
        size_t n = 0U;                                                                     \
        size_t t = 0U;                                                                     \
        size_t side = 0U;                                                                  \
        size_t lm = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0) {                                   \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_int(spin, &s) || !to_size(top, &t) || !to_size(n_side, &side) ||           \
            !to_length(map, XLL_MAX_COMPLEX, &lm) || !to_length(scratch, XLL_MAX_CELLS, &ls)) { \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {s, {g_c1, n}, t, side, {g_c2, lm}, {g_scratch, ls}};  \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status == RM_SHT_OK) {                                                         \
            pack_complex(2U, 0U, g_c2, lm);                                                \
        }                                                                                  \
        return result_complex(status, lm);                                                 \
    }

#define XLL_BODY_SPIN_ANALYSIS(name)                                                       \
    XLL_EXPORT(name, double spin, XLOPER12 *map, double n_side, double top,                \
               double coefficients, double scratch)                                        \
    {                                                                                      \
        int32_t s = 0;                                                                     \
        size_t nm = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t side = 0U;                                                                  \
        size_t lc = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(map, g_c1, &nm) != 0) {                                           \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_int(spin, &s) || !to_size(top, &t) || !to_size(n_side, &side) ||           \
            !to_length(coefficients, XLL_MAX_COMPLEX, &lc) ||                              \
            !to_length(scratch, XLL_MAX_CELLS, &ls)) {                                     \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {s, {g_c1, nm}, side, t, {g_c2, lc}, {g_scratch, ls}}; \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status == RM_SHT_OK) {                                                         \
            pack_complex(2U, 0U, g_c2, lc);                                                \
        }                                                                                  \
        return result_complex(status, lc);                                                 \
    }

#define XLL_BODY_SPIN_REFINED(name)                                                        \
    XLL_EXPORT(name, double spin, XLOPER12 *map, double n_side, double top,                \
               double iterations, double coefficients, double buffers)                     \
    {                                                                                      \
        int32_t s = 0;                                                                     \
        size_t nm = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t side = 0U;                                                                  \
        size_t iter = 0U;                                                                  \
        size_t lc = 0U;                                                                    \
        size_t lb = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(map, g_c1, &nm) != 0) {                                           \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_int(spin, &s) || !to_size(top, &t) || !to_size(n_side, &side) ||           \
            !to_size(iterations, &iter) || !to_length(coefficients, XLL_MAX_COMPLEX, &lc) || \
            !to_length(buffers, XLL_MAX_COMPLEX, &lb)) {                                   \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {s, {g_c1, nm}, side, t, iter, {g_c2, lc},             \
                                     {g_c3, lb}, {g_c4, lb}, {g_scratch, lb}};             \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status == RM_SHT_OK) {                                                         \
            pack_complex(2U, 0U, g_c2, lc);                                                \
        }                                                                                  \
        return result_complex(status, lc);                                                 \
    }

#define XLL_BODY_SPIN_SYNTH_U(name)                                                        \
    XLL_EXPORT(name, double spin, XLOPER12 *coefficients, XLOPER12 *std_dev, double top,   \
               double n_side, double map, double variance, double scratch)                 \
    {                                                                                      \
        int32_t s = 0;                                                                     \
        size_t n = 0U;                                                                     \
        size_t ns = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t side = 0U;                                                                  \
        size_t lm = 0U;                                                                    \
        size_t lv = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(coefficients, g_c1, &n) != 0 || load_real(std_dev, g_std, &ns) != 0) { \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_int(spin, &s) || !to_size(top, &t) || !to_size(n_side, &side) ||           \
            !to_length(map, XLL_MAX_COMPLEX, &lm) || !to_size(variance, &lv) || lv != lm || \
            !to_length(scratch, XLL_MAX_CELLS, &ls)) {                                     \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {s, {g_c1, n}, {g_std, ns}, t, side, {g_c2, lm},       \
                                     {g_cv, lv}, {g_scratch, ls}};                         \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        pack_complex(5U, 0U, g_c2, lm);                                                    \
        pack_variance(5U, 2U, g_cv, lm);                                                   \
        return result_rows(lm, 5U);                                                        \
    }

#define XLL_BODY_SPIN_ANALYSIS_U(name)                                                     \
    XLL_EXPORT(name, double spin, XLOPER12 *map, XLOPER12 *std_dev, double n_side,         \
               double top, double coefficients, double variance, double scratch)           \
    {                                                                                      \
        int32_t s = 0;                                                                     \
        size_t nm = 0U;                                                                    \
        size_t ns = 0U;                                                                    \
        size_t t = 0U;                                                                     \
        size_t side = 0U;                                                                  \
        size_t lc = 0U;                                                                    \
        size_t lv = 0U;                                                                    \
        size_t ls = 0U;                                                                    \
        rm_sht_detail detail;                                                              \
        if (load_complex(map, g_c1, &nm) != 0 || load_real(std_dev, g_std, &ns) != 0) {    \
            return result_error(xlerrValue);                                               \
        }                                                                                  \
        if (!to_int(spin, &s) || !to_size(top, &t) || !to_size(n_side, &side) ||           \
            !to_length(coefficients, XLL_MAX_COMPLEX, &lc) || !to_size(variance, &lv) ||   \
            lv != lc || !to_length(scratch, XLL_MAX_CELLS, &ls)) {                         \
            return result_error(xlerrNum);                                                 \
        }                                                                                  \
        XLL_INIT_DETAIL(detail);                                                           \
        rm_sht_##name##_args args = {s, {g_c1, nm}, {g_std, ns}, side, t, {g_c2, lc},      \
                                     {g_cv, lv}, {g_scratch, ls}};                         \
        int32_t status = rm_sht_##name(args, &detail);                                     \
        if (status != RM_SHT_OK) {                                                         \
            return result_status(status);                                                  \
        }                                                                                  \
        pack_complex(5U, 0U, g_c2, lc);                                                    \
        pack_variance(5U, 2U, g_cv, lc);                                                   \
        return result_rows(lc, 5U);                                                        \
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
    xll_proc_union found;
    found.proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (found.proc == NULL) {
        return 0;
    }
    g_excel12v = (xll_excel12v_fn)found.generic;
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
