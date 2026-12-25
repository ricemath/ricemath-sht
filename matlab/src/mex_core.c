/* MEX gateway of the ricemath.sht functions: the one translation unit.
 *
 * Call form: ricemath_sht_mex(name, arg1, arg2, ...) or ricemath_sht_mex('version')
 * or ricemath_sht_mex('functions'). The table of bound functions is generated from the
 * C header by tools/matlab/gen_mex.py. Every number comes from the C library.
 */
#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "mex.h"
#include "ricemath_sht.h"

#define RM_ARG_REAL 0
#define RM_ARG_USIZE 1
#define RM_ARG_I32 2
#define RM_ARG_ISIZE 3
#define RM_ID_INVALID "ricemath:sht:invalid"
#define RM_EXACT_LIMIT (9007199254740992.0)
#define RM_NAME_CAP 64U
#define RM_ARGUMENT_CAP 33U
#define RM_REASON_CAP 129U

static const char *status_id(int32_t status)
{
    switch (status) {
    case RM_SHT_INVALID:
        return RM_ID_INVALID;
    case RM_SHT_LENGTH:
        return "ricemath:sht:length";
    case RM_SHT_OVERFLOW:
        return "ricemath:sht:overflow";
    case RM_SHT_NULL:
        return "ricemath:sht:null";
    default:
        return "ricemath:sht:internal";
    }
}

static void copy_text(char *dst, size_t cap, const uint8_t *src, size_t len)
{
    size_t i = 0;
    while ((i + 1U < cap) && (i < len) && (src[i] != 0U)) {
        dst[i] = (char)src[i];
        i++;
    }
    dst[i] = '\0';
}

static void raise_status(int32_t status, const rm_sht_detail *detail)
{
    char argument[RM_ARGUMENT_CAP];
    char reason[RM_REASON_CAP];
    copy_text(argument, sizeof argument, detail->argument, sizeof detail->argument);
    copy_text(reason, sizeof reason, detail->reason, sizeof detail->reason);
    mexErrMsgIdAndTxt(status_id(status), "%s: %s", argument, reason);
}

static double element_at(const mxArray *array, size_t index)
{
    if (mxIsSingle(array)) {
        const float *data = (const float *)mxGetData(array);
        return (double)data[index];
    }
    const double *data = (const double *)mxGetData(array);
    return data[index];
}

static bool valid_value(double value, unsigned char kind)
{
    if (kind == RM_ARG_USIZE) {
        return (value >= 0.0) && (value <= RM_EXACT_LIMIT) && (floor(value) == value);
    }
    if (kind == RM_ARG_ISIZE) {
        return (value >= -RM_EXACT_LIMIT) && (value <= RM_EXACT_LIMIT) && (floor(value) == value);
    }
    if (kind == RM_ARG_I32) {
        return (value >= -2147483648.0) && (value <= 2147483647.0) && (floor(value) == value);
    }
    return true;
}

static bool same_shape(const mxArray *a, const mxArray *b)
{
    const size_t nd = (size_t)mxGetNumberOfDimensions(a);
    if (nd != (size_t)mxGetNumberOfDimensions(b)) {
        return false;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), nd * sizeof(mwSize)) == 0;
}

static void store_result(void *data, bool single, size_t index, double value)
{
    if (single) {
        ((float *)data)[index] = (float)value;
    } else {
        ((double *)data)[index] = value;
    }
}

static double imag_at(const mxArray *array, size_t index)
{
    if (!mxIsComplex(array)) {
        return 0.0;
    }
    if (mxIsSingle(array)) {
        const float *data = (const float *)mxGetImagData(array);
        return (double)data[index];
    }
    const double *data = (const double *)mxGetImagData(array);
    return data[index];
}

/* ---- slice and buffer functions: vectors in, column vectors out ---- */

static void *rm_alloc(size_t count, size_t size)
{
    return (count == 0U) ? NULL : mxCalloc(count, size);
}

static bool is_numeric_vector(const mxArray *a)
{
    const bool kind = mxIsNumeric(a) && (mxIsDouble(a) || mxIsSingle(a));
    const mwSize *dims = mxGetDimensions(a);
    return kind && (mxGetNumberOfDimensions(a) == 2) &&
           ((dims[0] == 1U) || (dims[1] == 1U) || (mxGetNumberOfElements(a) == 0U));
}

static double scalar_value(const mxArray *a, const char *name, unsigned char kind)
{
    if (!mxIsNumeric(a) || mxIsComplex(a) || !(mxIsDouble(a) || mxIsSingle(a)) ||
        (mxGetNumberOfElements(a) != 1U)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must be a real double or single scalar", name);
        return 0.0;
    }
    const double value = element_at(a, 0U);
    if (!valid_value(value, kind)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must be a representable integer in range", name);
    }
    return value;
}

static size_t rm_usize_arg(const mxArray *a, const char *name)
{
    return (size_t)scalar_value(a, name, RM_ARG_USIZE);
}

static ptrdiff_t rm_isize_arg(const mxArray *a, const char *name)
{
    return (ptrdiff_t)scalar_value(a, name, RM_ARG_ISIZE);
}

static int32_t rm_i32_arg(const mxArray *a, const char *name)
{
    return (int32_t)scalar_value(a, name, RM_ARG_I32);
}

static double rm_real_arg(const mxArray *a, const char *name)
{
    return scalar_value(a, name, RM_ARG_REAL);
}

static void *rm_in_real(const mxArray *a, const char *name, bool single, size_t *len)
{
    if (!is_numeric_vector(a) || mxIsComplex(a)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must be a real double or single vector", name);
        return NULL;
    }
    *len = mxGetNumberOfElements(a);
    void *buf = rm_alloc(*len, single ? sizeof(float) : sizeof(double));
    for (size_t i = 0; i < *len; i++) {
        store_result(buf, single, i, element_at(a, i));
    }
    return buf;
}

static const size_t *rm_in_size(const mxArray *a, const char *name, size_t *len)
{
    if (!is_numeric_vector(a) || mxIsComplex(a)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must be a real double or single vector", name);
        return NULL;
    }
    *len = mxGetNumberOfElements(a);
    size_t *buf = rm_alloc(*len, sizeof(size_t));
    for (size_t i = 0; i < *len; i++) {
        const double value = element_at(a, i);
        if (!valid_value(value, RM_ARG_USIZE)) {
            mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must hold representable nonnegative integers", name);
        }
        buf[i] = (size_t)value;
    }
    return buf;
}

static void *rm_in_complex(const mxArray *a, const char *name, bool single, size_t *len)
{
    if (!is_numeric_vector(a)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must be a double or single vector", name);
        return NULL;
    }
    *len = mxGetNumberOfElements(a);
    void *buf = rm_alloc(*len, 2U * (single ? sizeof(float) : sizeof(double)));
    for (size_t i = 0; i < *len; i++) {
        store_result(buf, single, 2U * i, element_at(a, i));
        store_result(buf, single, (2U * i) + 1U, imag_at(a, i));
    }
    return buf;
}

static mxArray *new_column(size_t count, size_t cols, bool single, mxComplexity part)
{
    return mxCreateNumericMatrix((mwSize)count, (mwSize)cols, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                 part);
}

static double value_at(const void *data, bool single, size_t index)
{
    return single ? (double)((const float *)data)[index] : ((const double *)data)[index];
}

static mxArray *rm_out_real(const void *data, size_t count, bool single)
{
    mxArray *out = new_column(count, 1U, single, mxREAL);
    for (size_t i = 0; i < count; i++) {
        store_result(mxGetData(out), single, i, value_at(data, single, i));
    }
    return out;
}

static mxArray *rm_out_size(const size_t *data, size_t count, bool single)
{
    mxArray *out = new_column(count, 1U, single, mxREAL);
    for (size_t i = 0; i < count; i++) {
        store_result(mxGetData(out), single, i, (double)data[i]);
    }
    return out;
}

static mxArray *rm_out_complex(const void *data, size_t count, bool single)
{
    mxArray *out = new_column(count, 1U, single, mxCOMPLEX);
    for (size_t i = 0; i < count; i++) {
        store_result(mxGetData(out), single, i, value_at(data, single, 2U * i));
        store_result(mxGetImagData(out), single, i, value_at(data, single, (2U * i) + 1U));
    }
    return out;
}

static mxArray *rm_out_triples(const void *data, size_t count, bool single)
{
    mxArray *out = new_column(count, 3U, single, mxREAL);
    for (size_t i = 0; i < count; i++) {
        for (size_t j = 0; j < 3U; j++) {
            store_result(mxGetData(out), single, i + (j * count), value_at(data, single, (3U * i) + j));
        }
    }
    return out;
}

/* Length rule of docs/c-api.md. A length above the cap is an overflow. */
#define RM_LEN_CAP (2147483648.0)

static size_t rm_len_check(double value)
{
    if (!(value >= 0.0) || (value > RM_LEN_CAP)) {
        mexErrMsgIdAndTxt("ricemath:sht:overflow", "length: the buffer length is too large");
        return 0U;
    }
    return (size_t)value;
}

static size_t rm_len_of(size_t value)
{
    return rm_len_check((double)value);
}

static size_t rm_len_mul(size_t a, size_t b)
{
    return rm_len_check((double)a * (double)b);
}

static size_t rm_len_add(size_t a, size_t b)
{
    return rm_len_check((double)a + (double)b);
}

static size_t rm_len_tri(size_t top)
{
    return rm_len_check(((double)top + 1.0) * ((double)top + 2.0) / 2.0);
}

static size_t rm_len_sq1(size_t top)
{
    return rm_len_check(((double)top + 1.0) * ((double)top + 1.0));
}

static size_t rm_len_wigner(size_t l)
{
    return rm_len_check(((2.0 * (double)l) + 1.0) * ((2.0 * (double)l) + 1.0));
}

static size_t rm_len_rot_scratch(size_t top)
{
    const double t = (double)top;
    return rm_len_check((((2.0 * t) + 1.0) * ((2.0 * t) + 1.0)) + (2.0 * (t + 1.0)));
}

static size_t rm_len_sq(size_t n)
{
    return rm_len_check((double)n * (double)n);
}

static size_t rm_len_bins(size_t edges_len)
{
    return (edges_len > 0U) ? (edges_len - 1U) : 0U;
}

static size_t rm_len_vector_work(size_t top, size_t n_side)
{
    const double pixels = 12.0 * (double)n_side * (double)n_side;
    const double modes = ((double)top + 1.0) * ((double)top + 1.0);
    return rm_len_check(2.0 * (pixels + modes));
}

/* The three helpers below ask the C library for a length and raise its error. */
static size_t rm_len_decouple_work(size_t n)
{
    size_t value = 0U;
    const rm_sht_decouple_work_len_args args = { n, { &value, 1U } };
    rm_sht_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = rm_sht_decouple_work_len(args, &detail);
    if (status != RM_SHT_OK) {
        raise_status(status, &detail);
    }
    return rm_len_of(value);
}

static size_t rm_len_cap_work(size_t top)
{
    size_t value = 0U;
    const rm_sht_apodised_cap_work_len_args args = { top, { &value, 1U } };
    rm_sht_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = rm_sht_apodised_cap_work_len(args, &detail);
    if (status != RM_SHT_OK) {
        raise_status(status, &detail);
    }
    return rm_len_of(value);
}

static size_t rm_len_w3j(size_t j1, size_t j2, ptrdiff_t m1, ptrdiff_t m2)
{
    size_t value[2] = { 0U, 0U };
    const rm_sht_wigner_3j_range_args args = { j1, j2, m1, m2, { value, 2U } };
    rm_sht_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = rm_sht_wigner_3j_range(args, &detail);
    if (status != RM_SHT_OK) {
        raise_status(status, &detail);
    }
    return rm_len_of(value[1]);
}

static size_t rm_len_pixels(size_t n_side)
{
    return rm_len_check(12.0 * (double)n_side * (double)n_side);
}

static size_t rm_len_rings3(size_t n_side)
{
    return (n_side == 0U) ? 0U : rm_len_check(3.0 * ((4.0 * (double)n_side) - 1.0));
}

static size_t rm_len_grid_scratch(int32_t kind, size_t count, size_t longitudes, size_t top)
{
    size_t out = 0;
    const rm_sht_grid grid = { kind, count, longitudes };
    const rm_sht_grid_scratch_len_args args = { grid, top, { &out, 1 } };
    rm_sht_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = rm_sht_grid_scratch_len(args, &detail);
    if (status != RM_SHT_OK) {
        raise_status(status, &detail);
    }
    return rm_len_check((double)out);
}

static size_t rm_len_spin_scratch(size_t top)
{
    size_t out = 0;
    const rm_sht_spin_scratch_len_args args = { top, { &out, 1 } };
    rm_sht_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = rm_sht_spin_scratch_len(args, &detail);
    if (status != RM_SHT_OK) {
        raise_status(status, &detail);
    }
    return rm_len_check((double)out);
}

#include "ricemath_sht_mex_table.h"

static const rm_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < RM_TABLE_COUNT; i++) {
        if (strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

/* Check the classes and sizes. Returns the array that gives the result shape. */
static const mxArray *check_arguments(const rm_entry *entry, const mxArray *const *args,
                                      bool *single)
{
    const mxArray *shape = NULL;
    for (size_t k = 0; k < entry->n_in; k++) {
        const mxArray *a = args[k];
        if (!mxIsNumeric(a) || mxIsComplex(a) || !(mxIsDouble(a) || mxIsSingle(a))) {
            mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must be a real double or single array",
                              entry->in_names[k]);
        }
        if (mxIsSingle(a)) {
            *single = true;
        }
        if (mxGetNumberOfElements(a) != 1U) {
            if ((shape != NULL) && !same_shape(shape, a)) {
                mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: size differs from the other inputs",
                                  entry->in_names[k]);
            }
            shape = a;
        }
    }
    return (shape != NULL) ? shape : args[0];
}

static void run_entry(const rm_entry *entry, const mxArray *const *args, mxArray **result)
{
    bool single = false;
    const mxArray *shape = check_arguments(entry, args, &single);
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const size_t count = mxGetNumberOfElements(shape);
    mxArray *arrays[RM_MAX_OUT] = { NULL };
    void *data[RM_MAX_OUT] = { NULL };
    for (size_t o = 0; o < entry->n_out; o++) {
        arrays[o] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                         cls, mxREAL);
        data[o] = mxGetData(arrays[o]);
    }
    const rm_call_fn call = single ? entry->call32 : entry->call64;
    for (size_t i = 0; i < count; i++) {
        double in[RM_MAX_IN];
        double res[RM_MAX_OUT];
        for (size_t k = 0; k < entry->n_in; k++) {
            const size_t at = (mxGetNumberOfElements(args[k]) == 1U) ? 0U : i;
            in[k] = element_at(args[k], at);
            if (!valid_value(in[k], entry->in_kinds[k])) {
                mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: must be a representable integer in range",
                                  entry->in_names[k]);
            }
        }
        rm_sht_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        const int32_t status = call(in, res, &detail);
        if (status != RM_SHT_OK) {
            raise_status(status, &detail);
        }
        for (size_t o = 0; o < entry->n_out; o++) {
            store_result(data[o], single, i, res[o]);
        }
    }
    if (entry->out_names == NULL) {
        *result = arrays[0];
        return;
    }
    const char *names[RM_MAX_OUT];
    for (size_t o = 0; o < entry->n_out; o++) {
        names[o] = entry->out_names[o];
    }
    *result = mxCreateStructMatrix(1, 1, (int)entry->n_out, names);
    for (size_t o = 0; o < entry->n_out; o++) {
        mxSetFieldByNumber(*result, 0, (int)o, arrays[o]);
    }
}

static mxArray *function_names(void)
{
    mxArray *cells = mxCreateCellMatrix(1, RM_TABLE_COUNT + RM_BTABLE_COUNT);
    for (size_t i = 0; i < RM_TABLE_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    for (size_t i = 0; i < RM_BTABLE_COUNT; i++) {
        mxSetCell(cells, (mwIndex)(RM_TABLE_COUNT + i), mxCreateString(rm_btable[i].name));
    }
    return cells;
}

static const rm_bentry *find_bentry(const char *name)
{
    for (size_t i = 0; i < RM_BTABLE_COUNT; i++) {
        if (strcmp(rm_btable[i].name, name) == 0) {
            return &rm_btable[i];
        }
    }
    return NULL;
}

/* Run a slice or buffer function: any single input selects the single export. */
static void run_bentry(const rm_bentry *entry, int nlhs, const mxArray *const *args,
                       mxArray **result)
{
    const size_t want = (nlhs < 1) ? 1U : (size_t)nlhs;
    if (want > entry->n_out) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s gives %d results", entry->name, (int)entry->n_out);
        return;
    }
    bool single = false;
    for (size_t k = 0; k < entry->n_in; k++) {
        single = single || mxIsSingle(args[k]);
    }
    (single ? entry->call32 : entry->call64)(args, result, want);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_NAME_CAP];
    if ((nrhs < 1) || (nlhs > (int)RM_BMAX_OUT) || !mxIsChar(prhs[0]) ||
        (mxGetString(prhs[0], name, (mwSize)sizeof name) != 0)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "first argument must be a function name");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(RM_MEX_VERSION);
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = function_names();
        return;
    }
    const rm_bentry *bentry = find_bentry(name);
    if (bentry != NULL) {
        if ((size_t)(nrhs - 1) != bentry->n_in) {
            mexErrMsgIdAndTxt(RM_ID_INVALID, "%s needs %d arguments", name, (int)bentry->n_in);
            return;
        }
        run_bentry(bentry, nlhs, &prhs[1], &plhs[0]);
        return;
    }
    const rm_entry *entry = find_entry(name);
    if (entry == NULL) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "unknown function %s", name);
        return;
    }
    if (nlhs > 1) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s gives one result", name);
        return;
    }
    if ((size_t)(nrhs - 1) != entry->n_in) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s needs %d arguments", name, (int)entry->n_in);
        return;
    }
    run_entry(entry, &prhs[1], &plhs[0]);
}
