/* The UDF list. One line for each UDF:
 * X(C function without rm_sht_, Excel id, shape, type text, argument names, help).
 * The Excel name is SHT.<id>. The type text starts with the result type and ends with $. */
#ifndef XLL_UDF_LIST_H
#define XLL_UDF_LIST_H

#define XLL_UDF_LIST_1(X) \
    X(legendre_column, "LEGENDRE_COLUMN", COLUMN, "QBBB$", "m,cosine,count", "Normalised associated Legendre functions of order m, degrees m to m+count-1, as a column; unitless") \
    X(legendre_value, "LEGENDRE_VALUE", SCALAR, "QBBB$", "m,degree,x", "One normalised associated Legendre function; x is the cosine of the colatitude; unitless") \
    X(gauss_legendre_rings, "GAUSS_LEGENDRE_RINGS", RINGS, "QB$", "count", "Ring cosines and weights of the Gauss-Legendre grid, two columns; unitless, weights sum to 2") \
    X(polar, "POLAR", POLAR, "QQQ$", "value,variance", "Amplitude, its std dev (value unit), phase, its std dev (radian); value is re,im; variance is var re,var im,covariance")

#define XLL_UDF_LIST_2(X) \
    X(wigner_d, "WIGNER_D", WIGNER, "QBBB$", "l,beta,out", "Wigner small d matrix of degree l, row by row, as a column of out cells; beta in radian; unitless") \
    X(rotate, "ROTATE", ROTATE, "QQBBBBB$", "coefficients,top,alpha,beta,gamma,scratch", "Rotates coefficients (re,im per row) by the Euler angles in radian; result has re,im columns; scratch is the work length") \
    X(rotate_u, "ROTATE_U", ROTATE_U, "QQQBBBBBB$", "coefficients,std_dev,top,alpha,beta,gamma,uncertainty,scratch", "Rotates coefficients and their std dev; angles in radian; result re,im,var re,var im,covariance; uncertainty must equal the coefficient count") \
    X(power_spectrum, "POWER_SPECTRUM", POWER, "QQBB$", "coefficients,top,out", "Power of each degree 0 to top, as a column of out cells; unit is coefficient unit squared") \
    X(power_spectrum_u, "POWER_SPECTRUM_U", POWER_U, "QQQBBBB$", "coefficients,std_dev,top,out,uncertainty,noise_bias", "Power, its uncertainty and its noise bias, three columns; the three lengths must be equal") \
    X(spin_column, "SPIN_COLUMN", SPIN_COLUMN, "QBBBB$", "spin,m,theta,out", "Spin-weighted functions of order m for a colatitude theta in radian, as a column of out cells; unitless") \
    X(spin_value, "SPIN_VALUE", SPIN_VALUE, "QBBBB$", "spin,m,degree,theta", "One spin-weighted function; theta in radian; unitless") \
    X(equal_area_rings, "EQUAL_AREA_RINGS", EQ_RINGS, "QBB$", "n_side,out", "Equal-area rings, rows of cosine, pixel count, first longitude in radian; out is 3 times (4 n_side - 1)") \
    X(spin_scratch_len, "SPIN_SCRATCH_LEN", SIZE1, "QB$", "top", "Work length of the spin transforms for top; count of numbers") \
    X(equal_area_pixels, "EQUAL_AREA_PIXELS", SIZE1, "QB$", "n_side", "Pixel count of the equal-area grid; count") \
    X(spin_coefficient_index, "SPIN_COEFFICIENT_INDEX", SIZE3S, "QBBB$", "top,l,m", "Position of the spin coefficient of degree l and order m; m may be negative; count") \
    X(spin_synthesis, "SPIN_SYNTHESIS", SPIN_SYNTH, "QBQBBBB$", "spin,coefficients,top,n_side,map,scratch", "Spin synthesis on the equal-area grid; map is the pixel count; result re,im per pixel") \
    X(spin_analysis, "SPIN_ANALYSIS", SPIN_ANALYSIS, "QBQBBBB$", "spin,map,n_side,top,coefficients,scratch", "Spin analysis of a map (re,im per row); coefficients is the output count; result re,im") \
    X(spin_analysis_refined, "SPIN_ANALYSIS_REFINED", SPIN_REFINED, "QBQBBBBB$", "spin,map,n_side,top,iterations,coefficients,buffers", "Refined spin analysis; buffers is the length of each of the three work slices") \
    X(spin_synthesis_u, "SPIN_SYNTHESIS_U", SPIN_SYNTH_U, "QBQQBBBBB$", "spin,coefficients,std_dev,top,n_side,map,variance,scratch", "Spin synthesis with variance; map and variance lengths must be equal; result re,im,var re,var im,covariance") \
    X(spin_analysis_u, "SPIN_ANALYSIS_U", SPIN_ANALYSIS_U, "QBQQBBBBB$", "spin,map,std_dev,n_side,top,coefficients,variance,scratch", "Spin analysis with variance; coefficients and variance lengths must be equal; result re,im,var re,var im,covariance") \
    X(ring_weights, "RING_WEIGHTS", RING_WEIGHTS, "QQBB$", "rings,cosines,weights", "Ring cosines and weights; rings is kind,count,longitudes; kind 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy; lengths must be equal") \
    X(grid_scratch_len, "GRID_SCRATCH_LEN", SIZE_GRID, "QQB$", "grid,top", "Work length of the transforms for a grid (kind,count,longitudes) and top; count of numbers") \
    X(coefficient_index, "COEFFICIENT_INDEX", SIZE3, "QBBB$", "top,l,m", "Position of the coefficient of degree l and order m; count") \
    X(synthesis_at, "SYNTHESIS_AT", SYNTH_AT, "QQBBB$", "coefficients,top,longitude,cosine", "Value at one point; longitude in radian; cosine of the colatitude; unit is coefficient unit") \
    X(synthesis, "SYNTHESIS", SYNTH, "QQBQBB$", "coefficients,top,grid,map,scratch", "Map on a grid (kind,count,longitudes), as a column of map cells; unit is coefficient unit") \
    X(analysis, "ANALYSIS", ANALYSIS, "QQQBBB$", "map,grid,top,coefficients,scratch", "Coefficients of a map on a grid; coefficients is the output count; result re,im") \
    X(synthesis_u, "SYNTHESIS_U", SYNTH_U, "QQQBQBBB$", "coefficients,std_dev,top,grid,map,uncertainty,scratch", "Map and its std dev on a grid; map and uncertainty lengths must be equal; two columns") \
    X(analysis_u, "ANALYSIS_U", ANALYSIS_U, "QQQQBBBB$", "map,std_dev,grid,top,coefficients,variance,scratch", "Coefficients and variance of a map; lengths must be equal; result re,im,var re,var im,covariance")

#define XLL_UDF_LIST(X) XLL_UDF_LIST_1(X) XLL_UDF_LIST_2(X)

#endif
