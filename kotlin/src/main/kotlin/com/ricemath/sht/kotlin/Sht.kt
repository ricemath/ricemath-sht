// DO NOT EDIT: written by tools/gen_kotlin.py from java/.../Sht.java.
// Run python3 tools/gen_kotlin.py to write it again.
// Each function calls the Java method of the same name. No calculation is done here.
package com.ricemath.sht.kotlin

import com.ricemath.sht.Grid
import com.ricemath.sht.ShtException
import com.ricemath.sht.Sht as JavaSht

/**
 * Return ring cosines and quadrature weights of Gauss-Legendre rings. The weights integrate over the cosine.
 * @param count the number of items or rings
 * @return the cosines and the weights
 * @throws ShtException when the library rejects an input
 */
fun gaussLegendreRings(count: Int): JavaSht.Rings = JavaSht.gaussLegendreRings(count)

/**
 * Return normalized associated Legendre values for the degrees m through m + count - 1.
 * @param m the order
 * @param cosine the cosine of the colatitude, dimensionless
 * @param count the number of items or rings
 * @return the dimensionless values
 * @throws ShtException when the library rejects an input
 */
fun legendreColumn(m: Int, cosine: Double, count: Int): DoubleArray = JavaSht.legendreColumn(m, cosine, count)

/**
 * Return the normalized associated Legendre value of one degree.
 * @param m the order
 * @param degree the degree
 * @param x the cosine argument, dimensionless
 * @return the dimensionless value
 * @throws ShtException when the library rejects an input
 */
fun legendreValue(m: Int, degree: Int, x: Double): Double = JavaSht.legendreValue(m, degree, x)

/**
 * Return ring cosines and quadrature weights of the selected ring family.
 * @param rings the grid; its longitudes field is ignored
 * @return the cosines and the weights
 * @throws ShtException when the library rejects an input
 */
fun ringWeights(rings: Grid): JavaSht.Rings = JavaSht.ringWeights(rings)

/**
 * Return the index of a coefficient in order-first triangular storage.
 * @param top the top degree
 * @param l the degree
 * @param m the order
 * @return the index
 * @throws ShtException when the library rejects an input
 */
fun coefficientIndex(top: Int, l: Int, m: Int): Long = JavaSht.coefficientIndex(top, l, m)

/**
 * Return the work size that a real transform needs, in real elements.
 * @param grid the ring grid
 * @param top the top degree
 * @return the number of real elements
 * @throws ShtException when the library rejects an input
 */
fun gridScratchLen(grid: Grid, top: Int): Long = JavaSht.gridScratchLen(grid, top)

/**
 * Return one real map sample, in coefficient units.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param longitude the longitude in radians
 * @param cosine the cosine of the colatitude, dimensionless
 * @return the sample
 * @throws ShtException when the library rejects an input
 */
fun synthesisAt(coefficients: DoubleArray, top: Int, longitude: Double, cosine: Double): Double = JavaSht.synthesisAt(coefficients, top, longitude, cosine)

/**
 * Build a real map from coefficients, ring first and then longitude.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param grid the ring grid
 * @return the map, in coefficient units
 * @throws ShtException when the library rejects an input
 */
fun synthesis(coefficients: DoubleArray, top: Int, grid: Grid): DoubleArray = JavaSht.synthesis(coefficients, top, grid)

/**
 * Compute the coefficients of a real map for the orders from 0 up.
 * @param map the map values
 * @param grid the ring grid
 * @param top the top degree
 * @return the interleaved complex coefficients, in map units
 * @throws ShtException when the library rejects an input
 */
fun analysis(map: DoubleArray, grid: Grid, top: Int): DoubleArray = JavaSht.analysis(map, grid, top)

/**
 * Build a real map with the standard uncertainty of each sample.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @param grid the ring grid
 * @return the map and its standard uncertainties
 * @throws ShtException when the library rejects an input
 */
fun synthesisU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, grid: Grid): JavaSht.Uncertain = JavaSht.synthesisU(coefficients, stdDev, top, grid)

/**
 * Compute the coefficients of a real map with exact variances and covariances.
 * @param map the map values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param grid the ring grid
 * @param top the top degree
 * @return the interleaved coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun analysisU(map: DoubleArray, stdDev: DoubleArray, grid: Grid, top: Int): JavaSht.Uncertain = JavaSht.analysisU(map, stdDev, grid, top)

/**
 * Return the squared Wigner d matrix of degree l, row first.
 * @param l the degree
 * @param beta the angle in radians
 * @return the (2l+1) by (2l+1) dimensionless matrix
 * @throws ShtException when the library rejects an input
 */
fun wignerD(l: Int, beta: Double): DoubleArray = JavaSht.wignerD(l, beta)

/**
 * Rotate coefficients by the Euler angles alpha, beta and gamma. The input array stays unchanged.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param alpha the first Euler angle in radians
 * @param beta the angle in radians
 * @param gamma the third Euler angle in radians
 * @return the rotated interleaved coefficients
 * @throws ShtException when the library rejects an input
 */
fun rotate(coefficients: DoubleArray, top: Int, alpha: Double, beta: Double, gamma: Double): DoubleArray = JavaSht.rotate(coefficients, top, alpha, beta, gamma)

/**
 * Rotate coefficients and propagate sample uncertainties exactly.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @param alpha the first Euler angle in radians
 * @param beta the angle in radians
 * @param gamma the third Euler angle in radians
 * @return the rotated coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun rotateU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, alpha: Double, beta: Double, gamma: Double): JavaSht.Uncertain = JavaSht.rotateU(coefficients, stdDev, top, alpha, beta, gamma)

/**
 * Return the power at each degree, in squared coefficient units.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @return top + 1 power values
 * @throws ShtException when the library rejects an input
 */
fun powerSpectrum(coefficients: DoubleArray, top: Int): DoubleArray = JavaSht.powerSpectrum(coefficients, top)

/**
 * Return the power with its standard uncertainty and its additive noise bias.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @return the power, its uncertainty and its noise bias
 * @throws ShtException when the library rejects an input
 */
fun powerSpectrumU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int): JavaSht.PowerSpectrum = JavaSht.powerSpectrumU(coefficients, stdDev, top)

/**
 * Return a spin-weighted column without the longitude factor.
 * @param spin the spin weight, from -2 through 2
 * @param m the order
 * @param theta the colatitude in radians
 * @param count the number of items or rings
 * @return the interleaved column values
 * @throws ShtException when the library rejects an input
 */
fun spinColumn(spin: Int, m: Int, theta: Double, count: Int): DoubleArray = JavaSht.spinColumn(spin, m, theta, count)

/**
 * Return one spin-weighted value without the longitude factor.
 * @param spin the spin weight, from -2 through 2
 * @param m the order
 * @param degree the degree
 * @param theta the colatitude in radians
 * @return the value
 * @throws ShtException when the library rejects an input
 */
fun spinValue(spin: Int, m: Int, degree: Int, theta: Double): Double = JavaSht.spinValue(spin, m, degree, theta)

/**
 * Return triples of cosine, pixel count and first longitude of the equal-area rings.
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return 3 * (4 * nSide - 1) values
 * @throws ShtException when the library rejects an input
 */
fun equalAreaRings(nSide: Int): DoubleArray = JavaSht.equalAreaRings(nSide)

/**
 * Return the work size of a spin transform.
 * @param top the top degree
 * @return 5 * top + 3 elements
 * @throws ShtException when the library rejects an input
 */
fun spinScratchLen(top: Int): Long = JavaSht.spinScratchLen(top)

/**
 * Return the number of pixels of the equal-area grid.
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return 12 * nSide squared
 * @throws ShtException when the library rejects an input
 */
fun equalAreaPixels(nSide: Int): Long = JavaSht.equalAreaPixels(nSide)

/**
 * Return the signed-order index of degree l and order m.
 * @param top the top degree
 * @param l the degree
 * @param m the order
 * @return the index
 * @throws ShtException when the library rejects an input
 */
fun spinCoefficientIndex(top: Int, l: Int, m: Int): Long = JavaSht.spinCoefficientIndex(top, l, m)

/**
 * Build a complex spin map on equal-area rings.
 * @param spin the spin weight, from -2 through 2
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return the interleaved complex map
 * @throws ShtException when the library rejects an input
 */
fun spinSynthesis(spin: Int, coefficients: DoubleArray, top: Int, nSide: Int): DoubleArray = JavaSht.spinSynthesis(spin, coefficients, top, nSide)

/**
 * Compute signed-order coefficients from an equal-area complex map.
 * @param spin the spin weight, from -2 through 2
 * @param map the map values
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @param top the top degree
 * @return the interleaved complex coefficients
 * @throws ShtException when the library rejects an input
 */
fun spinAnalysis(spin: Int, map: DoubleArray, nSide: Int, top: Int): DoubleArray = JavaSht.spinAnalysis(spin, map, nSide, top)

/**
 * Compute signed-order coefficients with residual corrections.
 * @param spin the spin weight, from -2 through 2
 * @param map the map values
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @param top the top degree
 * @param iterations the number of residual corrections
 * @return the interleaved complex coefficients
 * @throws ShtException when the library rejects an input
 */
fun spinAnalysisRefined(spin: Int, map: DoubleArray, nSide: Int, top: Int, iterations: Int): DoubleArray = JavaSht.spinAnalysisRefined(spin, map, nSide, top, iterations)

/**
 * Build a complex spin map with exact variances and covariances.
 * @param spin the spin weight, from -2 through 2
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return the interleaved map and its variance triples
 * @throws ShtException when the library rejects an input
 */
fun spinSynthesisU(spin: Int, coefficients: DoubleArray, stdDev: DoubleArray, top: Int, nSide: Int): JavaSht.Uncertain = JavaSht.spinSynthesisU(spin, coefficients, stdDev, top, nSide)

/**
 * Compute signed-order coefficients with exact variances and covariances.
 * @param spin the spin weight, from -2 through 2
 * @param map the map values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @param top the top degree
 * @return the interleaved coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun spinAnalysisU(spin: Int, map: DoubleArray, stdDev: DoubleArray, nSide: Int, top: Int): JavaSht.Uncertain = JavaSht.spinAnalysisU(spin, map, stdDev, nSide, top)

/**
 * Turn a complex value and its variance into amplitude and phase with uncertainties.
 * @param re the real part
 * @param im the imaginary part
 * @param variance the variance of the real part, of the imaginary part and their covariance
 * @return the amplitude, the phase and their standard uncertainties
 * @throws ShtException when the library rejects an input
 */
fun polar(re: Double, im: Double, variance: DoubleArray): JavaSht.PolarResult = JavaSht.polar(re, im, variance)

/**
 * Return ring cosines and quadrature weights of Gauss-Legendre rings. The weights integrate over the cosine. This form uses float.
 * @param count the number of items or rings
 * @return the cosines and the weights
 * @throws ShtException when the library rejects an input
 */
fun gaussLegendreRingsF32(count: Int): JavaSht.Rings32 = JavaSht.gaussLegendreRingsF32(count)

/**
 * Return normalized associated Legendre values for the degrees m through m + count - 1. This form uses float.
 * @param m the order
 * @param cosine the cosine of the colatitude, dimensionless
 * @param count the number of items or rings
 * @return the dimensionless values
 * @throws ShtException when the library rejects an input
 */
fun legendreColumn(m: Int, cosine: Float, count: Int): FloatArray = JavaSht.legendreColumn(m, cosine, count)

/**
 * Return the normalized associated Legendre value of one degree. This form uses float.
 * @param m the order
 * @param degree the degree
 * @param x the cosine argument, dimensionless
 * @return the dimensionless value
 * @throws ShtException when the library rejects an input
 */
fun legendreValue(m: Int, degree: Int, x: Float): Float = JavaSht.legendreValue(m, degree, x)

/**
 * Return ring cosines and quadrature weights of the selected ring family. This form uses float.
 * @param rings the grid; its longitudes field is ignored
 * @return the cosines and the weights
 * @throws ShtException when the library rejects an input
 */
fun ringWeightsF32(rings: Grid): JavaSht.Rings32 = JavaSht.ringWeightsF32(rings)

/**
 * Return the index of a coefficient in order-first triangular storage. This form uses float.
 * @param top the top degree
 * @param l the degree
 * @param m the order
 * @return the index
 * @throws ShtException when the library rejects an input
 */
fun coefficientIndexF32(top: Int, l: Int, m: Int): Long = JavaSht.coefficientIndexF32(top, l, m)

/**
 * Return the work size that a real transform needs, in real elements. This form uses float.
 * @param grid the ring grid
 * @param top the top degree
 * @return the number of real elements
 * @throws ShtException when the library rejects an input
 */
fun gridScratchLenF32(grid: Grid, top: Int): Long = JavaSht.gridScratchLenF32(grid, top)

/**
 * Return one real map sample, in coefficient units. This form uses float.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param longitude the longitude in radians
 * @param cosine the cosine of the colatitude, dimensionless
 * @return the sample
 * @throws ShtException when the library rejects an input
 */
fun synthesisAt(coefficients: FloatArray, top: Int, longitude: Float, cosine: Float): Float = JavaSht.synthesisAt(coefficients, top, longitude, cosine)

/**
 * Build a real map from coefficients, ring first and then longitude. This form uses float.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param grid the ring grid
 * @return the map, in coefficient units
 * @throws ShtException when the library rejects an input
 */
fun synthesis(coefficients: FloatArray, top: Int, grid: Grid): FloatArray = JavaSht.synthesis(coefficients, top, grid)

/**
 * Compute the coefficients of a real map for the orders from 0 up. This form uses float.
 * @param map the map values
 * @param grid the ring grid
 * @param top the top degree
 * @return the interleaved complex coefficients, in map units
 * @throws ShtException when the library rejects an input
 */
fun analysis(map: FloatArray, grid: Grid, top: Int): FloatArray = JavaSht.analysis(map, grid, top)

/**
 * Build a real map with the standard uncertainty of each sample. This form uses float.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @param grid the ring grid
 * @return the map and its standard uncertainties
 * @throws ShtException when the library rejects an input
 */
fun synthesisU(coefficients: FloatArray, stdDev: FloatArray, top: Int, grid: Grid): JavaSht.Uncertain32 = JavaSht.synthesisU(coefficients, stdDev, top, grid)

/**
 * Compute the coefficients of a real map with exact variances and covariances. This form uses float.
 * @param map the map values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param grid the ring grid
 * @param top the top degree
 * @return the interleaved coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun analysisU(map: FloatArray, stdDev: FloatArray, grid: Grid, top: Int): JavaSht.Uncertain32 = JavaSht.analysisU(map, stdDev, grid, top)

/**
 * Return the squared Wigner d matrix of degree l, row first. This form uses float.
 * @param l the degree
 * @param beta the angle in radians
 * @return the (2l+1) by (2l+1) dimensionless matrix
 * @throws ShtException when the library rejects an input
 */
fun wignerD(l: Int, beta: Float): FloatArray = JavaSht.wignerD(l, beta)

/**
 * Rotate coefficients by the Euler angles alpha, beta and gamma. The input array stays unchanged. This form uses float.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param alpha the first Euler angle in radians
 * @param beta the angle in radians
 * @param gamma the third Euler angle in radians
 * @return the rotated interleaved coefficients
 * @throws ShtException when the library rejects an input
 */
fun rotate(coefficients: FloatArray, top: Int, alpha: Float, beta: Float, gamma: Float): FloatArray = JavaSht.rotate(coefficients, top, alpha, beta, gamma)

/**
 * Rotate coefficients and propagate sample uncertainties exactly. This form uses float.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @param alpha the first Euler angle in radians
 * @param beta the angle in radians
 * @param gamma the third Euler angle in radians
 * @return the rotated coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun rotateU(coefficients: FloatArray, stdDev: FloatArray, top: Int, alpha: Float, beta: Float, gamma: Float): JavaSht.Uncertain32 = JavaSht.rotateU(coefficients, stdDev, top, alpha, beta, gamma)

/**
 * Return the power at each degree, in squared coefficient units. This form uses float.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @return top + 1 power values
 * @throws ShtException when the library rejects an input
 */
fun powerSpectrum(coefficients: FloatArray, top: Int): FloatArray = JavaSht.powerSpectrum(coefficients, top)

/**
 * Return the power with its standard uncertainty and its additive noise bias. This form uses float.
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @return the power, its uncertainty and its noise bias
 * @throws ShtException when the library rejects an input
 */
fun powerSpectrumU(coefficients: FloatArray, stdDev: FloatArray, top: Int): JavaSht.PowerSpectrum32 = JavaSht.powerSpectrumU(coefficients, stdDev, top)

/**
 * Return a spin-weighted column without the longitude factor. This form uses float.
 * @param spin the spin weight, from -2 through 2
 * @param m the order
 * @param theta the colatitude in radians
 * @param count the number of items or rings
 * @return the interleaved column values
 * @throws ShtException when the library rejects an input
 */
fun spinColumn(spin: Int, m: Int, theta: Float, count: Int): FloatArray = JavaSht.spinColumn(spin, m, theta, count)

/**
 * Return one spin-weighted value without the longitude factor. This form uses float.
 * @param spin the spin weight, from -2 through 2
 * @param m the order
 * @param degree the degree
 * @param theta the colatitude in radians
 * @return the value
 * @throws ShtException when the library rejects an input
 */
fun spinValue(spin: Int, m: Int, degree: Int, theta: Float): Float = JavaSht.spinValue(spin, m, degree, theta)

/**
 * Return triples of cosine, pixel count and first longitude of the equal-area rings. This form uses float.
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return 3 * (4 * nSide - 1) values
 * @throws ShtException when the library rejects an input
 */
fun equalAreaRingsF32(nSide: Int): FloatArray = JavaSht.equalAreaRingsF32(nSide)

/**
 * Return the work size of a spin transform. This form uses float.
 * @param top the top degree
 * @return 5 * top + 3 elements
 * @throws ShtException when the library rejects an input
 */
fun spinScratchLenF32(top: Int): Long = JavaSht.spinScratchLenF32(top)

/**
 * Return the number of pixels of the equal-area grid. This form uses float.
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return 12 * nSide squared
 * @throws ShtException when the library rejects an input
 */
fun equalAreaPixelsF32(nSide: Int): Long = JavaSht.equalAreaPixelsF32(nSide)

/**
 * Return the signed-order index of degree l and order m. This form uses float.
 * @param top the top degree
 * @param l the degree
 * @param m the order
 * @return the index
 * @throws ShtException when the library rejects an input
 */
fun spinCoefficientIndexF32(top: Int, l: Int, m: Int): Long = JavaSht.spinCoefficientIndexF32(top, l, m)

/**
 * Build a complex spin map on equal-area rings. This form uses float.
 * @param spin the spin weight, from -2 through 2
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param top the top degree
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return the interleaved complex map
 * @throws ShtException when the library rejects an input
 */
fun spinSynthesis(spin: Int, coefficients: FloatArray, top: Int, nSide: Int): FloatArray = JavaSht.spinSynthesis(spin, coefficients, top, nSide)

/**
 * Compute signed-order coefficients from an equal-area complex map. This form uses float.
 * @param spin the spin weight, from -2 through 2
 * @param map the map values
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @param top the top degree
 * @return the interleaved complex coefficients
 * @throws ShtException when the library rejects an input
 */
fun spinAnalysis(spin: Int, map: FloatArray, nSide: Int, top: Int): FloatArray = JavaSht.spinAnalysis(spin, map, nSide, top)

/**
 * Compute signed-order coefficients with residual corrections. This form uses float.
 * @param spin the spin weight, from -2 through 2
 * @param map the map values
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @param top the top degree
 * @param iterations the number of residual corrections
 * @return the interleaved complex coefficients
 * @throws ShtException when the library rejects an input
 */
fun spinAnalysisRefined(spin: Int, map: FloatArray, nSide: Int, top: Int, iterations: Int): FloatArray = JavaSht.spinAnalysisRefined(spin, map, nSide, top, iterations)

/**
 * Build a complex spin map with exact variances and covariances. This form uses float.
 * @param spin the spin weight, from -2 through 2
 * @param coefficients the complex coefficients as interleaved real and imaginary values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param top the top degree
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @return the interleaved map and its variance triples
 * @throws ShtException when the library rejects an input
 */
fun spinSynthesisU(spin: Int, coefficients: FloatArray, stdDev: FloatArray, top: Int, nSide: Int): JavaSht.Uncertain32 = JavaSht.spinSynthesisU(spin, coefficients, stdDev, top, nSide)

/**
 * Compute signed-order coefficients with exact variances and covariances. This form uses float.
 * @param spin the spin weight, from -2 through 2
 * @param map the map values
 * @param stdDev one standard uncertainty for all values, or one for each value
 * @param nSide the n_side of the equal-area grid, from 1 through 4096
 * @param top the top degree
 * @return the interleaved coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun spinAnalysisU(spin: Int, map: FloatArray, stdDev: FloatArray, nSide: Int, top: Int): JavaSht.Uncertain32 = JavaSht.spinAnalysisU(spin, map, stdDev, nSide, top)

/**
 * Turn a complex value and its variance into amplitude and phase with uncertainties. This form uses float.
 * @param re the real part
 * @param im the imaginary part
 * @param variance the variance of the real part, of the imaginary part and their covariance
 * @return the amplitude, the phase and their standard uncertainties
 * @throws ShtException when the library rejects an input
 */
fun polar(re: Float, im: Float, variance: FloatArray): JavaSht.PolarResult32 = JavaSht.polar(re, im, variance)

/**
 * Return the number of complex work items of the vector functions.
 * @param top the top degree
 * @param nSide the pixel side count
 * @return the number of complex work items
 * @throws ShtException when the library rejects an input
 */
fun vectorWorkLen(top: Int, nSide: Int): Long = JavaSht.vectorWorkLen(top, nSide)

/**
 * Return the north and east parts of a wind map from gradient and curl coefficients.
 * @param gradient the gradient coefficients, interleaved real and imaginary
 * @param curl the curl coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param nSide the pixel side count
 * @return the north and east parts
 * @throws ShtException when the library rejects an input
 */
fun vectorSynthesis(gradient: DoubleArray, curl: DoubleArray, top: Int, radius: Double = 1.0, nSide: Int): JavaSht.Wind = JavaSht.vectorSynthesis(gradient, curl, top, radius, nSide)

/**
 * Return the north and east parts of the gradient of a scalar field.
 * @param coefficients the scalar coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param nSide the pixel side count
 * @return the north and east parts
 * @throws ShtException when the library rejects an input
 */
fun gradientField(coefficients: DoubleArray, top: Int, radius: Double = 1.0, nSide: Int): JavaSht.Wind = JavaSht.gradientField(coefficients, top, radius, nSide)

/**
 * Return the gradient and curl coefficients of a wind map.
 * @param north the north part of the wind map
 * @param east the east part of the wind map
 * @param nSide the pixel side count
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param iterations the refinement count; 0 is the plain call
 * @return the gradient and curl coefficients
 * @throws ShtException when the library rejects an input
 */
fun vectorAnalysis(north: DoubleArray, east: DoubleArray, nSide: Int, top: Int, radius: Double = 1.0, iterations: Int): JavaSht.VectorCoefficients = JavaSht.vectorAnalysis(north, east, nSide, top, radius, iterations)

/**
 * Return the coefficients of the divergence of a wind map.
 * @param north the north part of the wind map
 * @param east the east part of the wind map
 * @param nSide the pixel side count
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param iterations the refinement count; 0 is the plain call
 * @return the coefficients of the divergence
 * @throws ShtException when the library rejects an input
 */
fun divergence(north: DoubleArray, east: DoubleArray, nSide: Int, top: Int, radius: Double = 1.0, iterations: Int): DoubleArray = JavaSht.divergence(north, east, nSide, top, radius, iterations)

/**
 * Return the coefficients of the vertical curl of a wind map.
 * @param north the north part of the wind map
 * @param east the east part of the wind map
 * @param nSide the pixel side count
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param iterations the refinement count; 0 is the plain call
 * @return the coefficients of the vertical curl
 * @throws ShtException when the library rejects an input
 */
fun verticalCurl(north: DoubleArray, east: DoubleArray, nSide: Int, top: Int, radius: Double = 1.0, iterations: Int): DoubleArray = JavaSht.verticalCurl(north, east, nSide, top, radius, iterations)

/**
 * Return the Laplacian.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the new coefficients
 * @throws ShtException when the library rejects an input
 */
fun laplacian(coefficients: DoubleArray, top: Int, radius: Double = 1.0): DoubleArray = JavaSht.laplacian(coefficients, top, radius)

/**
 * Return the Laplacian and its exact variances.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param stdDev one standard deviation for all values, or one for each value
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun laplacianU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, radius: Double = 1.0): JavaSht.Uncertain = JavaSht.laplacianU(coefficients, stdDev, top, radius)

/**
 * Return the inverse Laplacian, with degree 0 set to zero.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the new coefficients
 * @throws ShtException when the library rejects an input
 */
fun inverseLaplacian(coefficients: DoubleArray, top: Int, radius: Double = 1.0): DoubleArray = JavaSht.inverseLaplacian(coefficients, top, radius)

/**
 * Return the inverse Laplacian, with degree 0 set to zero and its exact variances.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param stdDev one standard deviation for all values, or one for each value
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun inverseLaplacianU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, radius: Double = 1.0): JavaSht.Uncertain = JavaSht.inverseLaplacianU(coefficients, stdDev, top, radius)

/**
 * Return the field smoothed by a Gaussian.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param sigma the Gaussian width in radians
 * @return the new coefficients
 * @throws ShtException when the library rejects an input
 */
fun gaussianSmooth(coefficients: DoubleArray, top: Int, radius: Double = 1.0, sigma: Double): DoubleArray = JavaSht.gaussianSmooth(coefficients, top, radius, sigma)

/**
 * Return the field smoothed by a Gaussian and its exact variances.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param stdDev one standard deviation for all values, or one for each value
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param sigma the Gaussian width in radians
 * @return the coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun gaussianSmoothU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, radius: Double = 1.0, sigma: Double): JavaSht.Uncertain = JavaSht.gaussianSmoothU(coefficients, stdDev, top, radius, sigma)

/**
 * Return one Wigner 3j symbol. A forbidden combination gives 0.
 * @param j1 a degree
 * @param j2 a degree
 * @param j3 a degree
 * @param m1 an order
 * @param m2 an order
 * @param m3 an order
 * @return the symbol
 * @throws ShtException when the library rejects an input
 */
fun wigner3j(j1: Int, j2: Int, j3: Int, m1: Int, m2: Int, m3: Int): Double = JavaSht.wigner3j(j1, j2, j3, m1, m2, m3)

/**
 * Return the smallest third degree and the number of third degrees of a family.
 * @param j1 a degree
 * @param j2 a degree
 * @param m1 an order
 * @param m2 an order
 * @return the smallest j3 and the count
 * @throws ShtException when the library rejects an input
 */
fun wigner3jRange(j1: Int, j2: Int, m1: Int, m2: Int): IntArray = JavaSht.wigner3jRange(j1, j2, m1, m2)

/**
 * Return the symbols of every third degree, with the smallest one.
 * @param j1 a degree
 * @param j2 a degree
 * @param m1 an order
 * @param m2 an order
 * @return the smallest j3 and the symbols
 * @throws ShtException when the library rejects an input
 */
fun wigner3jAll(j1: Int, j2: Int, m1: Int, m2: Int): JavaSht.Wigner3jFamily = JavaSht.wigner3jAll(j1, j2, m1, m2)

/**
 * Return one Clebsch-Gordan coefficient.
 * @param j1 a degree
 * @param m1 an order
 * @param j2 a degree
 * @param m2 an order
 * @param j a degree
 * @param m an order
 * @return the coefficient
 * @throws ShtException when the library rejects an input
 */
fun clebschGordan(j1: Int, m1: Int, j2: Int, m2: Int, j: Int, m: Int): Double = JavaSht.clebschGordan(j1, m1, j2, m2, j, m)

/**
 * Return the integral of three spherical harmonics.
 * @param l1 a degree
 * @param l2 a degree
 * @param l3 a degree
 * @param m1 an order
 * @param m2 an order
 * @param m3 an order
 * @return the coefficient
 * @throws ShtException when the library rejects an input
 */
fun gaunt(l1: Int, l2: Int, l3: Int, m1: Int, m2: Int, m3: Int): Double = JavaSht.gaunt(l1, l2, l3, m1, m2, m3)

/**
 * Return the coupling matrix of a mask spectrum, row by row.
 * @param w the mask power spectrum
 * @param top the top degree, at most 1023
 * @return the (top + 1) squared matrix values
 * @throws ShtException when the library rejects an input
 */
fun maskCoupling(w: DoubleArray, top: Int): DoubleArray = JavaSht.maskCoupling(w, top)

/**
 * Return the coupling matrix averaged over the degree bins.
 * @param m the coupling matrix
 * @param top the top degree
 * @param edges the ascending bin edges
 * @return one row and column for each bin
 * @throws ShtException when the library rejects an input
 */
fun binMatrix(m: DoubleArray, top: Int, edges: IntArray): DoubleArray = JavaSht.binMatrix(m, top, edges)

/**
 * Return the mean of a spectrum in each degree bin.
 * @param c the spectrum
 * @param edges the ascending bin edges
 * @return one value for each bin
 * @throws ShtException when the library rejects an input
 */
fun binSpectrum(c: DoubleArray, edges: IntArray): DoubleArray = JavaSht.binSpectrum(c, edges)

/**
 * Return the number of double work items of decouple.
 * @param n the number of bins
 * @return the number of work items
 * @throws ShtException when the library rejects an input
 */
fun decoupleWorkLen(n: Int): Long = JavaSht.decoupleWorkLen(n)

/**
 * Return the sky spectrum from a binned coupling matrix and a measured spectrum.
 * @param k the binned coupling matrix, n by n
 * @param n the number of bins
 * @param c the measured binned spectrum
 * @return the sky spectrum
 * @throws ShtException when the library rejects an input
 */
fun decouple(k: DoubleArray, n: Int, c: DoubleArray): DoubleArray = JavaSht.decouple(k, n, c)

/**
 * Return the sky spectrum and its exact standard deviation.
 * @param k the binned coupling matrix, n by n
 * @param n the number of bins
 * @param c the measured binned spectrum
 * @param stdDev the standard deviation of the measured spectrum
 * @return the spectrum and its standard deviation
 * @throws ShtException when the library rejects an input
 */
fun decoupleU(k: DoubleArray, n: Int, c: DoubleArray, stdDev: DoubleArray): JavaSht.Uncertain = JavaSht.decoupleU(k, n, c, stdDev)

/**
 * Return the apodised cap mask at one colatitude.
 * @param theta the colatitude in radians
 * @param radius the cap radius in radians The default is 1.0, the unit sphere.
 * @param width the edge width in radians
 * @return the mask value
 * @throws ShtException when the library rejects an input
 */
fun apodisedCap(theta: Double, radius: Double = 1.0, width: Double): Double = JavaSht.apodisedCap(theta, radius, width)

/**
 * Return the number of double work items of apodisedCapSpectrum.
 * @param top the top degree
 * @return the number of work items
 * @throws ShtException when the library rejects an input
 */
fun apodisedCapWorkLen(top: Int): Long = JavaSht.apodisedCapWorkLen(top)

/**
 * Return the power spectrum of an apodised cap mask for degrees 0 through top.
 * @param radius the cap radius in radians The default is 1.0, the unit sphere.
 * @param width the edge width in radians
 * @param top the top degree, at most 2046
 * @return top + 1 values
 * @throws ShtException when the library rejects an input
 */
fun apodisedCapSpectrum(radius: Double = 1.0, width: Double, top: Int): DoubleArray = JavaSht.apodisedCapSpectrum(radius, width, top)

/**
 * Return the number of complex work items of the vector functions. This form uses float.
 * @param top the top degree
 * @param nSide the pixel side count
 * @return the number of complex work items
 * @throws ShtException when the library rejects an input
 */
fun vectorWorkLenF32(top: Int, nSide: Int): Long = JavaSht.vectorWorkLenF32(top, nSide)

/**
 * Return the north and east parts of a wind map from gradient and curl coefficients. This form uses float.
 * @param gradient the gradient coefficients, interleaved real and imaginary
 * @param curl the curl coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param nSide the pixel side count
 * @return the north and east parts
 * @throws ShtException when the library rejects an input
 */
fun vectorSynthesis(gradient: FloatArray, curl: FloatArray, top: Int, radius: Float = 1.0f, nSide: Int): JavaSht.Wind32 = JavaSht.vectorSynthesis(gradient, curl, top, radius, nSide)

/**
 * Return the north and east parts of the gradient of a scalar field. This form uses float.
 * @param coefficients the scalar coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param nSide the pixel side count
 * @return the north and east parts
 * @throws ShtException when the library rejects an input
 */
fun gradientField(coefficients: FloatArray, top: Int, radius: Float = 1.0f, nSide: Int): JavaSht.Wind32 = JavaSht.gradientField(coefficients, top, radius, nSide)

/**
 * Return the gradient and curl coefficients of a wind map. This form uses float.
 * @param north the north part of the wind map
 * @param east the east part of the wind map
 * @param nSide the pixel side count
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param iterations the refinement count; 0 is the plain call
 * @return the gradient and curl coefficients
 * @throws ShtException when the library rejects an input
 */
fun vectorAnalysis(north: FloatArray, east: FloatArray, nSide: Int, top: Int, radius: Float = 1.0f, iterations: Int): JavaSht.VectorCoefficients32 = JavaSht.vectorAnalysis(north, east, nSide, top, radius, iterations)

/**
 * Return the coefficients of the divergence of a wind map. This form uses float.
 * @param north the north part of the wind map
 * @param east the east part of the wind map
 * @param nSide the pixel side count
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param iterations the refinement count; 0 is the plain call
 * @return the coefficients of the divergence
 * @throws ShtException when the library rejects an input
 */
fun divergence(north: FloatArray, east: FloatArray, nSide: Int, top: Int, radius: Float = 1.0f, iterations: Int): FloatArray = JavaSht.divergence(north, east, nSide, top, radius, iterations)

/**
 * Return the coefficients of the vertical curl of a wind map. This form uses float.
 * @param north the north part of the wind map
 * @param east the east part of the wind map
 * @param nSide the pixel side count
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param iterations the refinement count; 0 is the plain call
 * @return the coefficients of the vertical curl
 * @throws ShtException when the library rejects an input
 */
fun verticalCurl(north: FloatArray, east: FloatArray, nSide: Int, top: Int, radius: Float = 1.0f, iterations: Int): FloatArray = JavaSht.verticalCurl(north, east, nSide, top, radius, iterations)

/**
 * Return the Laplacian. This form uses float.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the new coefficients
 * @throws ShtException when the library rejects an input
 */
fun laplacian(coefficients: FloatArray, top: Int, radius: Float = 1.0f): FloatArray = JavaSht.laplacian(coefficients, top, radius)

/**
 * Return the Laplacian and its exact variances. This form uses float.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param stdDev one standard deviation for all values, or one for each value
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun laplacianU(coefficients: FloatArray, stdDev: FloatArray, top: Int, radius: Float = 1.0f): JavaSht.Uncertain32 = JavaSht.laplacianU(coefficients, stdDev, top, radius)

/**
 * Return the inverse Laplacian, with degree 0 set to zero. This form uses float.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the new coefficients
 * @throws ShtException when the library rejects an input
 */
fun inverseLaplacian(coefficients: FloatArray, top: Int, radius: Float = 1.0f): FloatArray = JavaSht.inverseLaplacian(coefficients, top, radius)

/**
 * Return the inverse Laplacian, with degree 0 set to zero and its exact variances. This form uses float.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param stdDev one standard deviation for all values, or one for each value
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @return the coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun inverseLaplacianU(coefficients: FloatArray, stdDev: FloatArray, top: Int, radius: Float = 1.0f): JavaSht.Uncertain32 = JavaSht.inverseLaplacianU(coefficients, stdDev, top, radius)

/**
 * Return the field smoothed by a Gaussian. This form uses float.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param sigma the Gaussian width in radians
 * @return the new coefficients
 * @throws ShtException when the library rejects an input
 */
fun gaussianSmooth(coefficients: FloatArray, top: Int, radius: Float = 1.0f, sigma: Float): FloatArray = JavaSht.gaussianSmooth(coefficients, top, radius, sigma)

/**
 * Return the field smoothed by a Gaussian and its exact variances. This form uses float.
 * @param coefficients the coefficients, interleaved real and imaginary
 * @param stdDev one standard deviation for all values, or one for each value
 * @param top the top degree
 * @param radius the sphere radius The default is 1.0, the unit sphere.
 * @param sigma the Gaussian width in radians
 * @return the coefficients and their variance triples
 * @throws ShtException when the library rejects an input
 */
fun gaussianSmoothU(coefficients: FloatArray, stdDev: FloatArray, top: Int, radius: Float = 1.0f, sigma: Float): JavaSht.Uncertain32 = JavaSht.gaussianSmoothU(coefficients, stdDev, top, radius, sigma)

/**
 * Return one Wigner 3j symbol. A forbidden combination gives 0. This form uses float.
 * @param j1 a degree
 * @param j2 a degree
 * @param j3 a degree
 * @param m1 an order
 * @param m2 an order
 * @param m3 an order
 * @return the symbol
 * @throws ShtException when the library rejects an input
 */
fun wigner3jF32(j1: Int, j2: Int, j3: Int, m1: Int, m2: Int, m3: Int): Float = JavaSht.wigner3jF32(j1, j2, j3, m1, m2, m3)

/**
 * Return the smallest third degree and the number of third degrees of a family. This form uses float.
 * @param j1 a degree
 * @param j2 a degree
 * @param m1 an order
 * @param m2 an order
 * @return the smallest j3 and the count
 * @throws ShtException when the library rejects an input
 */
fun wigner3jRangeF32(j1: Int, j2: Int, m1: Int, m2: Int): IntArray = JavaSht.wigner3jRangeF32(j1, j2, m1, m2)

/**
 * Return the symbols of every third degree, with the smallest one. This form uses float.
 * @param j1 a degree
 * @param j2 a degree
 * @param m1 an order
 * @param m2 an order
 * @return the smallest j3 and the symbols
 * @throws ShtException when the library rejects an input
 */
fun wigner3jAllF32(j1: Int, j2: Int, m1: Int, m2: Int): JavaSht.Wigner3jFamily32 = JavaSht.wigner3jAllF32(j1, j2, m1, m2)

/**
 * Return one Clebsch-Gordan coefficient. This form uses float.
 * @param j1 a degree
 * @param m1 an order
 * @param j2 a degree
 * @param m2 an order
 * @param j a degree
 * @param m an order
 * @return the coefficient
 * @throws ShtException when the library rejects an input
 */
fun clebschGordanF32(j1: Int, m1: Int, j2: Int, m2: Int, j: Int, m: Int): Float = JavaSht.clebschGordanF32(j1, m1, j2, m2, j, m)

/**
 * Return the integral of three spherical harmonics. This form uses float.
 * @param l1 a degree
 * @param l2 a degree
 * @param l3 a degree
 * @param m1 an order
 * @param m2 an order
 * @param m3 an order
 * @return the coefficient
 * @throws ShtException when the library rejects an input
 */
fun gauntF32(l1: Int, l2: Int, l3: Int, m1: Int, m2: Int, m3: Int): Float = JavaSht.gauntF32(l1, l2, l3, m1, m2, m3)

/**
 * Return the coupling matrix of a mask spectrum, row by row. This form uses float.
 * @param w the mask power spectrum
 * @param top the top degree, at most 1023
 * @return the (top + 1) squared matrix values
 * @throws ShtException when the library rejects an input
 */
fun maskCoupling(w: FloatArray, top: Int): FloatArray = JavaSht.maskCoupling(w, top)

/**
 * Return the coupling matrix averaged over the degree bins. This form uses float.
 * @param m the coupling matrix
 * @param top the top degree
 * @param edges the ascending bin edges
 * @return one row and column for each bin
 * @throws ShtException when the library rejects an input
 */
fun binMatrix(m: FloatArray, top: Int, edges: IntArray): FloatArray = JavaSht.binMatrix(m, top, edges)

/**
 * Return the mean of a spectrum in each degree bin. This form uses float.
 * @param c the spectrum
 * @param edges the ascending bin edges
 * @return one value for each bin
 * @throws ShtException when the library rejects an input
 */
fun binSpectrum(c: FloatArray, edges: IntArray): FloatArray = JavaSht.binSpectrum(c, edges)

/**
 * Return the number of double work items of decouple. This form uses float.
 * @param n the number of bins
 * @return the number of work items
 * @throws ShtException when the library rejects an input
 */
fun decoupleWorkLenF32(n: Int): Long = JavaSht.decoupleWorkLenF32(n)

/**
 * Return the sky spectrum from a binned coupling matrix and a measured spectrum. This form uses float.
 * @param k the binned coupling matrix, n by n
 * @param n the number of bins
 * @param c the measured binned spectrum
 * @return the sky spectrum
 * @throws ShtException when the library rejects an input
 */
fun decouple(k: FloatArray, n: Int, c: FloatArray): FloatArray = JavaSht.decouple(k, n, c)

/**
 * Return the sky spectrum and its exact standard deviation. This form uses float.
 * @param k the binned coupling matrix, n by n
 * @param n the number of bins
 * @param c the measured binned spectrum
 * @param stdDev the standard deviation of the measured spectrum
 * @return the spectrum and its standard deviation
 * @throws ShtException when the library rejects an input
 */
fun decoupleU(k: FloatArray, n: Int, c: FloatArray, stdDev: FloatArray): JavaSht.Uncertain32 = JavaSht.decoupleU(k, n, c, stdDev)

/**
 * Return the apodised cap mask at one colatitude. This form uses float.
 * @param theta the colatitude in radians
 * @param radius the cap radius in radians The default is 1.0, the unit sphere.
 * @param width the edge width in radians
 * @return the mask value
 * @throws ShtException when the library rejects an input
 */
fun apodisedCap(theta: Float, radius: Float = 1.0f, width: Float): Float = JavaSht.apodisedCap(theta, radius, width)

/**
 * Return the number of double work items of apodisedCapSpectrum. This form uses float.
 * @param top the top degree
 * @return the number of work items
 * @throws ShtException when the library rejects an input
 */
fun apodisedCapWorkLenF32(top: Int): Long = JavaSht.apodisedCapWorkLenF32(top)

/**
 * Return the power spectrum of an apodised cap mask for degrees 0 through top. This form uses float.
 * @param radius the cap radius in radians The default is 1.0, the unit sphere.
 * @param width the edge width in radians
 * @param top the top degree, at most 2046
 * @return top + 1 values
 * @throws ShtException when the library rejects an input
 */
fun apodisedCapSpectrum(radius: Float = 1.0f, width: Float, top: Int): FloatArray = JavaSht.apodisedCapSpectrum(radius, width, top)
