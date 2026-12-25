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

#define XLL_UDF_LIST_3(X) \
    X(wigner_3j, "WIGNER_3J", W3J, "QBBBBBB$", "j1,j2,j3,m1,m2,m3", "Wigner 3j symbol; j are whole numbers, m are whole numbers that may be negative; unitless") \
    X(wigner_3j_range, "WIGNER_3J_RANGE", W3J_RANGE, "QBBBB$", "j1,j2,m1,m2", "Smallest j3 and the count of j3 values, one row of two cells; count") \
    X(wigner_3j_all, "WIGNER_3J_ALL", W3J_ALL, "QBBBB$", "j1,j2,m1,m2", "Wigner 3j symbols for all j3, rows of j3 and value; unitless") \
    X(clebsch_gordan, "CLEBSCH_GORDAN", CG, "QBBBBBB$", "j1,m1,j2,m2,j,m", "Clebsch-Gordan coefficient; unitless") \
    X(gaunt, "GAUNT", W3J, "QBBBBBB$", "l1,l2,l3,m1,m2,m3", "Gaunt coefficient; unitless") \
    X(mask_coupling, "MASK_COUPLING", MASK_COUPLING, "QQB$", "w,top", "Coupling matrix of a mask power spectrum w (degrees 0 to top), (top+1) by (top+1) cells; unitless") \
    X(bin_matrix, "BIN_MATRIX", BIN_MATRIX, "QQBQ$", "m,top,edges", "Bins a (top+1) by (top+1) matrix by the degree edges (a range of whole numbers), as a bins by bins matrix; unitless") \
    X(bin_spectrum, "BIN_SPECTRUM", BIN_SPECTRUM, "QQQ$", "c,edges", "Mean of a spectrum in each bin of the degree edges, as a column; unit is spectrum unit") \
    X(decouple, "DECOUPLE", DECOUPLE, "QQBQ$", "k,n,c", "Solves k x = c for a binned spectrum; k has n by n cells, c has n cells; result is a column of n cells") \
    X(decouple_u, "DECOUPLE_U", DECOUPLE_U, "QQBQQ$", "k,n,c,std_dev", "Solves k x = c and gives the std dev of x from the std dev of c; two columns, value and std dev") \
    X(apodised_cap, "APODISED_CAP", CAP, "QBBB$", "theta,radius,width", "Value of an apodised cap mask at the colatitude theta; angles in radian; unitless") \
    X(apodised_cap_spectrum, "APODISED_CAP_SPECTRUM", CAP_SPECTRUM, "QBBB$", "radius,width,top", "Power spectrum of an apodised cap mask, degrees 0 to top, as a column; angles in radian; unitless") \
    X(gradient_field, "GRADIENT_FIELD", GRADIENT, "QQBBB$", "coefficients,top,radius,n_side", "Gradient of a scalar map on the equal-area grid; two columns, north and east, one row per pixel") \
    X(vector_synthesis, "VECTOR_SYNTHESIS", VECTOR_SYNTH, "QQQBBB$", "gradient,curl,top,radius,n_side", "Wind map from gradient and curl coefficients (re,im per row); two columns, north and east") \
    X(vector_analysis, "VECTOR_ANALYSIS", VECTOR_ANALYSIS, "QQQBBBB$", "north,east,n_side,top,radius,iterations", "Gradient and curl coefficients of a wind map; four columns, re,im of gradient then re,im of curl") \
    X(divergence, "DIVERGENCE", VECTOR_FIELD, "QQQBBBB$", "north,east,n_side,top,radius,iterations", "Coefficients of the divergence of a wind map; result re,im per row") \
    X(vertical_curl, "VERTICAL_CURL", VECTOR_FIELD, "QQQBBBB$", "north,east,n_side,top,radius,iterations", "Coefficients of the vertical curl of a wind map; result re,im per row") \
    X(laplacian, "LAPLACIAN", LAPLACE, "QQBB$", "coefficients,top,radius", "Laplacian of coefficients (re,im per row); result re,im") \
    X(inverse_laplacian, "INVERSE_LAPLACIAN", LAPLACE, "QQBB$", "coefficients,top,radius", "Inverse Laplacian of coefficients; the mean part is zero; result re,im") \
    X(gaussian_smooth, "GAUSSIAN_SMOOTH", SMOOTH, "QQBBB$", "coefficients,top,radius,sigma", "Gaussian smoothing of coefficients; sigma is an angle in radian; result re,im") \
    X(laplacian_u, "LAPLACIAN_U", LAPLACE_U, "QQQBBB$", "coefficients,std_dev,top,radius,uncertainty", "Laplacian and its std dev; uncertainty must equal the coefficient count; result re,im,var re,var im,covariance") \
    X(inverse_laplacian_u, "INVERSE_LAPLACIAN_U", LAPLACE_U, "QQQBBB$", "coefficients,std_dev,top,radius,uncertainty", "Inverse Laplacian and its std dev; uncertainty must equal the coefficient count; result re,im,var re,var im,covariance") \
    X(gaussian_smooth_u, "GAUSSIAN_SMOOTH_U", SMOOTH_U, "QQQBBBB$", "coefficients,std_dev,top,radius,sigma,uncertainty", "Gaussian smoothing and its std dev; uncertainty must equal the coefficient count; result re,im,var re,var im,covariance")

#define XLL_UDF_LIST(X) XLL_UDF_LIST_1(X) XLL_UDF_LIST_2(X) XLL_UDF_LIST_3(X)

#endif
