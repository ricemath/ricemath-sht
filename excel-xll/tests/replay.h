/* Replay of the fixture results through the UDFs of the XLL.
 * This file is part of the harness: harness.c includes it after the registration data.
 * Input: the results file of wasm/examples/fixture_results.rs (R lines and one END line).
 * Rule: for each R line of a registered UDF, status 0 gives the same bits, and an error status
 * gives the mapped Excel error. Lines of functions without a UDF are counted, not failed. */

#define REPLAY_LINE 1048576U
#define REPLAY_TOKENS 65536U
#define REPLAY_FIELDS 8U
#define REPLAY_SHOWN 10U
#define REPLAY_EXACT 9007199254740992.0

typedef struct {
    char *arg[REPLAY_TOKENS];
    size_t nargs;
    double want[REPLAY_TOKENS];
    size_t nwant;
    int status;
    int bad;
} replay_row;

typedef enum { LAYOUT_ROWS, LAYOUT_COLUMNS, LAYOUT_SECOND, LAYOUT_SCALAR } replay_kind;

typedef struct {
    replay_kind kind;
    size_t rows;
    size_t columns;
} replay_layout;

typedef XLOPER12 *(*fn_d2)(double, double);
typedef XLOPER12 *(*fn_d4)(double, double, double, double);
typedef XLOPER12 *(*fn_qd2)(XLOPER12 *, double, double);
typedef XLOPER12 *(*fn_qd3)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(*fn_qd5)(XLOPER12 *, double, double, double, double, double);

typedef struct {
    const char *name;
    const XLOPER12 *(*call)(replay_row *row, void (*fn)(void), replay_layout *layout);
} replay_entry;

static char g_line[REPLAY_LINE];
static replay_row g_row;
static XLOPER12 g_range_cells[REPLAY_TOKENS];
static XLOPER12 g_range;
static size_t g_shown;

/* ---- argument decoding ---- */

static int parse_hex(const char *text, double *out)
{
    char *end = NULL;
    uint64_t bits = 0U;
    if (strlen(text) != 16U) {
        return 0;
    }
    bits = (uint64_t)strtoull(text, &end, 16);
    if (*end != '\0') {
        return 0;
    }
    memcpy(out, &bits, sizeof bits);
    return 1;
}

static double arg_f(replay_row *row, size_t index)
{
    double value = 0.0;
    if (index >= row->nargs || !parse_hex(row->arg[index], &value)) {
        row->bad = 1;
    }
    return value;
}

static double arg_i(replay_row *row, size_t index)
{
    double value = 0.0;
    char *end = NULL;
    if (index >= row->nargs || row->arg[index][0] != 'i') {
        row->bad = 1;
        return 0.0;
    }
    value = strtod(&row->arg[index][1], &end);
    if (*end != '\0') {
        row->bad = 1;
    }
    return value;
}

/* A slice argument is n, its length, then its elements. The result is a 1 x length range. */
static XLOPER12 *arg_slice(replay_row *row, size_t index)
{
    size_t count = 0U;
    if (index >= row->nargs || row->arg[index][0] != 'n') {
        row->bad = 1;
        return &g_range;
    }
    count = (size_t)strtoul(&row->arg[index][1], NULL, 10);
    if (count == 0U || count > REPLAY_TOKENS || index + 1U + count > row->nargs) {
        row->bad = 1;
        return &g_range;
    }
    for (size_t k = 0U; k < count; k++) {
        memset(&g_range_cells[k], 0, sizeof g_range_cells[k]);
        g_range_cells[k].xltype = xltypeNum;
        g_range_cells[k].val.num = arg_f(row, index + 1U + k);
    }
    memset(&g_range, 0, sizeof g_range);
    g_range.xltype = xltypeMulti;
    g_range.val.array.lparray = g_range_cells;
    g_range.val.array.rows = 1;
    g_range.val.array.columns = (int32_t)count;
    return &g_range;
}

/* ---- adapters: one for each function of the results file ---- */

static const XLOPER12 *call_gauss(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double n = arg_i(row, 0U);
    layout->kind = LAYOUT_COLUMNS;
    layout->rows = (size_t)n;
    layout->columns = 2U;
    return ((fn_d1)fn)(n);
}

static const XLOPER12 *call_column(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double m = arg_i(row, 0U);
    double top = arg_i(row, 1U);
    double x = arg_f(row, 2U);
    (void)layout;
    return ((fn_d3)fn)(m, x, top + 1.0 >= m ? top + 1.0 - m : 0.0);
}

static const XLOPER12 *call_value(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double m = arg_i(row, 0U);
    double degree = arg_i(row, 1U);
    double x = arg_f(row, 2U);
    layout->kind = LAYOUT_SCALAR;
    return ((fn_d3)fn)(m, degree, x);
}

static const XLOPER12 *call_polar(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    XLOPER12 value[2];
    XLOPER12 variance[3];
    XLOPER12 vrange;
    XLOPER12 srange;
    (void)layout;
    make_range(&vrange, value, 2);
    make_range(&srange, variance, 3);
    value[0].val.num = arg_f(row, 0U);
    value[1].val.num = arg_f(row, 1U);
    variance[0].val.num = arg_f(row, 2U);
    variance[1].val.num = arg_f(row, 3U);
    variance[2].val.num = arg_f(row, 4U);
    return ((fn_q2)fn)(&vrange, &srange);
}

static const XLOPER12 *call_ring_weights(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    static const char clenshaw[] = "636c656e736861775f637572746973";
    static const char fejer[] = "66656a6572";
    static const char driscoll[] = "64726973636f6c6c5f6865616c79";
    XLOPER12 cells[3];
    XLOPER12 range;
    double n = arg_i(row, 1U);
    double kind = -1.0;
    if (row->nargs > 0U && row->arg[0][0] == 't') {
        kind = strcmp(&row->arg[0][1], clenshaw) == 0 ? 1.0 : kind;
        kind = strcmp(&row->arg[0][1], fejer) == 0 ? 2.0 : kind;
        kind = strcmp(&row->arg[0][1], driscoll) == 0 ? 3.0 : kind;
    }
    make_range(&range, cells, 3);
    cells[0].val.num = kind;
    cells[1].val.num = n;
    cells[2].val.num = 0.0;
    layout->kind = LAYOUT_SECOND;
    return ((fn_qd2)fn)(&range, n, n);
}

static const XLOPER12 *call_synthesis_at(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double top = arg_i(row, 0U);
    double longitude = arg_f(row, 1U);
    double cosine = arg_f(row, 2U);
    layout->kind = LAYOUT_SCALAR;
    return ((fn_qd3)fn)(arg_slice(row, 3U), top, longitude, cosine);
}

static const XLOPER12 *call_power_spectrum(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double top = arg_i(row, 0U);
    (void)layout;
    return ((fn_qd2)fn)(arg_slice(row, 1U), top, top + 1.0);
}

static const XLOPER12 *call_rotate(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double top = arg_i(row, 0U);
    double alpha = arg_f(row, 1U);
    double beta = arg_f(row, 2U);
    double gamma = arg_f(row, 3U);
    double scratch = ((2.0 * top + 1.0) * (2.0 * top + 1.0)) + (2.0 * (top + 1.0));
    (void)layout;
    return ((fn_qd5)fn)(arg_slice(row, 4U), top, alpha, beta, gamma, scratch);
}

static const XLOPER12 *call_wigner(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double l = arg_i(row, 0U);
    double beta = arg_f(row, 1U);
    (void)layout;
    return ((fn_d3)fn)(l, beta, (2.0 * l + 1.0) * (2.0 * l + 1.0));
}

static const XLOPER12 *call_spin_value(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double spin = arg_i(row, 0U);
    double m = arg_i(row, 1U);
    double degree = arg_i(row, 2U);
    double theta = arg_f(row, 3U);
    layout->kind = LAYOUT_SCALAR;
    return ((fn_d4)fn)(spin, m, degree, theta);
}

static const XLOPER12 *call_equal_area(replay_row *row, void (*fn)(void), replay_layout *layout)
{
    double n = arg_i(row, 0U);
    (void)layout;
    return ((fn_d2)fn)(n, n >= 1.0 ? 3.0 * ((4.0 * n) - 1.0) : 0.0);
}

static const replay_entry g_entries[] = {
    {"gauss_legendre_rings", call_gauss}, {"legendre_column", call_column},
    {"legendre_value", call_value},       {"polar", call_polar},
    {"ring_weights", call_ring_weights},  {"synthesis_at", call_synthesis_at},
    {"power_spectrum", call_power_spectrum}, {"rotate", call_rotate},
    {"wigner_d", call_wigner},            {"spin_value", call_spin_value},
    {"equal_area_rings", call_equal_area},
};

/* ---- comparison ---- */

static int multi_size_ok(size_t rows, size_t columns, const replay_row *row, const replay_layout *layout)
{
    if (layout->kind == LAYOUT_COLUMNS) {
        return rows == layout->rows && columns == layout->columns;
    }
    if (layout->kind == LAYOUT_SECOND) {
        return columns == 2U && rows == row->nwant;
    }
    return rows * columns == row->nwant;
}

/* The index in the results of the cell (i, j), or SIZE_MAX when the cell is not compared. */
static size_t multi_index(size_t i, size_t j, size_t rows, size_t columns, const replay_layout *layout)
{
    if (layout->kind == LAYOUT_COLUMNS) {
        return (j * rows) + i;
    }
    if (layout->kind == LAYOUT_SECOND) {
        return j == 0U ? SIZE_MAX : i;
    }
    return (i * columns) + j;
}

static const char *compare_multi(const XLOPER12 *got, const replay_row *row, const replay_layout *layout)
{
    size_t rows = 0U;
    size_t columns = 0U;
    if (got->xltype != xltypeMulti || got->val.array.rows < 1 || got->val.array.columns < 1) {
        return "no array";
    }
    rows = (size_t)got->val.array.rows;
    columns = (size_t)got->val.array.columns;
    if (!multi_size_ok(rows, columns, row, layout)) {
        return "array size";
    }
    for (size_t i = 0U; i < rows; i++) {
        for (size_t j = 0U; j < columns; j++) {
            const XLOPER12 *cell = &got->val.array.lparray[(i * columns) + j];
            const size_t index = multi_index(i, j, rows, columns, layout);
            if (index != SIZE_MAX &&
                (cell->xltype != xltypeNum || !same_bits(cell->val.num, row->want[index]))) {
                return "bits differ";
            }
        }
    }
    return NULL;
}

/* Returns NULL when the result agrees with the line, else a short reason. */
static const char *compare_result(const XLOPER12 *got, const replay_row *row, const replay_layout *layout)
{
    if (row->status != 0) {
        return is_error(got, row->status == RM_SHT_INVALID ? xlerrNum : xlerrValue) ? NULL
                                                                                    : "error expected";
    }
    if (got == NULL) {
        return "no result";
    }
    if (layout->kind == LAYOUT_SCALAR) {
        return (got->xltype == xltypeNum && row->nwant == 1U && same_bits(got->val.num, row->want[0]))
                   ? NULL
                   : "number differs";
    }
    return compare_multi(got, row, layout);
}

/* ---- the results file ---- */

static size_t split(char *text, char **out, size_t capacity)
{
    size_t count = 0U;
    char *at = text;
    while (count < capacity) {
        out[count++] = at;
        at = strchr(at, ',');
        if (at == NULL) {
            break;
        }
        *at++ = '\0';
    }
    return count;
}

/* A line is skipped when an integer argument is above 2^53: the UDF answers #NUM! for it. */
static int has_large_integer(const replay_row *row)
{
    for (size_t i = 0U; i < row->nargs; i++) {
        if (row->arg[i][0] == 'i' && (strtod(&row->arg[i][1], NULL) > REPLAY_EXACT || strtod(&row->arg[i][1], NULL) < -REPLAY_EXACT)) {
            return 1;
        }
    }
    return 0;
}

/* Fills g_row from the fields. Returns 0 for success. */
static int load_row(char **field)
{
    g_row.bad = 0;
    g_row.status = (int)strtol(field[6], NULL, 10);
    g_row.nargs = split(field[4], g_row.arg, REPLAY_TOKENS);
    g_row.nwant = 0U;
    if (strcmp(field[5], "-") != 0) {
        char *items[REPLAY_TOKENS];
        size_t count = split(field[5], items, REPLAY_TOKENS);
        for (size_t k = 0U; k < count; k++) {
            g_row.nwant += parse_hex(items[k], &g_row.want[k]) ? 1U : 0U;
        }
        return g_row.nwant != count;
    }
    return 0;
}

static void note_difference(const char *name, const char *why)
{
    if (g_shown < REPLAY_SHOWN) {
        (void)printf("replay difference: %s: %s\n", name, why);
    }
    g_shown++;
}

typedef struct {
    unsigned long lines;
    unsigned long replayed;
    unsigned long other_type;
    unsigned long large;
    unsigned long unregistered;
    unsigned long differences;
    unsigned long end;
} replay_counts;

static const replay_entry *find_entry(const char *name)
{
    for (size_t i = 0U; i < sizeof g_entries / sizeof g_entries[0]; i++) {
        if (strcmp(g_entries[i].name, name) == 0) {
            return &g_entries[i];
        }
    }
    return NULL;
}

static int is_registered(const char *name)
{
    char procedure[TEXT_CAP];
    (void)snprintf(procedure, sizeof procedure, "xll_%s", name);
    for (size_t i = 0U; i < g_registered_count; i++) {
        if (strcmp(g_registered[i].procedure, procedure) == 0) {
            return 1;
        }
    }
    return 0;
}

static void replay_line(HMODULE xll, char **field, replay_counts *counts)
{
    char *colon = strchr(field[3], ':');
    const replay_entry *entry = NULL;
    replay_layout layout = {LAYOUT_ROWS, 0U, 0U};
    proc_union found;
    char procedure[TEXT_CAP];
    const char *why = NULL;
    if (colon != NULL) {
        *colon = '\0';
    }
    entry = find_entry(field[3]);
    if (entry == NULL || !is_registered(field[3])) {
        counts->unregistered++;
        return;
    }
    if (strcmp(field[1], "f64") != 0) {
        counts->other_type++;
        return;
    }
    (void)snprintf(procedure, sizeof procedure, "xll_%s", field[3]);
    found.proc = GetProcAddress(xll, procedure);
    if (load_row(field) != 0 || found.proc == NULL) {
        counts->differences++;
        note_difference(field[3], "cannot read the line or find the UDF");
        return;
    }
    if (has_large_integer(&g_row)) {
        counts->large++;
        return;
    }
    why = compare_result(entry->call(&g_row, found.generic, &layout), &g_row, &layout);
    why = g_row.bad ? "cannot read the arguments" : why;
    counts->replayed++;
    if (why != NULL) {
        counts->differences++;
        note_difference(field[3], why);
    }
}

static void replay_text(HMODULE xll, replay_counts *counts)
{
    char *field[REPLAY_FIELDS] = {NULL};
    size_t n = 0U;
    char *at = g_line;
    if (strncmp(g_line, "END\t", 4U) == 0) {
        counts->end = strtoul(&g_line[4], NULL, 10);
        return;
    }
    g_line[strcspn(g_line, "\r\n") % REPLAY_LINE] = '\0';
    while (n < REPLAY_FIELDS) {
        field[n++] = at;
        at = strchr(at, '\t');
        if (at == NULL) {
            break;
        }
        *at++ = '\0';
    }
    if (n != REPLAY_FIELDS || strcmp(field[0], "R") != 0) {
        counts->differences++;
        note_difference("line", "not an R line");
        return;
    }
    counts->lines++;
    replay_line(xll, field, counts);
}

static void test_replay(HMODULE xll, const char *path)
{
    replay_counts counts;
    FILE *file = fopen(path, "r");
    memset(&counts, 0, sizeof counts);
    check(file != NULL, "replay: results file opens");
    if (file == NULL) {
        return;
    }
    while (fgets(g_line, (int)sizeof g_line, file) != NULL) {
        if (strchr(g_line, '\n') == NULL && !feof(file)) {
            counts.differences++;
            note_difference("line", "line too long");
            break;
        }
        replay_text(xll, &counts);
    }
    (void)fclose(file);
    (void)printf("replay: %lu R lines, %lu replayed, %lu not registered, %lu other type, "
                 "%lu skipped above 2^53, %lu differences\n",
                 counts.lines, counts.replayed, counts.unregistered, counts.other_type, counts.large,
                 counts.differences);
    check(counts.differences == 0U, "replay: no difference");
    check(counts.replayed > 0U, "replay: at least one line replayed");
    check(counts.end == counts.lines, "replay: END count equals the R lines");
}
