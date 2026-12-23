/* Console harness for the XLL. It plays the part of Excel: it exports MdCallBack12,
 * loads the XLL, calls xlAutoOpen and the UDFs, and compares with the C library.
 * Usage: harness.exe <xll> <fixture_results.tsv> <fixture dir> */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>

#include "ricemath_sht.h"
#include "udf_list.h"
#include "xll_abi.h"

#define MAX_REGISTERED 64U
#define TEXT_CAP 300U

typedef struct {
    char procedure[TEXT_CAP];
    char types[TEXT_CAP];
    char name[TEXT_CAP];
    int seen;
} registered;

static registered g_registered[MAX_REGISTERED];
static size_t g_registered_count;
static int g_failures;
static int g_checks;

static void check(int ok, const char *what)
{
    g_checks++;
    if (!ok) {
        g_failures++;
        (void)printf("FAIL: %s\n", what);
    }
}

static void copy_text(char *dest, const XLOPER12 *oper)
{
    size_t length = 0U;
    dest[0] = '\0';
    if (oper == NULL || (oper->xltype & 0x0FFFU) != xltypeStr || oper->val.str == NULL) {
        return;
    }
    length = (size_t)(uint16_t)oper->val.str[0];
    if (length >= TEXT_CAP) {
        length = TEXT_CAP - 1U;
    }
    for (size_t i = 0U; i < length; i++) {
        dest[i] = (char)oper->val.str[i + 1U];
    }
    dest[length] = '\0';
}

/* The call-back of the host. Excel12v of the XLL ends here. */
__declspec(dllexport) int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result);
__declspec(dllexport) int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result)
{
    static XCHAR module[] = {4, 'h', 'a', 'r', 'n'};
    switch (function) {
    case xlGetName:
        memset(result, 0, sizeof *result);
        result->xltype = xltypeStr;
        result->val.str = module;
        return xlretSuccess;
    case xlfRegister:
        if (count >= 4 && g_registered_count < MAX_REGISTERED) {
            registered *row = &g_registered[g_registered_count];
            copy_text(row->procedure, opers[1]);
            copy_text(row->types, opers[2]);
            copy_text(row->name, opers[3]);
            row->seen = 0;
            g_registered_count++;
        }
        memset(result, 0, sizeof *result);
        result->xltype = xltypeNum;
        result->val.num = 1.0;
        return xlretSuccess;
    case xlCoerce:
        if (count >= 1 && (opers[0]->xltype & 0x0FFFU) == xltypeMulti) {
            *result = *opers[0];
            result->xltype = xltypeMulti;
            return xlretSuccess;
        }
        return xlretFailed;
    case xlFree:
        return xlretSuccess;
    default:
        return xlretInvXlfn;
    }
}

typedef XLOPER12 *(*fn_d3)(double, double, double);
typedef XLOPER12 *(*fn_d1)(double);
typedef XLOPER12 *(*fn_q2)(XLOPER12 *, XLOPER12 *);

typedef union {
    FARPROC proc;
    void (*generic)(void);
} proc_union;

static void (*find(HMODULE xll, const char *name))(void)
{
    proc_union found;
    found.proc = GetProcAddress(xll, name);
    check(found.proc != NULL, name);
    return found.generic;
}

static int same_bits(double a, double b)
{
    uint64_t x = 0U;
    uint64_t y = 0U;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int is_error(const XLOPER12 *r, int32_t code)
{
    return r != NULL && r->xltype == xltypeErr && r->val.err == code;
}

/* The result is a rows x columns array equal to the expected values (column after column). */
static int is_multi(const XLOPER12 *r, int32_t rows, int32_t columns, const double *want)
{
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != rows ||
        r->val.array.columns != columns) {
        return 0;
    }
    for (int32_t i = 0; i < rows; i++) {
        for (int32_t j = 0; j < columns; j++) {
            const XLOPER12 *cell = &r->val.array.lparray[(i * columns) + j];
            if (cell->xltype != xltypeNum || !same_bits(cell->val.num, want[((size_t)j * (size_t)rows) + (size_t)i])) {
                return 0;
            }
        }
    }
    return 1;
}

static void test_registration(void)
{
#define EXPECT(name_, id_, shape_, types_, argnames_, help_)                            \
    {                                                                               \
        int found = 0;                                                              \
        for (size_t i = 0U; i < g_registered_count; i++) {                          \
            if (strcmp(g_registered[i].name, "SHT." id_) == 0) {                     \
                found++;                                                            \
                check(strcmp(g_registered[i].types, types_) == 0, "type text " id_);  \
                check(strcmp(g_registered[i].procedure, "xll_" #name_) == 0,         \
                      "procedure " id_);                                             \
            }                                                                       \
        }                                                                           \
        check(found == 1, "registered once: " id_);                                  \
        expected++;                                                                 \
    }
    size_t expected = 0U;
    XLL_UDF_LIST(EXPECT)
#undef EXPECT
    check(g_registered_count == expected, "no extra registration");
}

static void test_column(fn_d3 column)
{
    double want[8];
    rm_sht_detail detail;
    rm_sht_legendre_column_args args = {1U, 0.3, {want, 5U}};
    memset(&detail, 0, sizeof detail);
    check(rm_sht_legendre_column(args, &detail) == RM_SHT_OK, "C legendre_column");
    check(is_multi(column(1.0, 0.3, 5.0), 5, 1, want), "legendre_column bits");
    check(is_error(column(0.0, 2.0, 3.0), xlerrNum), "legendre_column cosine 2");
    check(is_error(column(1.5, 0.3, 5.0), xlerrNum), "legendre_column m 1.5");
    check(is_error(column(0.0, 0.3, 0.0), xlerrNum), "legendre_column count 0");
    check(is_error(column(9007199254740994.0, 0.3, 5.0), xlerrNum), "legendre_column m above 2^53");
}

static void test_scalar(fn_d3 scalar)
{
    double one = 0.0;
    rm_sht_detail detail;
    rm_sht_legendre_value_args args = {2U, 4U, 0.5, {&one, 1U}};
    const XLOPER12 *r = NULL;
    memset(&detail, 0, sizeof detail);
    check(rm_sht_legendre_value(args, &detail) == RM_SHT_OK, "C legendre_value");
    r = scalar(2.0, 4.0, 0.5);
    check(r != NULL && r->xltype == xltypeNum && same_bits(r->val.num, one), "legendre_value bits");
    check(is_error(scalar(5.0, 2.0, 0.5), xlerrNum), "legendre_value degree below m");
    check(is_error(scalar(-1.0, 2.0, 0.5), xlerrNum), "legendre_value m negative");
}

static void test_rings(fn_d1 rings)
{
    double want[10];
    rm_sht_detail detail;
    rm_sht_gauss_legendre_rings_args args = {{want, 5U}, {&want[5], 5U}};
    memset(&detail, 0, sizeof detail);
    check(rm_sht_gauss_legendre_rings(args, &detail) == RM_SHT_OK, "C gauss_legendre_rings");
    check(is_multi(rings(5.0), 5, 2, want), "gauss_legendre_rings bits");
    check(is_error(rings(0.0), xlerrNum), "gauss_legendre_rings count 0");
}

static void make_range(XLOPER12 *range, XLOPER12 *cells, int32_t columns)
{
    memset(range, 0, sizeof *range);
    range->xltype = xltypeMulti;
    range->val.array.lparray = cells;
    range->val.array.rows = 1;
    range->val.array.columns = columns;
    for (int32_t i = 0; i < columns; i++) {
        memset(&cells[i], 0, sizeof cells[i]);
        cells[i].xltype = xltypeNum;
    }
}

static void test_polar(fn_q2 polar)
{
    double want[4];
    rm_sht_detail detail;
    rm_sht_polar_result out;
    rm_sht_polar_args args = {{3.0, 4.0}, {0.01, 0.02, 0.001}, {&out, 1U}};
    XLOPER12 value[2];
    XLOPER12 variance[3];
    XLOPER12 vrange;
    XLOPER12 srange;
    memset(&detail, 0, sizeof detail);
    memset(&out, 0, sizeof out);
    make_range(&vrange, value, 2);
    make_range(&srange, variance, 3);
    value[0].val.num = 3.0;
    value[1].val.num = 4.0;
    variance[0].val.num = 0.01;
    variance[1].val.num = 0.02;
    variance[2].val.num = 0.001;
    check(rm_sht_polar(args, &detail) == RM_SHT_OK, "C polar");
    want[0] = out.amplitude;
    want[1] = out.amplitude_std_dev;
    want[2] = out.phase;
    want[3] = out.phase_std_dev;
    check(is_multi(polar(&vrange, &srange), 1, 4, want), "polar bits");
    value[0].val.num = 0.0;
    value[1].val.num = 0.0;
    check(is_error(polar(&vrange, &srange), xlerrNum), "polar zero value");
    srange.val.array.columns = 2;
    check(is_error(polar(&vrange, &srange), xlerrValue), "polar wrong variance length");
}

static void test_udfs(HMODULE xll)
{
    fn_d3 column = (fn_d3)find(xll, "xll_legendre_column");
    fn_d3 scalar = (fn_d3)find(xll, "xll_legendre_value");
    fn_d1 rings = (fn_d1)find(xll, "xll_gauss_legendre_rings");
    fn_q2 polar = (fn_q2)find(xll, "xll_polar");
    if (column == NULL || scalar == NULL || rings == NULL || polar == NULL) {
        return;
    }
    test_column(column);
    test_scalar(scalar);
    test_rings(rings);
    test_polar(polar);
}


#include "replay.c" // NOLINT(bugprone-suspicious-include): the replay is a part of this harness

/* Every C export of ricemath_sht.h in scope (f64, no call-back) needs a UDF row. */
#define EXPORT_LIST(E)                                                                    \
    E(gauss_legendre_rings) E(legendre_column) E(legendre_value) E(ring_weights)          \
    E(coefficient_index) E(synthesis_at) E(synthesis) E(analysis) E(synthesis_u)          \
    E(analysis_u) E(wigner_d) E(rotate) E(rotate_u) E(power_spectrum) E(power_spectrum_u) \
    E(spin_column) E(spin_value) E(equal_area_rings) E(spin_scratch_len)                  \
    E(equal_area_pixels) E(spin_coefficient_index) E(spin_synthesis) E(spin_analysis)     \
    E(spin_analysis_refined) E(spin_synthesis_u) E(spin_analysis_u) E(polar)              \
    E(grid_scratch_len)

static void test_exports(void)
{
    char message[TEXT_CAP];
#define EXPORT_CHECK(name_)                                                            \
    (void)snprintf(message, sizeof message, "export rm_sht_" #name_ " has no UDF row"); \
    check(is_registered(#name_), message);
    EXPORT_LIST(EXPORT_CHECK)
#undef EXPORT_CHECK
}

/* ---- one valid input for each new UDF: the UDF gives the bits of the C library ---- */

#define MAX_RANGE 64U
typedef struct {
    XLOPER12 range;
    XLOPER12 cells[MAX_RANGE];
} range_box;

static XLOPER12 *make_box(range_box *box, const double *values, size_t count)
{
    make_range(&box->range, box->cells, (int32_t)count);
    for (size_t i = 0U; i < count; i++) {
        box->cells[i].val.num = values[i];
    }
    return &box->range;
}

/* The result is a row-major array of rows x columns equal to the expected values. */
static int rows_equal(const XLOPER12 *r, size_t rows, size_t columns, const double *want)
{
    if (r == NULL || r->xltype != xltypeMulti || (size_t)r->val.array.rows != rows ||
        (size_t)r->val.array.columns != columns) {
        return 0;
    }
    for (size_t i = 0U; i < rows * columns; i++) {
        if (r->val.array.lparray[i].xltype != xltypeNum ||
            !same_bits(r->val.array.lparray[i].val.num, want[i])) {
            return 0;
        }
    }
    return 1;
}

static int number_equal(const XLOPER12 *r, double want)
{
    return r != NULL && r->xltype == xltypeNum && same_bits(r->val.num, want);
}

typedef XLOPER12 *(*fn_qd1)(XLOPER12 *, double);
typedef XLOPER12 *(*fn_qd5q)(XLOPER12 *, double, XLOPER12 *, double, double);

static const double k_coef[12] = {1.0, 0.0, 0.5, 0.0, -0.75, 0.0, 0.3, -0.2, 0.1, 0.4, -0.6, 0.7};
static const double k_std[12] = {0.1, 0.2, 0.1, 0.2, 0.1, 0.2, 0.1, 0.2, 0.1, 0.2, 0.1, 0.2};
static const double k_grid[3] = {0.0, 3.0, 5.0};

static void flat_complex(double *dst, const rm_sht_complex *src, size_t n)
{
    for (size_t i = 0U; i < n; i++) {
        dst[2U * i] = src[i].re;
        dst[(2U * i) + 1U] = src[i].im;
    }
}

static void flat_five(double *dst, const rm_sht_complex *src, const rm_sht_complexvariance *var, size_t n)
{
    for (size_t i = 0U; i < n; i++) {
        dst[5U * i] = src[i].re;
        dst[(5U * i) + 1U] = src[i].im;
        dst[(5U * i) + 2U] = var[i].re;
        dst[(5U * i) + 3U] = var[i].im;
        dst[(5U * i) + 4U] = var[i].covariance;
    }
}

static void test_sizes(HMODULE xll)
{
    rm_sht_detail detail;
    size_t out = 0U;
    range_box box;
    rm_sht_grid grid = {0, 3U, 5U};
    fn_d1 pixels = (fn_d1)find(xll, "xll_equal_area_pixels");
    fn_d1 spin_len = (fn_d1)find(xll, "xll_spin_scratch_len");
    fn_d3 index = (fn_d3)find(xll, "xll_coefficient_index");
    fn_d3 spin_index = (fn_d3)find(xll, "xll_spin_coefficient_index");
    fn_qd1 grid_len = (fn_qd1)find(xll, "xll_grid_scratch_len");
    memset(&detail, 0, sizeof detail);
    { rm_sht_equal_area_pixels_args a = {2U, {&out, 1U}};
      check(rm_sht_equal_area_pixels(a, &detail) == RM_SHT_OK, "C equal_area_pixels");
      check(pixels != NULL && number_equal(pixels(2.0), (double)out), "equal_area_pixels bits"); }
    { rm_sht_spin_scratch_len_args a = {2U, {&out, 1U}};
      check(rm_sht_spin_scratch_len(a, &detail) == RM_SHT_OK, "C spin_scratch_len");
      check(spin_len != NULL && number_equal(spin_len(2.0), (double)out), "spin_scratch_len bits"); }
    { rm_sht_coefficient_index_args a = {2U, 2U, 1U, {&out, 1U}};
      check(rm_sht_coefficient_index(a, &detail) == RM_SHT_OK, "C coefficient_index");
      check(index != NULL && number_equal(index(2.0, 2.0, 1.0), (double)out), "coefficient_index bits"); }
    { rm_sht_spin_coefficient_index_args a = {2U, 2U, -1, {&out, 1U}};
      check(rm_sht_spin_coefficient_index(a, &detail) == RM_SHT_OK, "C spin_coefficient_index");
      check(spin_index != NULL && number_equal(spin_index(2.0, 2.0, -1.0), (double)out),
            "spin_coefficient_index bits"); }
    { rm_sht_grid_scratch_len_args a = {grid, 2U, {&out, 1U}};
      check(rm_sht_grid_scratch_len(a, &detail) == RM_SHT_OK, "C grid_scratch_len");
      check(grid_len != NULL && number_equal(grid_len(make_box(&box, k_grid, 3U), 2.0), (double)out),
            "grid_scratch_len bits"); }
}

static void test_simple(HMODULE xll)
{
    rm_sht_detail detail;
    double want[64];
    double both[8];
    double one = 0.0;
    range_box box;
    range_box box2;
    rm_sht_complex c[6];
    rm_sht_grid ring_grid = {1, 4U, 0U};
    const double kind[3] = {1.0, 4.0, 0.0};
    fn_d3 wigner = (fn_d3)find(xll, "xll_wigner_d");
    fn_d4 spin_value = (fn_d4)find(xll, "xll_spin_value");
    fn_d4 spin_column = (fn_d4)find(xll, "xll_spin_column");
    fn_d2 equal_area = (fn_d2)find(xll, "xll_equal_area_rings");
    fn_qd2 power = (fn_qd2)find(xll, "xll_power_spectrum");
    fn_qd3 at = (fn_qd3)find(xll, "xll_synthesis_at");
    fn_qd2 weights = (fn_qd2)find(xll, "xll_ring_weights");
    memset(&detail, 0, sizeof detail);
    for (size_t i = 0U; i < 6U; i++) {
        c[i].re = k_coef[2U * i];
        c[i].im = k_coef[(2U * i) + 1U];
    }
    { rm_sht_wigner_d_args a = {2U, 0.7, {want, 25U}};
      check(rm_sht_wigner_d(a, &detail) == RM_SHT_OK, "C wigner_d");
      check(wigner != NULL && rows_equal(wigner(2.0, 0.7, 25.0), 25U, 1U, want), "wigner_d bits"); }
    { rm_sht_spin_value_args a = {2, 1, 3U, 0.8, {&one, 1U}};
      check(rm_sht_spin_value(a, &detail) == RM_SHT_OK, "C spin_value");
      check(spin_value != NULL && number_equal(spin_value(2.0, 1.0, 3.0, 0.8), one), "spin_value bits"); }
    { rm_sht_spin_column_args a = {2, 1, 0.8, {want, 5U}};
      check(rm_sht_spin_column(a, &detail) == RM_SHT_OK, "C spin_column");
      check(spin_column != NULL && rows_equal(spin_column(2.0, 1.0, 0.8, 5.0), 5U, 1U, want), "spin_column bits"); }
    { rm_sht_equal_area_rings_args a = {1U, {want, 9U}};
      check(rm_sht_equal_area_rings(a, &detail) == RM_SHT_OK, "C equal_area_rings");
      check(equal_area != NULL && rows_equal(equal_area(1.0, 9.0), 3U, 3U, want), "equal_area_rings bits"); }
    { rm_sht_power_spectrum_args a = {{c, 6U}, 2U, {want, 3U}};
      check(rm_sht_power_spectrum(a, &detail) == RM_SHT_OK, "C power_spectrum");
      check(power != NULL && rows_equal(power(make_box(&box, k_coef, 12U), 2.0, 3.0), 3U, 1U, want), "power_spectrum bits"); }
    { rm_sht_synthesis_at_args a = {{c, 6U}, 2U, 0.4, 0.3, {&one, 1U}};
      check(rm_sht_synthesis_at(a, &detail) == RM_SHT_OK, "C synthesis_at");
      check(at != NULL && number_equal(at(make_box(&box, k_coef, 12U), 2.0, 0.4, 0.3), one), "synthesis_at bits"); }
    { rm_sht_ring_weights_args a = {ring_grid, {want, 4U}, {&want[4], 4U}};
      check(rm_sht_ring_weights(a, &detail) == RM_SHT_OK, "C ring_weights");
      for (size_t i = 0U; i < 4U; i++) {
          both[2U * i] = want[i];
          both[(2U * i) + 1U] = want[4U + i];
      }
      check(weights != NULL && rows_equal(weights(make_box(&box2, kind, 3U), 4.0, 4.0), 4U, 2U, both), "ring_weights bits"); }
}

static void test_transforms(HMODULE xll)
{
    rm_sht_detail detail;
    rm_sht_complex c[6];
    rm_sht_complex rotated[6];
    double flat[64];
    double map[15];
    double scratch[256];
    size_t scratch_len = 0U;
    range_box box;
    range_box box2;
    rm_sht_grid g = {0, 3U, 5U};
    fn_qd5 rotate = (fn_qd5)find(xll, "xll_rotate");
    fn_qd5q synth = (fn_qd5q)find(xll, "xll_synthesis");
    memset(&detail, 0, sizeof detail);
    for (size_t i = 0U; i < 6U; i++) {
        c[i].re = k_coef[2U * i];
        c[i].im = k_coef[(2U * i) + 1U];
        rotated[i] = c[i];
    }
    { rm_sht_rotate_args a = {{rotated, 6U}, 2U, 0.3, 0.7, -0.4, {scratch, 31U}};
      check(rm_sht_rotate(a, &detail) == RM_SHT_OK, "C rotate");
      flat_complex(flat, rotated, 6U);
      check(rotate != NULL && rows_equal(rotate(make_box(&box, k_coef, 12U), 2.0, 0.3, 0.7, -0.4, 31.0), 6U, 2U, flat), "rotate bits"); }
    { rm_sht_grid_scratch_len_args a = {g, 2U, {&scratch_len, 1U}};
      check(rm_sht_grid_scratch_len(a, &detail) == RM_SHT_OK && scratch_len <= 256U, "C grid scratch for synthesis"); }
    { rm_sht_synthesis_args a = {{c, 6U}, 2U, g, {map, 15U}, {scratch, scratch_len}};
      check(rm_sht_synthesis(a, &detail) == RM_SHT_OK, "C synthesis");
      check(synth != NULL && rows_equal(synth(make_box(&box, k_coef, 12U), 2.0, make_box(&box2, k_grid, 3U), 15.0, (double)scratch_len), 15U, 1U, map), "synthesis bits"); }
}

typedef XLOPER12 *(*fn_synth_u)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *, double, double, double);
typedef XLOPER12 *(*fn_analysis)(XLOPER12 *, XLOPER12 *, double, double, double);
typedef XLOPER12 *(*fn_analysis_u)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double);

/* analysis, synthesis_u and analysis_u: one valid input each, the UDF gives the C bits. */
static void test_uncertainty(HMODULE xll)
{
    rm_sht_detail detail;
    rm_sht_complex c[6];
    rm_sht_complex back[6];
    rm_sht_complexvariance var[6];
    double map[15];
    double sigma[15];
    double unc[15];
    double flat[64];
    double scratch[256];
    range_box box_c;
    range_box box_s;
    range_box box_g;
    range_box box_m;
    rm_sht_grid g = {0, 3U, 5U};
    fn_analysis analysis = (fn_analysis)find(xll, "xll_analysis");
    fn_synth_u synth_u = (fn_synth_u)find(xll, "xll_synthesis_u");
    fn_analysis_u analysis_u = (fn_analysis_u)find(xll, "xll_analysis_u");
    memset(&detail, 0, sizeof detail);
    for (size_t i = 0U; i < 6U; i++) {
        c[i].re = k_coef[2U * i];
        c[i].im = k_coef[(2U * i) + 1U];
    }
    for (size_t i = 0U; i < 15U; i++) {
        sigma[i] = 0.05;
    }
    { rm_sht_synthesis_u_args a = {{c, 6U}, {k_std, 12U}, 2U, g, {map, 15U}, {unc, 15U}, {scratch, 256U}};
      check(rm_sht_synthesis_u(a, &detail) == RM_SHT_OK, "C synthesis_u");
      for (size_t i = 0U; i < 15U; i++) {
          flat[2U * i] = map[i];
          flat[(2U * i) + 1U] = unc[i];
      }
      check(synth_u != NULL &&
                rows_equal(synth_u(make_box(&box_c, k_coef, 12U), make_box(&box_s, k_std, 12U), 2.0,
                                   make_box(&box_g, k_grid, 3U), 15.0, 15.0, 256.0), 15U, 2U, flat),
            "synthesis_u bits"); }
    { rm_sht_analysis_args a = {{map, 15U}, g, 2U, {back, 6U}, {scratch, 256U}};
      check(rm_sht_analysis(a, &detail) == RM_SHT_OK, "C analysis");
      flat_complex(flat, back, 6U);
      check(analysis != NULL &&
                rows_equal(analysis(make_box(&box_m, map, 15U), make_box(&box_g, k_grid, 3U), 2.0, 6.0, 256.0),
                           6U, 2U, flat),
            "analysis bits"); }
    { rm_sht_analysis_u_args a = {{map, 15U}, {sigma, 15U}, g, 2U, {back, 6U}, {var, 6U}, {scratch, 256U}};
      check(rm_sht_analysis_u(a, &detail) == RM_SHT_OK, "C analysis_u");
      flat_five(flat, back, var, 6U);
      check(analysis_u != NULL &&
                rows_equal(analysis_u(make_box(&box_m, map, 15U), make_box(&box_s, sigma, 15U),
                                      make_box(&box_g, k_grid, 3U), 2.0, 6.0, 6.0, 256.0),
                           6U, 5U, flat),
            "analysis_u bits"); }
}

static void test_results_file(const char *path)
{
    char line[512];
    int end = 0;
    FILE *file = fopen(path, "r");
    check(file != NULL, "results file opens");
    if (file == NULL) {
        return;
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        if (strncmp(line, "END\t", 4U) == 0) {
            end = 1;
        }
    }
    (void)fclose(file);
    check(end == 1, "results file has an END line");
}

int main(int argc, char **argv)
{
    HMODULE xll = NULL;
    int (*auto_open)(void) = NULL;
    if (argc < 4) {
        (void)fprintf(stderr, "usage: harness.exe <xll> <results.tsv> <fixture dir>\n");
        return 2;
    }
    xll = LoadLibraryA(argv[1]);
    if (xll == NULL) {
        (void)fprintf(stderr, "FAIL: cannot load %s (error %lu)\n", argv[1], GetLastError());
        return 1;
    }
    auto_open = (int (*)(void))find(xll, "xlAutoOpen");
    if (auto_open != NULL) {
        check(auto_open() == 1, "xlAutoOpen returns 1");
        test_registration();
        test_udfs(xll);
        test_exports();
        test_sizes(xll);
        test_simple(xll);
        test_transforms(xll);
        test_uncertainty(xll);
        test_replay(xll, argv[2]);
    }
    test_results_file(argv[2]);
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
