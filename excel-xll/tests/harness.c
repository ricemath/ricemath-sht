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

typedef XLOPER12 *(*fn_q1)(XLOPER12 *);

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
    fn_d2 grid_len = (fn_d2)find(xll, "xll_grid_scratch_len");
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
      check(grid_len != NULL && number_equal(((fn_qd1)grid_len)(make_box(&box, k_grid, 3U), 2.0), (double)out),
            "grid_scratch_len bits"); }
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
    }
    test_results_file(argv[2]);
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
