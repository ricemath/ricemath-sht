/* The UDF list. One line for each UDF:
 * X(C function without rm_sht_, Excel id, shape, type text, argument names, help).
 * The Excel name is SHT.<id>. The type text starts with the result type and ends with $. */
#ifndef XLL_UDF_LIST_H
#define XLL_UDF_LIST_H

#define XLL_UDF_LIST(X) \
    X(legendre_column, "LEGENDRE_COLUMN", COLUMN, "QBBB$", "m,cosine,count", "Normalised associated Legendre functions of order m, degrees m to m+count-1, as a column; unitless") \
    X(legendre_value, "LEGENDRE_VALUE", SCALAR, "QBBB$", "m,degree,x", "One normalised associated Legendre function; x is the cosine of the colatitude; unitless") \
    X(gauss_legendre_rings, "GAUSS_LEGENDRE_RINGS", RINGS, "QB$", "count", "Ring cosines and weights of the Gauss-Legendre grid, two columns; unitless, weights sum to 2") \
    X(polar, "POLAR", POLAR, "QQQ$", "value,variance", "Amplitude, its std dev (value unit), phase, its std dev (radian); value is re,im; variance is var re,var im,covariance")

#endif
