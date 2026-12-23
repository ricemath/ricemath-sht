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
#include "ricemath_sht_mex_table.h"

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

static void store_result(void *data, bool single, size_t index, double value)
{
    if (single) {
        ((float *)data)[index] = (float)value;
    } else {
        ((double *)data)[index] = value;
    }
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
    mxArray *cells = mxCreateCellMatrix(1, RM_TABLE_COUNT);
    for (size_t i = 0; i < RM_TABLE_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    return cells;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_NAME_CAP];
    if ((nrhs < 1) || (nlhs > 1) || !mxIsChar(prhs[0]) ||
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
    const rm_entry *entry = find_entry(name);
    if (entry == NULL) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "unknown function %s", name);
        return;
    }
    if ((size_t)(nrhs - 1) != entry->n_in) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s needs %d arguments", name, (int)entry->n_in);
        return;
    }
    run_entry(entry, &prhs[1], &plhs[0]);
}
