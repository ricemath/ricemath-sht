/* Tests of the UDFs for Wigner, Gaunt, mask, vector and Laplacian functions.
 * This file is part of the harness: harness.c includes it after docs.c.
 * 1. Replay of tests/fixtures/wigner.tsv, masked.tsv and vector.tsv at the tolerance of the Rust tests.
 * 2. Shapes, uncertainty forms and one invalid input for each UDF.
 * 3. Coverage: each double-precision export of capi/include/ricemath_sht.h has a UDF row,
 *    except the names in g_cover_exceptions, each with its reason. */

#define NEW_LINE 65536U
#define NEW_CELLS 8192U
#define NEW_SLOTS 4U
#define NEW_HEADER "capi/include/ricemath_sht.h"

typedef XLOPER12 *(*fn_n_d6)(double, double, double, double, double, double);
typedef XLOPER12 *(*fn_n_d4)(double, double, double, double);
typedef XLOPER12 *(*fn_n_d3)(double, double, double);
typedef XLOPER12 *(*fn_n_q2)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*fn_n_qd)(XLOPER12 *, double);
typedef XLOPER12 *(*fn_n_qdq)(XLOPER12 *, double, XLOPER12 *);
typedef XLOPER12 *(*fn_n_qd3)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(*fn_n_qq3)(XLOPER12 *, XLOPER12 *, double, double, double);
typedef XLOPER12 *(*fn_n_qq4)(XLOPER12 *, XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(*fn_n_qqd4)(XLOPER12 *, XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(*fn_n_qqq)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double);
typedef XLOPER12 *(*fn_n_qdd)(XLOPER12 *, double, double);

static char g_nline[NEW_LINE];
static XLOPER12 g_ncells[NEW_SLOTS][NEW_CELLS];
static XLOPER12 g_nrange[NEW_SLOTS];
static double g_nwant[NEW_CELLS];
static double g_nargs[NEW_CELLS];
static double g_nlist[NEW_SLOTS][NEW_CELLS];
static unsigned long g_new_differences;

/* A 1 x count range over the numbers. The slot picks one of four buffers. */
static XLOPER12 *nrange(size_t slot, const double *values, size_t count)
{
    if (count > NEW_CELLS) {
        count = NEW_CELLS;
    }
    make_range(&g_nrange[slot], g_ncells[slot], (int32_t)count);
    for (size_t i = 0U; i < count; i++) {
        g_ncells[slot][i].val.num = values[i];
    }
    return &g_nrange[slot];
}

/* Numbers of a text like "1,2,3". Returns the count. */
static size_t parse_numbers(const char *text, double *out, size_t capacity)
{
    size_t count = 0U;
    char *end = NULL;
    while (count < capacity && *text != '\0') {
        out[count++] = strtod(text, &end);
        if (end == text) {
            return 0U;
        }
        if (*end != ',') {
            break;
        }
        text = end + 1;
    }
    return count;
}

static void new_near(double got, double want, double tolerance, const char *name)
{
    const double scale = 1.0;
    if (!(fabs(got - want) <= tolerance * scale)) {
        g_new_differences++;
        if (g_new_differences <= 10U) {
            (void)printf("new UDF difference: %s: %.17g vs %.17g\n", name, got, want);
        }
    }
}

/* A copy of a result: the UDFs share one result buffer, so a later call overwrites an earlier result. */
typedef struct {
    int32_t type;
    int32_t rows;
    int32_t columns;
    double cells[NEW_CELLS];
} snapshot;

static snapshot g_snap[2];

static const snapshot *take(size_t slot, const XLOPER12 *r)
{
    snapshot *s = &g_snap[slot];
    s->type = r == NULL ? -1 : (int32_t)r->xltype;
    s->rows = 0;
    s->columns = 0;
    if (r != NULL && r->xltype == xltypeMulti) {
        const size_t total = (size_t)r->val.array.rows * (size_t)r->val.array.columns;
        s->rows = r->val.array.rows;
        s->columns = r->val.array.columns;
        for (size_t i = 0U; i < total && i < NEW_CELLS; i++) {
            s->cells[i] = r->val.array.lparray[i].val.num;
        }
    } else if (r != NULL && r->xltype == xltypeNum) {
        s->cells[0] = r->val.num;
    } else if (r != NULL && r->xltype == xltypeErr) {
        s->cells[0] = (double)r->val.err;
    }
    return s;
}

static double snap_cell(const snapshot *s, size_t row, size_t column)
{
    if (s->type != (int32_t)xltypeMulti || (size_t)s->columns <= column || (size_t)s->rows <= row) {
        return HUGE_VAL;
    }
    return s->cells[(row * (size_t)s->columns) + column];
}

static double result_cell(const XLOPER12 *r, size_t row, size_t column, size_t columns)
{
    if (r == NULL || r->xltype != xltypeMulti || (size_t)r->val.array.columns != columns) {
        return HUGE_VAL;
    }
    return r->val.array.lparray[(row * columns) + column].val.num;
}

/* Reads the next data row of a fixture: four fields. Returns 0 at the end. */
static int next_row(FILE *file, char **field)
{
    while (fgets(g_nline, (int)sizeof g_nline, file) != NULL) {
        char *at = g_nline;
        if (g_nline[0] == '#' || strncmp(g_nline, "function", 8U) == 0) {
            continue;
        }
        g_nline[strcspn(g_nline, "\r\n")] = '\0';
        for (size_t i = 0U; i < 4U; i++) {
            field[i] = at;
            at = strchr(at, i < 3U ? '\t' : '\0');
            if (at != NULL && *at == '\t') {
                *at++ = '\0';
            }
        }
        field[3][strcspn(field[3], "\t")] = '\0';
        return 1;
    }
    return 0;
}

static size_t parse_semicolons(const char *text, double *out, size_t capacity)
{
    size_t count = 0U;
    const char *at = text;
    char *end = NULL;
    while (count < capacity && *at != '\0') {
        out[count++] = strtod(at, &end);
        at = *end == ';' ? end + 1 : end;
        if (end == at && *at != '\0') {
            break;
        }
    }
    return count;
}

/* The exact value of a w3j_exact row: sign, then the root of a fraction like "+3/91". */
static double exact_3j(const char *text)
{
    const double sign = text[0] == '-' ? -1.0 : 1.0;
    char *slash = NULL;
    const double top = strtod(&text[1], &slash);
    const double bottom = strtod(slash + 1, NULL);
    return sign * sqrt(top / bottom);
}

static void replay_wigner(HMODULE xll, const char *dir)
{
    char path[512];
    char *field[4];
    size_t rows = 0U;
    fn_n_d6 w3j = (fn_n_d6)find(xll, "xll_wigner_3j");
    fn_n_d6 cg = (fn_n_d6)find(xll, "xll_clebsch_gordan");
    fn_n_d6 gaunt = (fn_n_d6)find(xll, "xll_gaunt");
    fn_n_d4 all = (fn_n_d4)find(xll, "xll_wigner_3j_all");
    fn_n_d4 range = (fn_n_d4)find(xll, "xll_wigner_3j_range");
    FILE *file = NULL;
    (void)snprintf(path, sizeof path, "%s/wigner.tsv", dir);
    file = fopen(path, "r");
    check(file != NULL, "new UDFs: wigner.tsv opens");
    if (file == NULL || w3j == NULL || cg == NULL || gaunt == NULL || all == NULL || range == NULL) {
        return;
    }
    while (next_row(file, field) != 0) {
        const size_t n = parse_semicolons(field[1], g_nargs, 8U);
        const char *kind = field[0];
        rows++;
        if (strcmp(kind, "w3j_all") == 0 && n == 4U) {
            const size_t want = parse_numbers(field[3], g_nwant, NEW_CELLS);
            const snapshot *r = take(0U, all(g_nargs[0], g_nargs[1], g_nargs[2], g_nargs[3]));
            const snapshot *c = take(1U, range(g_nargs[0], g_nargs[1], g_nargs[2], g_nargs[3]));
            check(r->type == (int32_t)xltypeMulti && (size_t)r->rows == want && r->columns == 2, "wigner_3j_all: rows");
            check(c->type == (int32_t)xltypeMulti && snap_cell(c, 0U, 1U) == (double)want, "wigner_3j_range: count");
            for (size_t i = 0U; r->type == (int32_t)xltypeMulti && i < want && i < (size_t)r->rows; i++) {
                new_near(snap_cell(r, i, 1U), g_nwant[i], 1e-14, "wigner_3j_all");
                new_near(snap_cell(r, i, 0U), snap_cell(c, 0U, 0U) + (double)i, 0.0, "wigner_3j_all j3");
            }
        } else if (n == 6U) {
            const XLOPER12 *r = NULL;
            double want = 0.0;
            if (strcmp(kind, "cg") == 0) {
                r = cg(g_nargs[0], g_nargs[1], g_nargs[2], g_nargs[3], g_nargs[4], g_nargs[5]);
                want = strtod(field[3], NULL);
            } else if (strcmp(kind, "gaunt") == 0) {
                r = gaunt(g_nargs[0], g_nargs[1], g_nargs[2], g_nargs[3], g_nargs[4], g_nargs[5]);
                want = strtod(field[3], NULL);
            } else {
                r = w3j(g_nargs[0], g_nargs[1], g_nargs[2], g_nargs[3], g_nargs[4], g_nargs[5]);
                want = strcmp(kind, "w3j_exact") == 0 ? exact_3j(field[3]) : strtod(field[3], NULL);
            }
            if (r == NULL || r->xltype != xltypeNum) {
                g_new_differences++;
                (void)printf("new UDF difference: %s: no number\n", kind);
            } else {
                new_near(r->val.num, want, 1e-14, kind);
            }
        } else {
            g_new_differences++;
        }
    }
    (void)fclose(file);
    check(rows > 300U, "new UDFs: wigner.tsv rows replayed");
}

static void replay_masked(HMODULE xll, const char *dir)
{
    char path[512];
    char *field[4];
    size_t rows = 0U;
    fn_n_d3 spectrum = (fn_n_d3)find(xll, "xll_apodised_cap_spectrum");
    fn_n_qd coupling = (fn_n_qd)find(xll, "xll_mask_coupling");
    fn_n_qdq decouple = (fn_n_qdq)find(xll, "xll_decouple");
    FILE *file = NULL;
    (void)snprintf(path, sizeof path, "%s/masked.tsv", dir);
    file = fopen(path, "r");
    check(file != NULL, "new UDFs: masked.tsv opens");
    if (file == NULL || spectrum == NULL || coupling == NULL || decouple == NULL) {
        return;
    }
    while (next_row(file, field) != 0) {
        const size_t want = parse_numbers(field[3], g_nwant, NEW_CELLS);
        char *at = field[1];
        const XLOPER12 *r = NULL;
        rows++;
        if (strcmp(field[0], "mask_w") == 0) {
            const size_t n = parse_semicolons(at, g_nargs, 3U);
            r = n == 3U ? spectrum(g_nargs[0], g_nargs[1], g_nargs[2]) : NULL;
            check(r != NULL && r->xltype == xltypeMulti && (size_t)r->val.array.rows == want, "apodised_cap_spectrum rows");
            for (size_t i = 0U; r != NULL && r->xltype == xltypeMulti && i < want && i < (size_t)r->val.array.rows; i++) {
                new_near(result_cell(r, i, 0U, 1U), g_nwant[i], 1e-10, "apodised_cap_spectrum");
            }
        } else if (strcmp(field[0], "mask_m") == 0) {
            const double top = strtod(at, &at);
            const size_t nw = parse_numbers(at + 1, g_nlist[0], NEW_CELLS);
            r = coupling(nrange(0U, g_nlist[0], nw), top);
            check(r != NULL && r->xltype == xltypeMulti && (size_t)r->val.array.rows * (size_t)r->val.array.columns == want, "mask_coupling cells");
            for (size_t i = 0U; r != NULL && r->xltype == xltypeMulti && i < want && i < (size_t)r->val.array.rows * (size_t)r->val.array.columns; i++) {
                new_near(r->val.array.lparray[i].val.num, g_nwant[i], 1e-12, "mask_coupling");
            }
        } else if (strcmp(field[0], "mask_solve") == 0) {
            const double n = strtod(at, &at);
            size_t nk = parse_numbers(at + 1, g_nlist[0], NEW_CELLS);
            const char *semi = strchr(at + 1, ';');
            size_t nc = semi != NULL ? parse_numbers(semi + 1, g_nlist[1], NEW_CELLS) : 0U;
            r = decouple(nrange(0U, g_nlist[0], nk), n, nrange(1U, g_nlist[1], nc));
            check(r != NULL && r->xltype == xltypeMulti && (size_t)r->val.array.rows == want, "decouple rows");
            for (size_t i = 0U; r != NULL && r->xltype == xltypeMulti && i < want && i < (size_t)r->val.array.rows; i++) {
                new_near(result_cell(r, i, 0U, 1U), g_nwant[i], 1e-13, "decouple");
            }
        }
    }
    (void)fclose(file);
    check(rows == 10U, "new UDFs: masked.tsv rows replayed");
}

/* A unit coefficient of degree l and order m (re = 1) in a list of top = l. */
static size_t unit_coefficients(size_t l, size_t m, double *out)
{
    size_t index = 0U;
    size_t count = 0U;
    rm_sht_detail detail;
    rm_sht_coefficient_index_args a = {l, l, m, {&index, 1U}};
    rm_sht_coefficient_index_args b = {l, l, 0U, {&count, 1U}};
    memset(&detail, 0, sizeof detail);
    (void)rm_sht_coefficient_index(a, &detail);
    (void)b;
    count = ((l + 1U) * (l + 2U)) / 2U;
    memset(out, 0, 2U * count * sizeof out[0]);
    out[2U * index] = 1.0;
    return count;
}

static void replay_vector(HMODULE xll, const char *dir)
{
    char path[512];
    char *field[4];
    size_t rows = 0U;
    fn_n_qd3 gradient = (fn_n_qd3)find(xll, "xll_gradient_field");
    fn_n_qdd laplacian = (fn_n_qdd)find(xll, "xll_laplacian");
    fn_n_qdd inverse = (fn_n_qdd)find(xll, "xll_inverse_laplacian");
    fn_n_qd3 smooth = (fn_n_qd3)find(xll, "xll_gaussian_smooth");
    FILE *file = NULL;
    (void)snprintf(path, sizeof path, "%s/vector.tsv", dir);
    file = fopen(path, "r");
    check(file != NULL, "new UDFs: vector.tsv opens");
    if (file == NULL || gradient == NULL || laplacian == NULL || inverse == NULL || smooth == NULL) {
        return;
    }
    while (next_row(file, field) != 0) {
        const size_t n = parse_semicolons(field[1], g_nargs, 4U);
        const size_t want = parse_numbers(field[3], g_nwant, NEW_CELLS);
        rows++;
        if (strcmp(field[0], "vector_gradient") == 0 && n == 4U) {
            const size_t count = unit_coefficients((size_t)g_nargs[0], (size_t)g_nargs[1], g_nlist[0]);
            const XLOPER12 *r = gradient(nrange(0U, g_nlist[0], 2U * count), g_nargs[0], g_nargs[3], g_nargs[2]);
            const size_t pixels = r != NULL && r->xltype == xltypeMulti ? (size_t)r->val.array.rows : 0U;
            check(2U * pixels == want, "gradient_field pixels");
            for (size_t i = 0U; i < pixels && 2U * pixels == want; i++) {
                new_near(result_cell(r, i, 0U, 2U), g_nwant[i], 4096.0 * 2.220446049250313e-16, "gradient_field north");
                new_near(result_cell(r, i, 1U, 2U), g_nwant[pixels + i], 4096.0 * 2.220446049250313e-16, "gradient_field east");
            }
        } else if (strcmp(field[0], "laplacian_scalar") == 0 && n == 4U) {
            const size_t l = (size_t)g_nargs[0];
            const size_t count = unit_coefficients(l, (size_t)g_nargs[1], g_nlist[0]);
            const XLOPER12 *r = laplacian(nrange(0U, g_nlist[0], 2U * count), g_nargs[0], g_nargs[3]);
            const double first = g_nlist[0][0];
            size_t at = 0U;
            for (size_t i = 0U; i < count; i++) {
                at = g_nlist[0][2U * i] == 1.0 ? i : at;
            }
            (void)first;
            new_near(result_cell(r, at, 0U, 2U), -((double)l * ((double)l + 1.0)) / (g_nargs[3] * g_nargs[3]), 1e-14, "laplacian");
            if (l > 0U) {
                const XLOPER12 *back = NULL;
                for (size_t i = 0U; i < count; i++) {
                    g_nlist[1][2U * i] = result_cell(r, i, 0U, 2U);
                    g_nlist[1][(2U * i) + 1U] = result_cell(r, i, 1U, 2U);
                }
                back = inverse(nrange(1U, g_nlist[1], 2U * count), g_nargs[0], g_nargs[3]);
                new_near(result_cell(back, at, 0U, 2U), 1.0, 1e-14, "inverse_laplacian");
            }
        } else if (strcmp(field[0], "smooth_factor") == 0 && n == 3U && want == 1U) {
            const size_t l = (size_t)g_nargs[0];
            const size_t count = unit_coefficients(l, 0U, g_nlist[0]);
            const XLOPER12 *r = NULL;
            size_t at = 0U;
            for (size_t i = 0U; i < count; i++) {
                at = g_nlist[0][2U * i] == 1.0 ? i : at;
            }
            r = smooth(nrange(0U, g_nlist[0], 2U * count), g_nargs[0], g_nargs[1], g_nargs[2]);
            new_near(result_cell(r, at, 0U, 2U), g_nwant[0], 4096.0 * 2.220446049250313e-16, "gaussian_smooth");
        }
    }
    (void)fclose(file);
    check(rows == 27U, "new UDFs: vector.tsv rows replayed");
}

static int first_is_error(const XLOPER12 *r, int32_t code)
{
    return is_error(r, code);
}

/* One invalid input for each new UDF: the caller gets #NUM! for an invalid value, #VALUE! for a bad range. */
static void test_new_invalid(HMODULE xll)
{
    double ones[16];
    double wind[12];
    double coef[12];
    double minus[1] = {-1.0};
    double std_bad[6];
    double edges_bad[2] = {3.0, 1.0};
    double edges_far[2] = {0.0, 5.0};
    double two[2] = {1.0, 2.0};
    double three[3] = {1.0, 2.0, 3.0};
    fn_n_d6 w3j = (fn_n_d6)find(xll, "xll_wigner_3j");
    fn_n_d6 cg = (fn_n_d6)find(xll, "xll_clebsch_gordan");
    fn_n_d6 gaunt = (fn_n_d6)find(xll, "xll_gaunt");
    fn_n_d4 all = (fn_n_d4)find(xll, "xll_wigner_3j_all");
    fn_n_d4 range = (fn_n_d4)find(xll, "xll_wigner_3j_range");
    fn_n_qd coupling = (fn_n_qd)find(xll, "xll_mask_coupling");
    fn_n_q2 bin_spectrum = (fn_n_q2)find(xll, "xll_bin_spectrum");
    fn_n_qdq bin_matrix = (fn_n_qdq)find(xll, "xll_bin_matrix");
    fn_n_qdq decouple = (fn_n_qdq)find(xll, "xll_decouple");
    fn_n_d3 cap = (fn_n_d3)find(xll, "xll_apodised_cap");
    fn_n_d3 cap_spectrum = (fn_n_d3)find(xll, "xll_apodised_cap_spectrum");
    fn_n_qd3 gradient = (fn_n_qd3)find(xll, "xll_gradient_field");
    fn_n_qqd4 divergence = (fn_n_qqd4)find(xll, "xll_divergence");
    fn_n_qqd4 curl = (fn_n_qqd4)find(xll, "xll_vertical_curl");
    fn_n_qdd laplacian = (fn_n_qdd)find(xll, "xll_laplacian");
    fn_n_qdd inverse = (fn_n_qdd)find(xll, "xll_inverse_laplacian");
    fn_n_qd3 smooth = (fn_n_qd3)find(xll, "xll_gaussian_smooth");
    fn_n_qq3 inverse_u = (fn_n_qq3)find(xll, "xll_inverse_laplacian_u");
    fn_n_qq3 laplacian_u = (fn_n_qq3)find(xll, "xll_laplacian_u");
    fn_n_qq4 smooth_u = (fn_n_qq4)find(xll, "xll_gaussian_smooth_u");
    for (size_t i = 0U; i < 16U; i++) {
        ones[i] = 1.0;
    }
    for (size_t i = 0U; i < 12U; i++) {
        wind[i] = 0.0;
        coef[i] = 0.0;
    }
    coef[0] = 1.0;
    for (size_t i = 0U; i < 6U; i++) {
        std_bad[i] = -1.0;
    }
    if (w3j == NULL || cg == NULL || gaunt == NULL || all == NULL || range == NULL || coupling == NULL ||
        bin_spectrum == NULL || bin_matrix == NULL || decouple == NULL || cap == NULL ||
        cap_spectrum == NULL || gradient == NULL || divergence == NULL || curl == NULL ||
        laplacian == NULL || inverse == NULL || smooth == NULL || inverse_u == NULL ||
        laplacian_u == NULL || smooth_u == NULL) {
        return;
    }
    check(first_is_error(w3j(1.0, 1.0, 1.0, 2.0, 0.0, 0.0), xlerrNum), "wigner_3j invalid m1");
    check(first_is_error(w3j(1.5, 1.0, 1.0, 0.0, 0.0, 0.0), xlerrNum), "wigner_3j j1 not whole");
    check(first_is_error(cg(1.0, 2.0, 1.0, 0.0, 1.0, 2.0), xlerrNum), "clebsch_gordan invalid m1");
    check(first_is_error(gaunt(1.0, 1.0, 1.0, 5.0, 0.0, 0.0), xlerrNum), "gaunt invalid m1");
    check(first_is_error(range(1.0, 1.0, 5.0, 0.0), xlerrNum), "wigner_3j_range invalid m1");
    check(first_is_error(all(1.0, 1.0, 5.0, 0.0), xlerrNum), "wigner_3j_all invalid m1");
    check(first_is_error(coupling(nrange(0U, minus, 1U), 1.0), xlerrNum), "mask_coupling negative w");
    check(first_is_error(bin_spectrum(nrange(0U, two, 2U), nrange(1U, edges_far, 2U)), xlerrNum), "bin_spectrum edge too far");
    check(first_is_error(bin_matrix(nrange(0U, ones, 4U), 1.0, nrange(1U, edges_bad, 2U)), xlerrNum), "bin_matrix edges decrease");
    check(first_is_error(decouple(nrange(0U, two, 2U), 2.0, nrange(1U, two, 2U)), xlerrValue) ||
              first_is_error(decouple(nrange(0U, two, 2U), 2.0, nrange(1U, two, 2U)), xlerrNum), "decouple k too short");
    check(first_is_error(cap(-1.0, 1.0, 0.1), xlerrNum), "apodised_cap negative theta");
    check(first_is_error(cap_spectrum(-1.0, 0.1, 4.0), xlerrNum), "apodised_cap_spectrum negative radius");
    check(first_is_error(gradient(nrange(0U, coef, 12U), 2.0, -1.0, 2.0), xlerrNum), "gradient_field negative radius");
    check(first_is_error(divergence(nrange(0U, wind, 12U), nrange(1U, wind, 12U), 1.0, 1.0, 0.0, 0.0), xlerrNum), "divergence radius 0");
    check(first_is_error(curl(nrange(0U, three, 3U), nrange(1U, wind, 12U), 1.0, 1.0, 1.0, 0.0), xlerrValue) ||
              first_is_error(curl(nrange(0U, three, 3U), nrange(1U, wind, 12U), 1.0, 1.0, 1.0, 0.0), xlerrNum), "vertical_curl north too short");
    check(first_is_error(laplacian(nrange(0U, coef, 12U), 2.0, 0.0), xlerrNum), "laplacian radius 0");
    check(first_is_error(inverse(nrange(0U, coef, 12U), 2.0, 0.0), xlerrNum), "inverse_laplacian radius 0");
    check(first_is_error(smooth(nrange(0U, coef, 12U), 2.0, 1.0, -1.0), xlerrNum), "gaussian_smooth negative sigma");
    check(first_is_error(inverse_u(nrange(0U, coef, 12U), nrange(1U, std_bad, 6U), 2.0, 1.0, 6.0), xlerrNum), "inverse_laplacian_u negative std_dev");
    check(first_is_error(laplacian_u(nrange(0U, coef, 12U), nrange(1U, std_bad, 6U), 2.0, 1.0, 5.0), xlerrNum), "laplacian_u uncertainty length");
    check(first_is_error(smooth_u(nrange(0U, coef, 12U), nrange(1U, std_bad, 6U), 2.0, 1.0, 0.1, 6.0), xlerrNum), "gaussian_smooth_u negative std_dev");
}

/* Shapes and uncertainty forms: zero deviation gives the plain value and zero uncertainty. */
static void test_new_shapes(HMODULE xll)
{
    double c4[8] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0};
    double zero[8] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    double ones[16];
    double wind[12] = {0.0};
    double data[4] = {1.0, 2.0, 3.0, 4.0};
    double edges[3] = {0.0, 2.0, 4.0};
    fn_n_q2 bin_spectrum = (fn_n_q2)find(xll, "xll_bin_spectrum");
    fn_n_qdq bin_matrix = (fn_n_qdq)find(xll, "xll_bin_matrix");
    fn_n_d4 range = (fn_n_d4)find(xll, "xll_wigner_3j_range");
    fn_n_d3 cap = (fn_n_d3)find(xll, "xll_apodised_cap");
    fn_n_qdd laplacian = (fn_n_qdd)find(xll, "xll_laplacian");
    fn_n_qdd inverse = (fn_n_qdd)find(xll, "xll_inverse_laplacian");
    fn_n_qd3 smooth = (fn_n_qd3)find(xll, "xll_gaussian_smooth");
    fn_n_qq3 laplacian_u = (fn_n_qq3)find(xll, "xll_laplacian_u");
    fn_n_qq3 inverse_u = (fn_n_qq3)find(xll, "xll_inverse_laplacian_u");
    fn_n_qq4 smooth_u = (fn_n_qq4)find(xll, "xll_gaussian_smooth_u");
    fn_n_qqd4 divergence = (fn_n_qqd4)find(xll, "xll_divergence");
    fn_n_qqd4 curl = (fn_n_qqd4)find(xll, "xll_vertical_curl");
    fn_n_qqd4 analysis = (fn_n_qqd4)find(xll, "xll_vector_analysis");
    const XLOPER12 *r = NULL;
    const snapshot *plain = NULL;
    const snapshot *with_u = NULL;
    for (size_t i = 0U; i < 16U; i++) {
        ones[i] = 1.0;
    }
    if (bin_spectrum == NULL || bin_matrix == NULL || range == NULL || cap == NULL || laplacian == NULL ||
        inverse == NULL || smooth == NULL || laplacian_u == NULL || inverse_u == NULL || smooth_u == NULL ||
        divergence == NULL || curl == NULL || analysis == NULL) {
        return;
    }
    r = bin_spectrum(nrange(0U, data, 4U), nrange(1U, edges, 3U));
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 2 && r->val.array.columns == 1 &&
              r->val.array.lparray[0].val.num == 1.5 && r->val.array.lparray[1].val.num == 3.5,
          "bin_spectrum values");
    r = bin_matrix(nrange(0U, ones, 16U), 3.0, nrange(1U, edges, 3U));
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 2 && r->val.array.columns == 2,
          "bin_matrix shape");
    r = range(1.0, 1.0, 0.0, 0.0);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.columns == 2 && r->val.array.lparray[1].val.num == 3.0,
          "wigner_3j_range count");
    r = cap(0.0, 1.0, 0.2);
    check(r != NULL && r->xltype == xltypeNum && fabs(r->val.num - 1.0) < 1e-12, "apodised_cap inside the cap");
    /* Laplacian of top 1: 3 complex numbers. A zero deviation gives the plain bits and zero variance. */
    plain = take(0U, laplacian(nrange(0U, c4, 6U), 1.0, 2.0));
    with_u = take(1U, laplacian_u(nrange(1U, c4, 6U), nrange(2U, zero, 6U), 1.0, 2.0, 3.0));
    check(with_u->columns == 5 && same_bits(snap_cell(with_u, 1U, 0U), snap_cell(plain, 1U, 0U)) &&
              snap_cell(with_u, 1U, 2U) == 0.0, "laplacian_u zero deviation");
    plain = take(0U, inverse(nrange(0U, c4, 6U), 1.0, 2.0));
    with_u = take(1U, inverse_u(nrange(1U, c4, 6U), nrange(2U, zero, 6U), 1.0, 2.0, 3.0));
    check(with_u->columns == 5 && same_bits(snap_cell(with_u, 1U, 1U), snap_cell(plain, 1U, 1U)) &&
              snap_cell(with_u, 1U, 3U) == 0.0, "inverse_laplacian_u zero deviation");
    plain = take(0U, smooth(nrange(0U, c4, 6U), 1.0, 2.0, 0.3));
    with_u = take(1U, smooth_u(nrange(1U, c4, 6U), nrange(2U, zero, 6U), 1.0, 2.0, 0.3, 3.0));
    check(with_u->columns == 5 && same_bits(snap_cell(with_u, 2U, 0U), snap_cell(plain, 2U, 0U)) &&
              snap_cell(with_u, 2U, 4U) == 0.0, "gaussian_smooth_u zero deviation");
    with_u = take(1U, laplacian_u(nrange(1U, c4, 6U), nrange(2U, zero, 6U), 1.0, 2.0, 3.0));
    (void)printf("dbg lu type %d err %g rows %d cols %d\n", with_u->type, with_u->cells[0], with_u->rows, with_u->columns);
    r = divergence(nrange(0U, wind, 12U), nrange(1U, wind, 12U), 1.0, 1.0, 1.0, 0.0);
    (void)printf("dbg div type %u err %d\n", r->xltype, r->val.err);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.columns == 2 && r->val.array.rows == 3, "divergence shape");
    r = curl(nrange(0U, wind, 12U), nrange(1U, wind, 12U), 1.0, 1.0, 1.0, 0.0);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.columns == 2 && r->val.array.rows == 3, "vertical_curl shape");
    r = analysis(nrange(0U, wind, 12U), nrange(1U, wind, 12U), 1.0, 1.0, 1.0, 0.0);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.columns == 4 && r->val.array.rows == 3, "vector_analysis shape");
}

/* Names of the header exports that need no UDF row, each with its reason. */
typedef struct {
    const char *name;
    const char *reason;
} cover_exception;

static const cover_exception g_cover_exceptions[] = {
    {"decouple_work_len", "the UDF decouple finds the work length inside; no cell needs it"},
    {"apodised_cap_work_len", "the UDF apodised_cap_spectrum finds the work length inside; no cell needs it"},
    {"vector_work_len", "the vector UDFs find the work length inside; no cell needs it"},
};

static int is_exception(const char *name)
{
    for (size_t i = 0U; i < sizeof g_cover_exceptions / sizeof g_cover_exceptions[0]; i++) {
        if (strcmp(g_cover_exceptions[i].name, name) == 0 && g_cover_exceptions[i].reason[0] != '\0') {
            return 1;
        }
    }
    return 0;
}

/* Reads the header and fails for each double-precision export that has no registered UDF.
 * The skip list is the registered names; the hide argument removes one name for the test of the test. */
static size_t header_missing(const char *hide, char missing[][TEXT_CAP], size_t capacity)
{
    static char line[1024];
    size_t found = 0U;
    size_t count = 0U;
    FILE *file = fopen(NEW_HEADER, "r");
    if (file == NULL) {
        return capacity;
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        char name[TEXT_CAP - 8U];
        size_t length = 0U;
        if (strncmp(line, "int32_t rm_sht_", 15U) != 0) {
            continue;
        }
        length = strcspn(&line[15], "(");
        if (length == 0U || length >= sizeof name) {
            continue;
        }
        memcpy(name, &line[15], length);
        name[length] = '\0';
        if (length > 4U && strcmp(&name[length - 4U], "_f32") == 0) {
            continue;
        }
        found++;
        if ((!is_registered(name) || strcmp(name, hide) == 0) && !is_exception(name) && count < capacity) {
            (void)snprintf(missing[count++], TEXT_CAP, "%s", name);
        }
    }
    (void)fclose(file);
    check(found > 40U, "coverage: the header has the exports");
    return count;
}

static void test_new_coverage(void)
{
    static char missing[8][TEXT_CAP];
    size_t count = header_missing("", missing, 8U);
    check(count == 0U, "coverage: each export of the header has a UDF row or a reason");
    for (size_t i = 0U; i < count && i < 8U; i++) {
        (void)printf("coverage: no UDF row for %s\n", missing[i]);
    }
    /* A copy of the folder without one new UDF: the test fails and names it. */
    count = header_missing("wigner_3j", missing, 8U);
    check(count == 1U && strcmp(missing[0], "wigner_3j") == 0, "coverage: a missing UDF is named");
}

static void test_new_udfs(HMODULE xll, const char *fixture_dir)
{
    g_new_differences = 0U;
    replay_wigner(xll, fixture_dir);
    replay_masked(xll, fixture_dir);
    replay_vector(xll, fixture_dir);
    check(g_new_differences == 0U, "new UDFs: replay of wigner, masked and vector fixtures has no difference");
    test_new_shapes(xll);
    test_new_invalid(xll);
    test_new_coverage();
}
