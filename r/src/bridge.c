/* R boundary for the repository C API. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_sht.h"

static SEXP field(SEXP args, const char *name) {
    SEXP names = Rf_getAttrib(args, R_NamesSymbol);
    for (R_xlen_t i = 0; i < XLENGTH(args); ++i)
        if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) return VECTOR_ELT(args, i);
    Rf_error("missing argument: %s", name);
    return R_NilValue;
}
static double scalar(SEXP x, const char *name) {
    if (!Rf_isNumeric(x) || XLENGTH(x) != 1) Rf_error("%s must be one number", name);
    return Rf_asReal(x);
}
static size_t natural(SEXP x, const char *name) {
    double v = scalar(x, name);
    if (!R_FINITE(v) || v < 0 || v != floor(v) || v > 9007199254740991.0 || v >= (double)SIZE_MAX)
        Rf_error("%s must be a nonnegative exact size integer", name);
    return (size_t)v;
}
static int32_t signed_integer(SEXP x, const char *name) {
    double v = scalar(x, name);
    if (!R_FINITE(v) || v != floor(v) || v < INT32_MIN || v > INT32_MAX)
        Rf_error("%s must be an int32 integer", name);
    return (int32_t)v;
}
static rm_sht_grid grid_value(SEXP x) {
    rm_sht_grid g;
    g.kind = signed_integer(field(x, "kind"), "kind");
    g.count = natural(field(x, "count"), "count");
    g.longitudes = natural(field(x, "longitudes"), "longitudes");
    return g;
}
static void status_error(int32_t status, const rm_sht_detail *d) {
    if (status != RM_SHT_OK)
        Rf_error("ricemath-sht status %d: %.32s: %.128s", status,
                 (const char *)d->argument, (const char *)d->reason);
}
static SEXP call_gauss_legendre_rings(SEXP args) {
    rm_sht_gauss_legendre_rings_args a;
    rm_sht_detail detail = {0};
    size_t n_cosines = natural(field(args, "cosines"), "cosines");
    double *p_cosines = (double *)R_alloc(n_cosines, sizeof(double));
    a.cosines = (rm_sht_output_real){p_cosines, n_cosines};
    size_t n_weights = natural(field(args, "weights"), "weights");
    double *p_weights = (double *)R_alloc(n_weights, sizeof(double));
    a.weights = (rm_sht_output_real){p_weights, n_weights};
    status_error(rm_sht_gauss_legendre_rings(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_cosines = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_cosines * 1));
    for (size_t i = 0; i < n_cosines; ++i) { REAL(out_cosines)[i] = (double)p_cosines[i]; }
    SET_VECTOR_ELT(result, 0, out_cosines);
    SET_STRING_ELT(names, 0, Rf_mkChar("cosines"));
    SEXP out_weights = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_weights * 1));
    for (size_t i = 0; i < n_weights; ++i) { REAL(out_weights)[i] = (double)p_weights[i]; }
    SET_VECTOR_ELT(result, 1, out_weights);
    SET_STRING_ELT(names, 1, Rf_mkChar("weights"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_legendre_column(SEXP args) {
    rm_sht_legendre_column_args a;
    rm_sht_detail detail = {0};
    a.m = natural(field(args, "m"), "m");
    a.cosine = (double)scalar(field(args, "cosine"), "cosine");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_legendre_column(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_legendre_value(SEXP args) {
    rm_sht_legendre_value_args a;
    rm_sht_detail detail = {0};
    a.m = natural(field(args, "m"), "m");
    a.degree = natural(field(args, "degree"), "degree");
    a.x = (double)scalar(field(args, "x"), "x");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_legendre_value(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_ring_weights(SEXP args) {
    rm_sht_ring_weights_args a;
    rm_sht_detail detail = {0};
    a.rings = grid_value(field(args, "rings"));
    size_t n_cosines = natural(field(args, "cosines"), "cosines");
    double *p_cosines = (double *)R_alloc(n_cosines, sizeof(double));
    a.cosines = (rm_sht_output_real){p_cosines, n_cosines};
    size_t n_weights = natural(field(args, "weights"), "weights");
    double *p_weights = (double *)R_alloc(n_weights, sizeof(double));
    a.weights = (rm_sht_output_real){p_weights, n_weights};
    status_error(rm_sht_ring_weights(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_cosines = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_cosines * 1));
    for (size_t i = 0; i < n_cosines; ++i) { REAL(out_cosines)[i] = (double)p_cosines[i]; }
    SET_VECTOR_ELT(result, 0, out_cosines);
    SET_STRING_ELT(names, 0, Rf_mkChar("cosines"));
    SEXP out_weights = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_weights * 1));
    for (size_t i = 0; i < n_weights; ++i) { REAL(out_weights)[i] = (double)p_weights[i]; }
    SET_VECTOR_ELT(result, 1, out_weights);
    SET_STRING_ELT(names, 1, Rf_mkChar("weights"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_coefficient_index(SEXP args) {
    rm_sht_coefficient_index_args a;
    rm_sht_detail detail = {0};
    a.top = natural(field(args, "top"), "top");
    a.l = natural(field(args, "l"), "l");
    a.m = natural(field(args, "m"), "m");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_coefficient_index(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_synthesis_at(SEXP args) {
    rm_sht_synthesis_at_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.longitude = (double)scalar(field(args, "longitude"), "longitude");
    a.cosine = (double)scalar(field(args, "cosine"), "cosine");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_synthesis_at(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_synthesis(SEXP args) {
    rm_sht_synthesis_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.grid = grid_value(field(args, "grid"));
    size_t n_map = natural(field(args, "map"), "map");
    double *p_map = (double *)R_alloc(n_map, sizeof(double));
    a.map = (rm_sht_output_real){p_map, n_map};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_synthesis(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_map = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { REAL(out_map)[i] = (double)p_map[i]; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_analysis(SEXP args) {
    rm_sht_analysis_args a;
    rm_sht_detail detail = {0};
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), REALSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    double *p_map = (double *)R_alloc(n_map, sizeof(double));
    for (size_t i = 0; i < n_map; ++i) p_map[i] = (double)REAL(in_map)[i];
    a.map = (rm_sht_input_real){p_map, n_map};
    a.grid = grid_value(field(args, "grid"));
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    a.coefficients = (rm_sht_output_complex){p_coefficients, n_coefficients};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_analysis(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_synthesis_u(SEXP args) {
    rm_sht_synthesis_u_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    double *p_std_dev = (double *)R_alloc(n_std_dev, sizeof(double));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (double)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    a.grid = grid_value(field(args, "grid"));
    size_t n_map = natural(field(args, "map"), "map");
    double *p_map = (double *)R_alloc(n_map, sizeof(double));
    a.map = (rm_sht_output_real){p_map, n_map};
    size_t n_uncertainty = natural(field(args, "uncertainty"), "uncertainty");
    double *p_uncertainty = (double *)R_alloc(n_uncertainty, sizeof(double));
    a.uncertainty = (rm_sht_output_real){p_uncertainty, n_uncertainty};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_synthesis_u(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_map = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { REAL(out_map)[i] = (double)p_map[i]; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_uncertainty = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_uncertainty * 1));
    for (size_t i = 0; i < n_uncertainty; ++i) { REAL(out_uncertainty)[i] = (double)p_uncertainty[i]; }
    SET_VECTOR_ELT(result, 1, out_uncertainty);
    SET_STRING_ELT(names, 1, Rf_mkChar("uncertainty"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_analysis_u(SEXP args) {
    rm_sht_analysis_u_args a;
    rm_sht_detail detail = {0};
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), REALSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    double *p_map = (double *)R_alloc(n_map, sizeof(double));
    for (size_t i = 0; i < n_map; ++i) p_map[i] = (double)REAL(in_map)[i];
    a.map = (rm_sht_input_real){p_map, n_map};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    double *p_std_dev = (double *)R_alloc(n_std_dev, sizeof(double));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (double)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real){p_std_dev, n_std_dev};
    a.grid = grid_value(field(args, "grid"));
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    a.coefficients = (rm_sht_output_complex){p_coefficients, n_coefficients};
    size_t n_variance = natural(field(args, "variance"), "variance");
    rm_sht_complexvariance *p_variance = (rm_sht_complexvariance *)R_alloc(n_variance, sizeof(rm_sht_complexvariance));
    a.variance = (rm_sht_output_complexvariance){p_variance, n_variance};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_analysis_u(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_variance = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_variance * 3));
    for (size_t i = 0; i < n_variance; ++i) { REAL(out_variance)[3*i+0] = p_variance[i].re; REAL(out_variance)[3*i+1] = p_variance[i].im; REAL(out_variance)[3*i+2] = p_variance[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_variance);
    SET_STRING_ELT(names, 1, Rf_mkChar("variance"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_wigner_d(SEXP args) {
    rm_sht_wigner_d_args a;
    rm_sht_detail detail = {0};
    a.l = natural(field(args, "l"), "l");
    a.beta = (double)scalar(field(args, "beta"), "beta");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_wigner_d(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_rotate(SEXP args) {
    rm_sht_rotate_args a;
    rm_sht_detail detail = {0};
    size_t n_coefficients = (size_t)XLENGTH(field(args, "coefficients"));
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_output_complex){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.alpha = (double)scalar(field(args, "alpha"), "alpha");
    a.beta = (double)scalar(field(args, "beta"), "beta");
    a.gamma = (double)scalar(field(args, "gamma"), "gamma");
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_rotate(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_rotate_u(SEXP args) {
    rm_sht_rotate_u_args a;
    rm_sht_detail detail = {0};
    size_t n_coefficients = (size_t)XLENGTH(field(args, "coefficients"));
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_output_complex){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    double *p_std_dev = (double *)R_alloc(n_std_dev, sizeof(double));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (double)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    a.alpha = (double)scalar(field(args, "alpha"), "alpha");
    a.beta = (double)scalar(field(args, "beta"), "beta");
    a.gamma = (double)scalar(field(args, "gamma"), "gamma");
    size_t n_uncertainty = natural(field(args, "uncertainty"), "uncertainty");
    rm_sht_complexvariance *p_uncertainty = (rm_sht_complexvariance *)R_alloc(n_uncertainty, sizeof(rm_sht_complexvariance));
    a.uncertainty = (rm_sht_output_complexvariance){p_uncertainty, n_uncertainty};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_rotate_u(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_uncertainty = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_uncertainty * 3));
    for (size_t i = 0; i < n_uncertainty; ++i) { REAL(out_uncertainty)[3*i+0] = p_uncertainty[i].re; REAL(out_uncertainty)[3*i+1] = p_uncertainty[i].im; REAL(out_uncertainty)[3*i+2] = p_uncertainty[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_uncertainty);
    SET_STRING_ELT(names, 1, Rf_mkChar("uncertainty"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_power_spectrum(SEXP args) {
    rm_sht_power_spectrum_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_power_spectrum(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_power_spectrum_u(SEXP args) {
    rm_sht_power_spectrum_u_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    double *p_std_dev = (double *)R_alloc(n_std_dev, sizeof(double));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (double)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    size_t n_uncertainty = natural(field(args, "uncertainty"), "uncertainty");
    double *p_uncertainty = (double *)R_alloc(n_uncertainty, sizeof(double));
    a.uncertainty = (rm_sht_output_real){p_uncertainty, n_uncertainty};
    size_t n_noise_bias = natural(field(args, "noise_bias"), "noise_bias");
    double *p_noise_bias = (double *)R_alloc(n_noise_bias, sizeof(double));
    a.noise_bias = (rm_sht_output_real){p_noise_bias, n_noise_bias};
    status_error(rm_sht_power_spectrum_u(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    SEXP out_uncertainty = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_uncertainty * 1));
    for (size_t i = 0; i < n_uncertainty; ++i) { REAL(out_uncertainty)[i] = (double)p_uncertainty[i]; }
    SET_VECTOR_ELT(result, 1, out_uncertainty);
    SET_STRING_ELT(names, 1, Rf_mkChar("uncertainty"));
    SEXP out_noise_bias = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_noise_bias * 1));
    for (size_t i = 0; i < n_noise_bias; ++i) { REAL(out_noise_bias)[i] = (double)p_noise_bias[i]; }
    SET_VECTOR_ELT(result, 2, out_noise_bias);
    SET_STRING_ELT(names, 2, Rf_mkChar("noise_bias"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_spin_column(SEXP args) {
    rm_sht_spin_column_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    a.m = signed_integer(field(args, "m"), "m");
    a.theta = (double)scalar(field(args, "theta"), "theta");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_spin_column(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_value(SEXP args) {
    rm_sht_spin_value_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    a.m = signed_integer(field(args, "m"), "m");
    a.degree = natural(field(args, "degree"), "degree");
    a.theta = (double)scalar(field(args, "theta"), "theta");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_spin_value(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_equal_area_rings(SEXP args) {
    rm_sht_equal_area_rings_args a;
    rm_sht_detail detail = {0};
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_out = natural(field(args, "out"), "out");
    double *p_out = (double *)R_alloc(n_out, sizeof(double));
    a.out = (rm_sht_output_real){p_out, n_out};
    status_error(rm_sht_equal_area_rings(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_scratch_len(SEXP args) {
    rm_sht_spin_scratch_len_args a;
    rm_sht_detail detail = {0};
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_spin_scratch_len(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_equal_area_pixels(SEXP args) {
    rm_sht_equal_area_pixels_args a;
    rm_sht_detail detail = {0};
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_equal_area_pixels(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_coefficient_index(SEXP args) {
    rm_sht_spin_coefficient_index_args a;
    rm_sht_detail detail = {0};
    a.top = natural(field(args, "top"), "top");
    a.l = natural(field(args, "l"), "l");
    a.m = signed_integer(field(args, "m"), "m");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_spin_coefficient_index(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_synthesis(SEXP args) {
    rm_sht_spin_synthesis_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_map = natural(field(args, "map"), "map");
    rm_sht_complex *p_map = (rm_sht_complex *)R_alloc(n_map, sizeof(rm_sht_complex));
    a.map = (rm_sht_output_complex){p_map, n_map};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_spin_synthesis(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_map = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { COMPLEX(out_map)[i].r = p_map[i].re; COMPLEX(out_map)[i].i = p_map[i].im; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_spin_analysis(SEXP args) {
    rm_sht_spin_analysis_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), CPLXSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    rm_sht_complex *p_map = (rm_sht_complex *)R_alloc(n_map, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_map; ++i) { p_map[i].re = (double)COMPLEX(in_map)[i].r; p_map[i].im = (double)COMPLEX(in_map)[i].i; }
    a.map = (rm_sht_input_complex){p_map, n_map};
    a.n_side = natural(field(args, "n_side"), "n_side");
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    a.coefficients = (rm_sht_output_complex){p_coefficients, n_coefficients};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_spin_analysis(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_spin_analysis_refined(SEXP args) {
    rm_sht_spin_analysis_refined_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), CPLXSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    rm_sht_complex *p_map = (rm_sht_complex *)R_alloc(n_map, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_map; ++i) { p_map[i].re = (double)COMPLEX(in_map)[i].r; p_map[i].im = (double)COMPLEX(in_map)[i].i; }
    a.map = (rm_sht_input_complex){p_map, n_map};
    a.n_side = natural(field(args, "n_side"), "n_side");
    a.top = natural(field(args, "top"), "top");
    a.iterations = natural(field(args, "iterations"), "iterations");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    a.coefficients = (rm_sht_output_complex){p_coefficients, n_coefficients};
    size_t n_residual = natural(field(args, "residual"), "residual");
    rm_sht_complex *p_residual = (rm_sht_complex *)R_alloc(n_residual, sizeof(rm_sht_complex));
    a.residual = (rm_sht_output_complex){p_residual, n_residual};
    size_t n_delta = natural(field(args, "delta"), "delta");
    rm_sht_complex *p_delta = (rm_sht_complex *)R_alloc(n_delta, sizeof(rm_sht_complex));
    a.delta = (rm_sht_output_complex){p_delta, n_delta};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_spin_analysis_refined(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 4));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 4));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_residual = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_residual * 1));
    for (size_t i = 0; i < n_residual; ++i) { COMPLEX(out_residual)[i].r = p_residual[i].re; COMPLEX(out_residual)[i].i = p_residual[i].im; }
    SET_VECTOR_ELT(result, 1, out_residual);
    SET_STRING_ELT(names, 1, Rf_mkChar("residual"));
    SEXP out_delta = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_delta * 1));
    for (size_t i = 0; i < n_delta; ++i) { COMPLEX(out_delta)[i].r = p_delta[i].re; COMPLEX(out_delta)[i].i = p_delta[i].im; }
    SET_VECTOR_ELT(result, 2, out_delta);
    SET_STRING_ELT(names, 2, Rf_mkChar("delta"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 3, out_scratch);
    SET_STRING_ELT(names, 3, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_spin_synthesis_u(SEXP args) {
    rm_sht_spin_synthesis_u_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (double)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (double)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    double *p_std_dev = (double *)R_alloc(n_std_dev, sizeof(double));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (double)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_map = natural(field(args, "map"), "map");
    rm_sht_complex *p_map = (rm_sht_complex *)R_alloc(n_map, sizeof(rm_sht_complex));
    a.map = (rm_sht_output_complex){p_map, n_map};
    size_t n_variance = natural(field(args, "variance"), "variance");
    rm_sht_complexvariance *p_variance = (rm_sht_complexvariance *)R_alloc(n_variance, sizeof(rm_sht_complexvariance));
    a.variance = (rm_sht_output_complexvariance){p_variance, n_variance};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_spin_synthesis_u(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_map = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { COMPLEX(out_map)[i].r = p_map[i].re; COMPLEX(out_map)[i].i = p_map[i].im; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_variance = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_variance * 3));
    for (size_t i = 0; i < n_variance; ++i) { REAL(out_variance)[3*i+0] = p_variance[i].re; REAL(out_variance)[3*i+1] = p_variance[i].im; REAL(out_variance)[3*i+2] = p_variance[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_variance);
    SET_STRING_ELT(names, 1, Rf_mkChar("variance"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_spin_analysis_u(SEXP args) {
    rm_sht_spin_analysis_u_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), CPLXSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    rm_sht_complex *p_map = (rm_sht_complex *)R_alloc(n_map, sizeof(rm_sht_complex));
    for (size_t i = 0; i < n_map; ++i) { p_map[i].re = (double)COMPLEX(in_map)[i].r; p_map[i].im = (double)COMPLEX(in_map)[i].i; }
    a.map = (rm_sht_input_complex){p_map, n_map};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    double *p_std_dev = (double *)R_alloc(n_std_dev, sizeof(double));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (double)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real){p_std_dev, n_std_dev};
    a.n_side = natural(field(args, "n_side"), "n_side");
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex *p_coefficients = (rm_sht_complex *)R_alloc(n_coefficients, sizeof(rm_sht_complex));
    a.coefficients = (rm_sht_output_complex){p_coefficients, n_coefficients};
    size_t n_variance = natural(field(args, "variance"), "variance");
    rm_sht_complexvariance *p_variance = (rm_sht_complexvariance *)R_alloc(n_variance, sizeof(rm_sht_complexvariance));
    a.variance = (rm_sht_output_complexvariance){p_variance, n_variance};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    double *p_scratch = (double *)R_alloc(n_scratch, sizeof(double));
    a.scratch = (rm_sht_output_real){p_scratch, n_scratch};
    status_error(rm_sht_spin_analysis_u(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_variance = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_variance * 3));
    for (size_t i = 0; i < n_variance; ++i) { REAL(out_variance)[3*i+0] = p_variance[i].re; REAL(out_variance)[3*i+1] = p_variance[i].im; REAL(out_variance)[3*i+2] = p_variance[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_variance);
    SET_STRING_ELT(names, 1, Rf_mkChar("variance"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_polar(SEXP args) {
    rm_sht_polar_args a;
    rm_sht_detail detail = {0};
    SEXP in_value = PROTECT(Rf_coerceVector(field(args, "value"), CPLXSXP));
    if (XLENGTH(in_value) != 1) Rf_error("value must have one complex value");
    a.value = (rm_sht_complex){COMPLEX(in_value)[0].r, COMPLEX(in_value)[0].i};
    SEXP in_variance = PROTECT(Rf_coerceVector(field(args, "variance"), REALSXP));
    if (XLENGTH(in_variance) != 3) Rf_error("variance must have three values");
    a.variance = (rm_sht_complexvariance){REAL(in_variance)[0], REAL(in_variance)[1], REAL(in_variance)[2]};
    size_t n_out = natural(field(args, "out"), "out");
    rm_sht_polar_result *p_out = (rm_sht_polar_result *)R_alloc(n_out, sizeof(rm_sht_polar_result));
    a.out = (rm_sht_output_polar){p_out, n_out};
    status_error(rm_sht_polar(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 4));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[4*i+0] = p_out[i].amplitude; REAL(out_out)[4*i+1] = p_out[i].amplitude_std_dev; REAL(out_out)[4*i+2] = p_out[i].phase; REAL(out_out)[4*i+3] = p_out[i].phase_std_dev; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_grid_scratch_len(SEXP args) {
    rm_sht_grid_scratch_len_args a;
    rm_sht_detail detail = {0};
    a.grid = grid_value(field(args, "grid"));
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_grid_scratch_len(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_gauss_legendre_rings_f32(SEXP args) {
    rm_sht_gauss_legendre_rings_f32_args a;
    rm_sht_detail detail = {0};
    size_t n_cosines = natural(field(args, "cosines"), "cosines");
    float *p_cosines = (float *)R_alloc(n_cosines, sizeof(float));
    a.cosines = (rm_sht_output_real_f32){p_cosines, n_cosines};
    size_t n_weights = natural(field(args, "weights"), "weights");
    float *p_weights = (float *)R_alloc(n_weights, sizeof(float));
    a.weights = (rm_sht_output_real_f32){p_weights, n_weights};
    status_error(rm_sht_gauss_legendre_rings_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_cosines = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_cosines * 1));
    for (size_t i = 0; i < n_cosines; ++i) { REAL(out_cosines)[i] = (double)p_cosines[i]; }
    SET_VECTOR_ELT(result, 0, out_cosines);
    SET_STRING_ELT(names, 0, Rf_mkChar("cosines"));
    SEXP out_weights = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_weights * 1));
    for (size_t i = 0; i < n_weights; ++i) { REAL(out_weights)[i] = (double)p_weights[i]; }
    SET_VECTOR_ELT(result, 1, out_weights);
    SET_STRING_ELT(names, 1, Rf_mkChar("weights"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_legendre_column_f32(SEXP args) {
    rm_sht_legendre_column_f32_args a;
    rm_sht_detail detail = {0};
    a.m = natural(field(args, "m"), "m");
    a.cosine = (float)scalar(field(args, "cosine"), "cosine");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_legendre_column_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_legendre_value_f32(SEXP args) {
    rm_sht_legendre_value_f32_args a;
    rm_sht_detail detail = {0};
    a.m = natural(field(args, "m"), "m");
    a.degree = natural(field(args, "degree"), "degree");
    a.x = (float)scalar(field(args, "x"), "x");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_legendre_value_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_ring_weights_f32(SEXP args) {
    rm_sht_ring_weights_f32_args a;
    rm_sht_detail detail = {0};
    a.rings = grid_value(field(args, "rings"));
    size_t n_cosines = natural(field(args, "cosines"), "cosines");
    float *p_cosines = (float *)R_alloc(n_cosines, sizeof(float));
    a.cosines = (rm_sht_output_real_f32){p_cosines, n_cosines};
    size_t n_weights = natural(field(args, "weights"), "weights");
    float *p_weights = (float *)R_alloc(n_weights, sizeof(float));
    a.weights = (rm_sht_output_real_f32){p_weights, n_weights};
    status_error(rm_sht_ring_weights_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_cosines = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_cosines * 1));
    for (size_t i = 0; i < n_cosines; ++i) { REAL(out_cosines)[i] = (double)p_cosines[i]; }
    SET_VECTOR_ELT(result, 0, out_cosines);
    SET_STRING_ELT(names, 0, Rf_mkChar("cosines"));
    SEXP out_weights = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_weights * 1));
    for (size_t i = 0; i < n_weights; ++i) { REAL(out_weights)[i] = (double)p_weights[i]; }
    SET_VECTOR_ELT(result, 1, out_weights);
    SET_STRING_ELT(names, 1, Rf_mkChar("weights"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_coefficient_index_f32(SEXP args) {
    rm_sht_coefficient_index_f32_args a;
    rm_sht_detail detail = {0};
    a.top = natural(field(args, "top"), "top");
    a.l = natural(field(args, "l"), "l");
    a.m = natural(field(args, "m"), "m");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_coefficient_index_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_synthesis_at_f32(SEXP args) {
    rm_sht_synthesis_at_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex_f32){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.longitude = (float)scalar(field(args, "longitude"), "longitude");
    a.cosine = (float)scalar(field(args, "cosine"), "cosine");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_synthesis_at_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_synthesis_f32(SEXP args) {
    rm_sht_synthesis_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex_f32){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.grid = grid_value(field(args, "grid"));
    size_t n_map = natural(field(args, "map"), "map");
    float *p_map = (float *)R_alloc(n_map, sizeof(float));
    a.map = (rm_sht_output_real_f32){p_map, n_map};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_synthesis_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_map = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { REAL(out_map)[i] = (double)p_map[i]; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_analysis_f32(SEXP args) {
    rm_sht_analysis_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), REALSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    float *p_map = (float *)R_alloc(n_map, sizeof(float));
    for (size_t i = 0; i < n_map; ++i) p_map[i] = (float)REAL(in_map)[i];
    a.map = (rm_sht_input_real_f32){p_map, n_map};
    a.grid = grid_value(field(args, "grid"));
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    a.coefficients = (rm_sht_output_complex_f32){p_coefficients, n_coefficients};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_analysis_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_synthesis_u_f32(SEXP args) {
    rm_sht_synthesis_u_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex_f32){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    float *p_std_dev = (float *)R_alloc(n_std_dev, sizeof(float));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (float)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real_f32){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    a.grid = grid_value(field(args, "grid"));
    size_t n_map = natural(field(args, "map"), "map");
    float *p_map = (float *)R_alloc(n_map, sizeof(float));
    a.map = (rm_sht_output_real_f32){p_map, n_map};
    size_t n_uncertainty = natural(field(args, "uncertainty"), "uncertainty");
    float *p_uncertainty = (float *)R_alloc(n_uncertainty, sizeof(float));
    a.uncertainty = (rm_sht_output_real_f32){p_uncertainty, n_uncertainty};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_synthesis_u_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_map = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { REAL(out_map)[i] = (double)p_map[i]; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_uncertainty = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_uncertainty * 1));
    for (size_t i = 0; i < n_uncertainty; ++i) { REAL(out_uncertainty)[i] = (double)p_uncertainty[i]; }
    SET_VECTOR_ELT(result, 1, out_uncertainty);
    SET_STRING_ELT(names, 1, Rf_mkChar("uncertainty"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_analysis_u_f32(SEXP args) {
    rm_sht_analysis_u_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), REALSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    float *p_map = (float *)R_alloc(n_map, sizeof(float));
    for (size_t i = 0; i < n_map; ++i) p_map[i] = (float)REAL(in_map)[i];
    a.map = (rm_sht_input_real_f32){p_map, n_map};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    float *p_std_dev = (float *)R_alloc(n_std_dev, sizeof(float));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (float)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real_f32){p_std_dev, n_std_dev};
    a.grid = grid_value(field(args, "grid"));
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    a.coefficients = (rm_sht_output_complex_f32){p_coefficients, n_coefficients};
    size_t n_variance = natural(field(args, "variance"), "variance");
    rm_sht_complexvariance_f32 *p_variance = (rm_sht_complexvariance_f32 *)R_alloc(n_variance, sizeof(rm_sht_complexvariance_f32));
    a.variance = (rm_sht_output_complexvariance_f32){p_variance, n_variance};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_analysis_u_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_variance = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_variance * 3));
    for (size_t i = 0; i < n_variance; ++i) { REAL(out_variance)[3*i+0] = p_variance[i].re; REAL(out_variance)[3*i+1] = p_variance[i].im; REAL(out_variance)[3*i+2] = p_variance[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_variance);
    SET_STRING_ELT(names, 1, Rf_mkChar("variance"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_wigner_d_f32(SEXP args) {
    rm_sht_wigner_d_f32_args a;
    rm_sht_detail detail = {0};
    a.l = natural(field(args, "l"), "l");
    a.beta = (float)scalar(field(args, "beta"), "beta");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_wigner_d_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_rotate_f32(SEXP args) {
    rm_sht_rotate_f32_args a;
    rm_sht_detail detail = {0};
    size_t n_coefficients = (size_t)XLENGTH(field(args, "coefficients"));
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_output_complex_f32){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.alpha = (float)scalar(field(args, "alpha"), "alpha");
    a.beta = (float)scalar(field(args, "beta"), "beta");
    a.gamma = (float)scalar(field(args, "gamma"), "gamma");
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_rotate_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_rotate_u_f32(SEXP args) {
    rm_sht_rotate_u_f32_args a;
    rm_sht_detail detail = {0};
    size_t n_coefficients = (size_t)XLENGTH(field(args, "coefficients"));
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_output_complex_f32){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    float *p_std_dev = (float *)R_alloc(n_std_dev, sizeof(float));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (float)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real_f32){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    a.alpha = (float)scalar(field(args, "alpha"), "alpha");
    a.beta = (float)scalar(field(args, "beta"), "beta");
    a.gamma = (float)scalar(field(args, "gamma"), "gamma");
    size_t n_uncertainty = natural(field(args, "uncertainty"), "uncertainty");
    rm_sht_complexvariance_f32 *p_uncertainty = (rm_sht_complexvariance_f32 *)R_alloc(n_uncertainty, sizeof(rm_sht_complexvariance_f32));
    a.uncertainty = (rm_sht_output_complexvariance_f32){p_uncertainty, n_uncertainty};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_rotate_u_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_uncertainty = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_uncertainty * 3));
    for (size_t i = 0; i < n_uncertainty; ++i) { REAL(out_uncertainty)[3*i+0] = p_uncertainty[i].re; REAL(out_uncertainty)[3*i+1] = p_uncertainty[i].im; REAL(out_uncertainty)[3*i+2] = p_uncertainty[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_uncertainty);
    SET_STRING_ELT(names, 1, Rf_mkChar("uncertainty"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_power_spectrum_f32(SEXP args) {
    rm_sht_power_spectrum_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex_f32){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_power_spectrum_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(4);
    return result;
}

static SEXP call_power_spectrum_u_f32(SEXP args) {
    rm_sht_power_spectrum_u_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex_f32){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    float *p_std_dev = (float *)R_alloc(n_std_dev, sizeof(float));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (float)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real_f32){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    size_t n_uncertainty = natural(field(args, "uncertainty"), "uncertainty");
    float *p_uncertainty = (float *)R_alloc(n_uncertainty, sizeof(float));
    a.uncertainty = (rm_sht_output_real_f32){p_uncertainty, n_uncertainty};
    size_t n_noise_bias = natural(field(args, "noise_bias"), "noise_bias");
    float *p_noise_bias = (float *)R_alloc(n_noise_bias, sizeof(float));
    a.noise_bias = (rm_sht_output_real_f32){p_noise_bias, n_noise_bias};
    status_error(rm_sht_power_spectrum_u_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    SEXP out_uncertainty = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_uncertainty * 1));
    for (size_t i = 0; i < n_uncertainty; ++i) { REAL(out_uncertainty)[i] = (double)p_uncertainty[i]; }
    SET_VECTOR_ELT(result, 1, out_uncertainty);
    SET_STRING_ELT(names, 1, Rf_mkChar("uncertainty"));
    SEXP out_noise_bias = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_noise_bias * 1));
    for (size_t i = 0; i < n_noise_bias; ++i) { REAL(out_noise_bias)[i] = (double)p_noise_bias[i]; }
    SET_VECTOR_ELT(result, 2, out_noise_bias);
    SET_STRING_ELT(names, 2, Rf_mkChar("noise_bias"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_spin_column_f32(SEXP args) {
    rm_sht_spin_column_f32_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    a.m = signed_integer(field(args, "m"), "m");
    a.theta = (float)scalar(field(args, "theta"), "theta");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_spin_column_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_value_f32(SEXP args) {
    rm_sht_spin_value_f32_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    a.m = signed_integer(field(args, "m"), "m");
    a.degree = natural(field(args, "degree"), "degree");
    a.theta = (float)scalar(field(args, "theta"), "theta");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_spin_value_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_equal_area_rings_f32(SEXP args) {
    rm_sht_equal_area_rings_f32_args a;
    rm_sht_detail detail = {0};
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_out = natural(field(args, "out"), "out");
    float *p_out = (float *)R_alloc(n_out, sizeof(float));
    a.out = (rm_sht_output_real_f32){p_out, n_out};
    status_error(rm_sht_equal_area_rings_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_scratch_len_f32(SEXP args) {
    rm_sht_spin_scratch_len_f32_args a;
    rm_sht_detail detail = {0};
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_spin_scratch_len_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_equal_area_pixels_f32(SEXP args) {
    rm_sht_equal_area_pixels_f32_args a;
    rm_sht_detail detail = {0};
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_equal_area_pixels_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_coefficient_index_f32(SEXP args) {
    rm_sht_spin_coefficient_index_f32_args a;
    rm_sht_detail detail = {0};
    a.top = natural(field(args, "top"), "top");
    a.l = natural(field(args, "l"), "l");
    a.m = signed_integer(field(args, "m"), "m");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_spin_coefficient_index_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP call_spin_synthesis_f32(SEXP args) {
    rm_sht_spin_synthesis_f32_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex_f32){p_coefficients, n_coefficients};
    a.top = natural(field(args, "top"), "top");
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_map = natural(field(args, "map"), "map");
    rm_sht_complex_f32 *p_map = (rm_sht_complex_f32 *)R_alloc(n_map, sizeof(rm_sht_complex_f32));
    a.map = (rm_sht_output_complex_f32){p_map, n_map};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_spin_synthesis_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_map = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { COMPLEX(out_map)[i].r = p_map[i].re; COMPLEX(out_map)[i].i = p_map[i].im; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_spin_analysis_f32(SEXP args) {
    rm_sht_spin_analysis_f32_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), CPLXSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    rm_sht_complex_f32 *p_map = (rm_sht_complex_f32 *)R_alloc(n_map, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_map; ++i) { p_map[i].re = (float)COMPLEX(in_map)[i].r; p_map[i].im = (float)COMPLEX(in_map)[i].i; }
    a.map = (rm_sht_input_complex_f32){p_map, n_map};
    a.n_side = natural(field(args, "n_side"), "n_side");
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    a.coefficients = (rm_sht_output_complex_f32){p_coefficients, n_coefficients};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_spin_analysis_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 1, out_scratch);
    SET_STRING_ELT(names, 1, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_spin_analysis_refined_f32(SEXP args) {
    rm_sht_spin_analysis_refined_f32_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), CPLXSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    rm_sht_complex_f32 *p_map = (rm_sht_complex_f32 *)R_alloc(n_map, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_map; ++i) { p_map[i].re = (float)COMPLEX(in_map)[i].r; p_map[i].im = (float)COMPLEX(in_map)[i].i; }
    a.map = (rm_sht_input_complex_f32){p_map, n_map};
    a.n_side = natural(field(args, "n_side"), "n_side");
    a.top = natural(field(args, "top"), "top");
    a.iterations = natural(field(args, "iterations"), "iterations");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    a.coefficients = (rm_sht_output_complex_f32){p_coefficients, n_coefficients};
    size_t n_residual = natural(field(args, "residual"), "residual");
    rm_sht_complex_f32 *p_residual = (rm_sht_complex_f32 *)R_alloc(n_residual, sizeof(rm_sht_complex_f32));
    a.residual = (rm_sht_output_complex_f32){p_residual, n_residual};
    size_t n_delta = natural(field(args, "delta"), "delta");
    rm_sht_complex_f32 *p_delta = (rm_sht_complex_f32 *)R_alloc(n_delta, sizeof(rm_sht_complex_f32));
    a.delta = (rm_sht_output_complex_f32){p_delta, n_delta};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_spin_analysis_refined_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 4));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 4));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_residual = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_residual * 1));
    for (size_t i = 0; i < n_residual; ++i) { COMPLEX(out_residual)[i].r = p_residual[i].re; COMPLEX(out_residual)[i].i = p_residual[i].im; }
    SET_VECTOR_ELT(result, 1, out_residual);
    SET_STRING_ELT(names, 1, Rf_mkChar("residual"));
    SEXP out_delta = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_delta * 1));
    for (size_t i = 0; i < n_delta; ++i) { COMPLEX(out_delta)[i].r = p_delta[i].re; COMPLEX(out_delta)[i].i = p_delta[i].im; }
    SET_VECTOR_ELT(result, 2, out_delta);
    SET_STRING_ELT(names, 2, Rf_mkChar("delta"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 3, out_scratch);
    SET_STRING_ELT(names, 3, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_spin_synthesis_u_f32(SEXP args) {
    rm_sht_spin_synthesis_u_f32_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_coefficients = PROTECT(Rf_coerceVector(field(args, "coefficients"), CPLXSXP));
    size_t n_coefficients = (size_t)XLENGTH(in_coefficients) / 1;
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_coefficients; ++i) { p_coefficients[i].re = (float)COMPLEX(in_coefficients)[i].r; p_coefficients[i].im = (float)COMPLEX(in_coefficients)[i].i; }
    a.coefficients = (rm_sht_input_complex_f32){p_coefficients, n_coefficients};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    float *p_std_dev = (float *)R_alloc(n_std_dev, sizeof(float));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (float)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real_f32){p_std_dev, n_std_dev};
    a.top = natural(field(args, "top"), "top");
    a.n_side = natural(field(args, "n_side"), "n_side");
    size_t n_map = natural(field(args, "map"), "map");
    rm_sht_complex_f32 *p_map = (rm_sht_complex_f32 *)R_alloc(n_map, sizeof(rm_sht_complex_f32));
    a.map = (rm_sht_output_complex_f32){p_map, n_map};
    size_t n_variance = natural(field(args, "variance"), "variance");
    rm_sht_complexvariance_f32 *p_variance = (rm_sht_complexvariance_f32 *)R_alloc(n_variance, sizeof(rm_sht_complexvariance_f32));
    a.variance = (rm_sht_output_complexvariance_f32){p_variance, n_variance};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_spin_synthesis_u_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_map = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_map * 1));
    for (size_t i = 0; i < n_map; ++i) { COMPLEX(out_map)[i].r = p_map[i].re; COMPLEX(out_map)[i].i = p_map[i].im; }
    SET_VECTOR_ELT(result, 0, out_map);
    SET_STRING_ELT(names, 0, Rf_mkChar("map"));
    SEXP out_variance = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_variance * 3));
    for (size_t i = 0; i < n_variance; ++i) { REAL(out_variance)[3*i+0] = p_variance[i].re; REAL(out_variance)[3*i+1] = p_variance[i].im; REAL(out_variance)[3*i+2] = p_variance[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_variance);
    SET_STRING_ELT(names, 1, Rf_mkChar("variance"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_spin_analysis_u_f32(SEXP args) {
    rm_sht_spin_analysis_u_f32_args a;
    rm_sht_detail detail = {0};
    a.spin = signed_integer(field(args, "spin"), "spin");
    SEXP in_map = PROTECT(Rf_coerceVector(field(args, "map"), CPLXSXP));
    size_t n_map = (size_t)XLENGTH(in_map) / 1;
    rm_sht_complex_f32 *p_map = (rm_sht_complex_f32 *)R_alloc(n_map, sizeof(rm_sht_complex_f32));
    for (size_t i = 0; i < n_map; ++i) { p_map[i].re = (float)COMPLEX(in_map)[i].r; p_map[i].im = (float)COMPLEX(in_map)[i].i; }
    a.map = (rm_sht_input_complex_f32){p_map, n_map};
    SEXP in_std_dev = PROTECT(Rf_coerceVector(field(args, "std_dev"), REALSXP));
    size_t n_std_dev = (size_t)XLENGTH(in_std_dev) / 1;
    float *p_std_dev = (float *)R_alloc(n_std_dev, sizeof(float));
    for (size_t i = 0; i < n_std_dev; ++i) p_std_dev[i] = (float)REAL(in_std_dev)[i];
    a.std_dev = (rm_sht_input_real_f32){p_std_dev, n_std_dev};
    a.n_side = natural(field(args, "n_side"), "n_side");
    a.top = natural(field(args, "top"), "top");
    size_t n_coefficients = natural(field(args, "coefficients"), "coefficients");
    rm_sht_complex_f32 *p_coefficients = (rm_sht_complex_f32 *)R_alloc(n_coefficients, sizeof(rm_sht_complex_f32));
    a.coefficients = (rm_sht_output_complex_f32){p_coefficients, n_coefficients};
    size_t n_variance = natural(field(args, "variance"), "variance");
    rm_sht_complexvariance_f32 *p_variance = (rm_sht_complexvariance_f32 *)R_alloc(n_variance, sizeof(rm_sht_complexvariance_f32));
    a.variance = (rm_sht_output_complexvariance_f32){p_variance, n_variance};
    size_t n_scratch = natural(field(args, "scratch"), "scratch");
    float *p_scratch = (float *)R_alloc(n_scratch, sizeof(float));
    a.scratch = (rm_sht_output_real_f32){p_scratch, n_scratch};
    status_error(rm_sht_spin_analysis_u_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SEXP out_coefficients = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)n_coefficients * 1));
    for (size_t i = 0; i < n_coefficients; ++i) { COMPLEX(out_coefficients)[i].r = p_coefficients[i].re; COMPLEX(out_coefficients)[i].i = p_coefficients[i].im; }
    SET_VECTOR_ELT(result, 0, out_coefficients);
    SET_STRING_ELT(names, 0, Rf_mkChar("coefficients"));
    SEXP out_variance = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_variance * 3));
    for (size_t i = 0; i < n_variance; ++i) { REAL(out_variance)[3*i+0] = p_variance[i].re; REAL(out_variance)[3*i+1] = p_variance[i].im; REAL(out_variance)[3*i+2] = p_variance[i].covariance; }
    SET_VECTOR_ELT(result, 1, out_variance);
    SET_STRING_ELT(names, 1, Rf_mkChar("variance"));
    SEXP out_scratch = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_scratch * 1));
    for (size_t i = 0; i < n_scratch; ++i) { REAL(out_scratch)[i] = (double)p_scratch[i]; }
    SET_VECTOR_ELT(result, 2, out_scratch);
    SET_STRING_ELT(names, 2, Rf_mkChar("scratch"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(7);
    return result;
}

static SEXP call_polar_f32(SEXP args) {
    rm_sht_polar_f32_args a;
    rm_sht_detail detail = {0};
    SEXP in_value = PROTECT(Rf_coerceVector(field(args, "value"), CPLXSXP));
    if (XLENGTH(in_value) != 1) Rf_error("value must have one complex value");
    a.value = (rm_sht_complex_f32){COMPLEX(in_value)[0].r, COMPLEX(in_value)[0].i};
    SEXP in_variance = PROTECT(Rf_coerceVector(field(args, "variance"), REALSXP));
    if (XLENGTH(in_variance) != 3) Rf_error("variance must have three values");
    a.variance = (rm_sht_complexvariance_f32){REAL(in_variance)[0], REAL(in_variance)[1], REAL(in_variance)[2]};
    size_t n_out = natural(field(args, "out"), "out");
    rm_sht_polar_result_f32 *p_out = (rm_sht_polar_result_f32 *)R_alloc(n_out, sizeof(rm_sht_polar_result_f32));
    a.out = (rm_sht_output_polar_f32){p_out, n_out};
    status_error(rm_sht_polar_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 4));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[4*i+0] = p_out[i].amplitude; REAL(out_out)[4*i+1] = p_out[i].amplitude_std_dev; REAL(out_out)[4*i+2] = p_out[i].phase; REAL(out_out)[4*i+3] = p_out[i].phase_std_dev; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(5);
    return result;
}

static SEXP call_grid_scratch_len_f32(SEXP args) {
    rm_sht_grid_scratch_len_f32_args a;
    rm_sht_detail detail = {0};
    a.grid = grid_value(field(args, "grid"));
    a.top = natural(field(args, "top"), "top");
    size_t n_out = natural(field(args, "out"), "out");
    size_t *p_out = (size_t *)R_alloc(n_out, sizeof(size_t));
    a.out = (rm_sht_output_size){p_out, n_out};
    status_error(rm_sht_grid_scratch_len_f32(a, &detail), &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP out_out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n_out * 1));
    for (size_t i = 0; i < n_out; ++i) { REAL(out_out)[i] = (double)p_out[i]; }
    SET_VECTOR_ELT(result, 0, out_out);
    SET_STRING_ELT(names, 0, Rf_mkChar("out"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}
static const R_CallMethodDef methods[] = {
    {"sht_gauss_legendre_rings", (DL_FUNC)&call_gauss_legendre_rings, 1},
    {"sht_legendre_column", (DL_FUNC)&call_legendre_column, 1},
    {"sht_legendre_value", (DL_FUNC)&call_legendre_value, 1},
    {"sht_ring_weights", (DL_FUNC)&call_ring_weights, 1},
    {"sht_coefficient_index", (DL_FUNC)&call_coefficient_index, 1},
    {"sht_synthesis_at", (DL_FUNC)&call_synthesis_at, 1},
    {"sht_synthesis", (DL_FUNC)&call_synthesis, 1},
    {"sht_analysis", (DL_FUNC)&call_analysis, 1},
    {"sht_synthesis_u", (DL_FUNC)&call_synthesis_u, 1},
    {"sht_analysis_u", (DL_FUNC)&call_analysis_u, 1},
    {"sht_wigner_d", (DL_FUNC)&call_wigner_d, 1},
    {"sht_rotate", (DL_FUNC)&call_rotate, 1},
    {"sht_rotate_u", (DL_FUNC)&call_rotate_u, 1},
    {"sht_power_spectrum", (DL_FUNC)&call_power_spectrum, 1},
    {"sht_power_spectrum_u", (DL_FUNC)&call_power_spectrum_u, 1},
    {"sht_spin_column", (DL_FUNC)&call_spin_column, 1},
    {"sht_spin_value", (DL_FUNC)&call_spin_value, 1},
    {"sht_equal_area_rings", (DL_FUNC)&call_equal_area_rings, 1},
    {"sht_spin_scratch_len", (DL_FUNC)&call_spin_scratch_len, 1},
    {"sht_equal_area_pixels", (DL_FUNC)&call_equal_area_pixels, 1},
    {"sht_spin_coefficient_index", (DL_FUNC)&call_spin_coefficient_index, 1},
    {"sht_spin_synthesis", (DL_FUNC)&call_spin_synthesis, 1},
    {"sht_spin_analysis", (DL_FUNC)&call_spin_analysis, 1},
    {"sht_spin_analysis_refined", (DL_FUNC)&call_spin_analysis_refined, 1},
    {"sht_spin_synthesis_u", (DL_FUNC)&call_spin_synthesis_u, 1},
    {"sht_spin_analysis_u", (DL_FUNC)&call_spin_analysis_u, 1},
    {"sht_polar", (DL_FUNC)&call_polar, 1},
    {"sht_grid_scratch_len", (DL_FUNC)&call_grid_scratch_len, 1},
    {"sht_gauss_legendre_rings_f32", (DL_FUNC)&call_gauss_legendre_rings_f32, 1},
    {"sht_legendre_column_f32", (DL_FUNC)&call_legendre_column_f32, 1},
    {"sht_legendre_value_f32", (DL_FUNC)&call_legendre_value_f32, 1},
    {"sht_ring_weights_f32", (DL_FUNC)&call_ring_weights_f32, 1},
    {"sht_coefficient_index_f32", (DL_FUNC)&call_coefficient_index_f32, 1},
    {"sht_synthesis_at_f32", (DL_FUNC)&call_synthesis_at_f32, 1},
    {"sht_synthesis_f32", (DL_FUNC)&call_synthesis_f32, 1},
    {"sht_analysis_f32", (DL_FUNC)&call_analysis_f32, 1},
    {"sht_synthesis_u_f32", (DL_FUNC)&call_synthesis_u_f32, 1},
    {"sht_analysis_u_f32", (DL_FUNC)&call_analysis_u_f32, 1},
    {"sht_wigner_d_f32", (DL_FUNC)&call_wigner_d_f32, 1},
    {"sht_rotate_f32", (DL_FUNC)&call_rotate_f32, 1},
    {"sht_rotate_u_f32", (DL_FUNC)&call_rotate_u_f32, 1},
    {"sht_power_spectrum_f32", (DL_FUNC)&call_power_spectrum_f32, 1},
    {"sht_power_spectrum_u_f32", (DL_FUNC)&call_power_spectrum_u_f32, 1},
    {"sht_spin_column_f32", (DL_FUNC)&call_spin_column_f32, 1},
    {"sht_spin_value_f32", (DL_FUNC)&call_spin_value_f32, 1},
    {"sht_equal_area_rings_f32", (DL_FUNC)&call_equal_area_rings_f32, 1},
    {"sht_spin_scratch_len_f32", (DL_FUNC)&call_spin_scratch_len_f32, 1},
    {"sht_equal_area_pixels_f32", (DL_FUNC)&call_equal_area_pixels_f32, 1},
    {"sht_spin_coefficient_index_f32", (DL_FUNC)&call_spin_coefficient_index_f32, 1},
    {"sht_spin_synthesis_f32", (DL_FUNC)&call_spin_synthesis_f32, 1},
    {"sht_spin_analysis_f32", (DL_FUNC)&call_spin_analysis_f32, 1},
    {"sht_spin_analysis_refined_f32", (DL_FUNC)&call_spin_analysis_refined_f32, 1},
    {"sht_spin_synthesis_u_f32", (DL_FUNC)&call_spin_synthesis_u_f32, 1},
    {"sht_spin_analysis_u_f32", (DL_FUNC)&call_spin_analysis_u_f32, 1},
    {"sht_polar_f32", (DL_FUNC)&call_polar_f32, 1},
    {"sht_grid_scratch_len_f32", (DL_FUNC)&call_grid_scratch_len_f32, 1},
    {NULL, NULL, 0}
};
void R_init_ricemathsht(DllInfo *dll) {
    R_registerRoutines(dll, NULL, methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
    R_forceSymbols(dll, TRUE);
}
