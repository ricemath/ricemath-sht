// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_sht.h.

import CRiceMathSht

/// Call the C function `rm_sht_gauss_legendre_rings`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaussLegendreRings(cosines: inout [Double], weights: inout [Double]) throws {
    let cosinesP = shtAlloc(cosines)
    defer { cosinesP.deallocate() }
    let weightsP = shtAlloc(weights)
    defer { weightsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gauss_legendre_rings(rm_sht_gauss_legendre_rings_args(cosines: rm_sht_output_real(ptr: cosinesP, len: cosines.count), weights: rm_sht_output_real(ptr: weightsP, len: weights.count)), &detail)
    try shtCheck(status, detail)
    cosines = shtRead(cosinesP, cosines.count)
    weights = shtRead(weightsP, weights.count)
}

/// Call the C function `rm_sht_legendre_column`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func legendreColumn(m: Int, cosine: Double, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_legendre_column(rm_sht_legendre_column_args(m: m, cosine: cosine, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_legendre_value`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func legendreValue(m: Int, degree: Int, x: Double, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_legendre_value(rm_sht_legendre_value_args(m: m, degree: degree, x: x, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_ring_weights`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func ringWeights(rings: Grid, cosines: inout [Double], weights: inout [Double]) throws {
    let cosinesP = shtAlloc(cosines)
    defer { cosinesP.deallocate() }
    let weightsP = shtAlloc(weights)
    defer { weightsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_ring_weights(rm_sht_ring_weights_args(rings: rm_sht_grid(kind: rings.family.rawValue, count: rings.count, longitudes: rings.longitudes), cosines: rm_sht_output_real(ptr: cosinesP, len: cosines.count), weights: rm_sht_output_real(ptr: weightsP, len: weights.count)), &detail)
    try shtCheck(status, detail)
    cosines = shtRead(cosinesP, cosines.count)
    weights = shtRead(weightsP, weights.count)
}

/// Call the C function `rm_sht_coefficient_index`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func coefficientIndex(top: Int, l: Int, m: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_coefficient_index(rm_sht_coefficient_index_args(top: top, l: l, m: m, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_synthesis_at`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func synthesisAt(coefficients: [Complex<Double>], top: Int, longitude: Double, cosine: Double, out: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_synthesis_at(rm_sht_synthesis_at_args(coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, longitude: longitude, cosine: cosine, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_synthesis`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func synthesis(coefficients: [Complex<Double>], top: Int, grid: Grid, map: inout [Double], scratch: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_synthesis(rm_sht_synthesis_args(coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), map: rm_sht_output_real(ptr: mapP, len: map.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = shtRead(mapP, map.count)
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_analysis`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func analysis(map: [Double], grid: Grid, top: Int, coefficients: inout [Complex<Double>], scratch: inout [Double]) throws {
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_analysis(rm_sht_analysis_args(map: rm_sht_input_real(ptr: UnsafePointer(mapP), len: map.count), grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), top: top, coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_synthesis_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func synthesisU(coefficients: [Complex<Double>], stdDev: [Double], top: Int, grid: Grid, map: inout [Double], uncertainty: inout [Double], scratch: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let uncertaintyP = shtAlloc(uncertainty)
    defer { uncertaintyP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_synthesis_u(rm_sht_synthesis_u_args(coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), map: rm_sht_output_real(ptr: mapP, len: map.count), uncertainty: rm_sht_output_real(ptr: uncertaintyP, len: uncertainty.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = shtRead(mapP, map.count)
    uncertainty = shtRead(uncertaintyP, uncertainty.count)
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_analysis_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func analysisU(map: [Double], stdDev: [Double], grid: Grid, top: Int, coefficients: inout [Complex<Double>], variance: inout [ComplexVariance<Double>], scratch: inout [Double]) throws {
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let varianceP = shtAlloc(toC(variance))
    defer { varianceP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_analysis_u(rm_sht_analysis_u_args(map: rm_sht_input_real(ptr: UnsafePointer(mapP), len: map.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), top: top, coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), variance: rm_sht_output_complexvariance(ptr: varianceP, len: variance.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    variance = fromC(shtRead(varianceP, variance.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_wigner_d`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wignerD(l: Int, beta: Double, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_d(rm_sht_wigner_d_args(l: l, beta: beta, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_rotate`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func rotate(coefficients: inout [Complex<Double>], top: Int, alpha: Double, beta: Double, gamma: Double, scratch: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_rotate(rm_sht_rotate_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), top: top, alpha: alpha, beta: beta, gamma: gamma, scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_rotate_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func rotateU(coefficients: inout [Complex<Double>], stdDev: [Double], top: Int, alpha: Double, beta: Double, gamma: Double, uncertainty: inout [ComplexVariance<Double>], scratch: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_rotate_u(rm_sht_rotate_u_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, alpha: alpha, beta: beta, gamma: gamma, uncertainty: rm_sht_output_complexvariance(ptr: uncertaintyP, len: uncertainty.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_power_spectrum`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func powerSpectrum(coefficients: [Complex<Double>], top: Int, out: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_power_spectrum(rm_sht_power_spectrum_args(coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_power_spectrum_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func powerSpectrumU(coefficients: [Complex<Double>], stdDev: [Double], top: Int, out: inout [Double], uncertainty: inout [Double], noiseBias: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    let uncertaintyP = shtAlloc(uncertainty)
    defer { uncertaintyP.deallocate() }
    let noiseBiasP = shtAlloc(noiseBias)
    defer { noiseBiasP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_power_spectrum_u(rm_sht_power_spectrum_u_args(coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, out: rm_sht_output_real(ptr: outP, len: out.count), uncertainty: rm_sht_output_real(ptr: uncertaintyP, len: uncertainty.count), noise_bias: rm_sht_output_real(ptr: noiseBiasP, len: noiseBias.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
    uncertainty = shtRead(uncertaintyP, uncertainty.count)
    noiseBias = shtRead(noiseBiasP, noiseBias.count)
}

/// Call the C function `rm_sht_spin_column`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinColumn(spin: Int32, m: Int32, theta: Double, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_column(rm_sht_spin_column_args(spin: spin, m: m, theta: theta, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_spin_value`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinValue(spin: Int32, m: Int32, degree: Int, theta: Double, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_value(rm_sht_spin_value_args(spin: spin, m: m, degree: degree, theta: theta, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_equal_area_rings`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func equalAreaRings(nSide: Int, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_equal_area_rings(rm_sht_equal_area_rings_args(n_side: nSide, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_spin_scratch_len`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinScratchLen(top: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_scratch_len(rm_sht_spin_scratch_len_args(top: top, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_equal_area_pixels`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func equalAreaPixels(nSide: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_equal_area_pixels(rm_sht_equal_area_pixels_args(n_side: nSide, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_spin_coefficient_index`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinCoefficientIndex(top: Int, l: Int, m: Int32) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_coefficient_index(rm_sht_spin_coefficient_index_args(top: top, l: l, m: m, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_spin_synthesis`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinSynthesis(spin: Int32, coefficients: [Complex<Double>], top: Int, nSide: Int, map: inout [Complex<Double>], scratch: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_synthesis(rm_sht_spin_synthesis_args(spin: spin, coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, n_side: nSide, map: rm_sht_output_complex(ptr: mapP, len: map.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = fromC(shtRead(mapP, map.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_analysis`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinAnalysis(spin: Int32, map: [Complex<Double>], nSide: Int, top: Int, coefficients: inout [Complex<Double>], scratch: inout [Double]) throws {
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_analysis(rm_sht_spin_analysis_args(spin: spin, map: rm_sht_input_complex(ptr: UnsafePointer(mapP), len: map.count), n_side: nSide, top: top, coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_analysis_refined`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinAnalysisRefined(spin: Int32, map: [Complex<Double>], nSide: Int, top: Int, iterations: Int, coefficients: inout [Complex<Double>], residual: inout [Complex<Double>], delta: inout [Complex<Double>], scratch: inout [Double]) throws {
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let residualP = shtAlloc(toC(residual))
    defer { residualP.deallocate() }
    let deltaP = shtAlloc(toC(delta))
    defer { deltaP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_analysis_refined(rm_sht_spin_analysis_refined_args(spin: spin, map: rm_sht_input_complex(ptr: UnsafePointer(mapP), len: map.count), n_side: nSide, top: top, iterations: iterations, coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), residual: rm_sht_output_complex(ptr: residualP, len: residual.count), delta: rm_sht_output_complex(ptr: deltaP, len: delta.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    residual = fromC(shtRead(residualP, residual.count))
    delta = fromC(shtRead(deltaP, delta.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_synthesis_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinSynthesisU(spin: Int32, coefficients: [Complex<Double>], stdDev: [Double], top: Int, nSide: Int, map: inout [Complex<Double>], variance: inout [ComplexVariance<Double>], scratch: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let varianceP = shtAlloc(toC(variance))
    defer { varianceP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_synthesis_u(rm_sht_spin_synthesis_u_args(spin: spin, coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, n_side: nSide, map: rm_sht_output_complex(ptr: mapP, len: map.count), variance: rm_sht_output_complexvariance(ptr: varianceP, len: variance.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = fromC(shtRead(mapP, map.count))
    variance = fromC(shtRead(varianceP, variance.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_analysis_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinAnalysisU(spin: Int32, map: [Complex<Double>], stdDev: [Double], nSide: Int, top: Int, coefficients: inout [Complex<Double>], variance: inout [ComplexVariance<Double>], scratch: inout [Double]) throws {
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let varianceP = shtAlloc(toC(variance))
    defer { varianceP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_analysis_u(rm_sht_spin_analysis_u_args(spin: spin, map: rm_sht_input_complex(ptr: UnsafePointer(mapP), len: map.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), n_side: nSide, top: top, coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), variance: rm_sht_output_complexvariance(ptr: varianceP, len: variance.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    variance = fromC(shtRead(varianceP, variance.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_polar`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func polar(value: Complex<Double>, variance: ComplexVariance<Double>, out: inout [PolarResult<Double>]) throws {
    let outP = shtAlloc(toC(out))
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_polar(rm_sht_polar_args(value: rm_sht_complex(re: value.re, im: value.im), variance: rm_sht_complexvariance(re: variance.re, im: variance.im, covariance: variance.covariance), out: rm_sht_output_polar(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = fromC(shtRead(outP, out.count))
}

/// Call the C function `rm_sht_grid_scratch_len`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gridScratchLen(grid: Grid, top: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_grid_scratch_len(rm_sht_grid_scratch_len_args(grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), top: top, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_vector_work_len`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func vectorWorkLen(top: Int, nSide: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vector_work_len(rm_sht_vector_work_len_args(top: top, n_side: nSide, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_vector_synthesis`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func vectorSynthesis(gradient: [Complex<Double>], curl: [Complex<Double>], top: Int, radius: Double, nSide: Int, north: inout [Double], east: inout [Double], work: inout [Complex<Double>], scratch: inout [Double]) throws {
    let gradientP = shtAlloc(toC(gradient))
    defer { gradientP.deallocate() }
    let curlP = shtAlloc(toC(curl))
    defer { curlP.deallocate() }
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vector_synthesis(rm_sht_vector_synthesis_args(gradient: rm_sht_input_complex(ptr: UnsafePointer(gradientP), len: gradient.count), curl: rm_sht_input_complex(ptr: UnsafePointer(curlP), len: curl.count), top: top, radius: radius, n_side: nSide, north: rm_sht_output_real(ptr: northP, len: north.count), east: rm_sht_output_real(ptr: eastP, len: east.count), work: rm_sht_output_complex(ptr: workP, len: work.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    north = shtRead(northP, north.count)
    east = shtRead(eastP, east.count)
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_gradient_field`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gradientField(coefficients: [Complex<Double>], top: Int, radius: Double, nSide: Int, north: inout [Double], east: inout [Double], work: inout [Complex<Double>], scratch: inout [Double]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gradient_field(rm_sht_gradient_field_args(coefficients: rm_sht_input_complex(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, radius: radius, n_side: nSide, north: rm_sht_output_real(ptr: northP, len: north.count), east: rm_sht_output_real(ptr: eastP, len: east.count), work: rm_sht_output_complex(ptr: workP, len: work.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    north = shtRead(northP, north.count)
    east = shtRead(eastP, east.count)
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_vector_analysis`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func vectorAnalysis(north: [Double], east: [Double], nSide: Int, top: Int, radius: Double, iterations: Int, gradient: inout [Complex<Double>], curl: inout [Complex<Double>], work: inout [Complex<Double>], scratch: inout [Double]) throws {
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let gradientP = shtAlloc(toC(gradient))
    defer { gradientP.deallocate() }
    let curlP = shtAlloc(toC(curl))
    defer { curlP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vector_analysis(rm_sht_vector_analysis_args(north: rm_sht_input_real(ptr: UnsafePointer(northP), len: north.count), east: rm_sht_input_real(ptr: UnsafePointer(eastP), len: east.count), n_side: nSide, top: top, radius: radius, iterations: iterations, gradient: rm_sht_output_complex(ptr: gradientP, len: gradient.count), curl: rm_sht_output_complex(ptr: curlP, len: curl.count), work: rm_sht_output_complex(ptr: workP, len: work.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    gradient = fromC(shtRead(gradientP, gradient.count))
    curl = fromC(shtRead(curlP, curl.count))
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_divergence`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func divergence(north: [Double], east: [Double], nSide: Int, top: Int, radius: Double, iterations: Int, out: inout [Complex<Double>], work: inout [Complex<Double>], scratch: inout [Double]) throws {
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let outP = shtAlloc(toC(out))
    defer { outP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_divergence(rm_sht_divergence_args(north: rm_sht_input_real(ptr: UnsafePointer(northP), len: north.count), east: rm_sht_input_real(ptr: UnsafePointer(eastP), len: east.count), n_side: nSide, top: top, radius: radius, iterations: iterations, out: rm_sht_output_complex(ptr: outP, len: out.count), work: rm_sht_output_complex(ptr: workP, len: work.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    out = fromC(shtRead(outP, out.count))
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_vertical_curl`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func verticalCurl(north: [Double], east: [Double], nSide: Int, top: Int, radius: Double, iterations: Int, out: inout [Complex<Double>], work: inout [Complex<Double>], scratch: inout [Double]) throws {
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let outP = shtAlloc(toC(out))
    defer { outP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vertical_curl(rm_sht_vertical_curl_args(north: rm_sht_input_real(ptr: UnsafePointer(northP), len: north.count), east: rm_sht_input_real(ptr: UnsafePointer(eastP), len: east.count), n_side: nSide, top: top, radius: radius, iterations: iterations, out: rm_sht_output_complex(ptr: outP, len: out.count), work: rm_sht_output_complex(ptr: workP, len: work.count), scratch: rm_sht_output_real(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    out = fromC(shtRead(outP, out.count))
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_laplacian`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func laplacian(coefficients: inout [Complex<Double>], top: Int, radius: Double) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_laplacian(rm_sht_laplacian_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), top: top, radius: radius), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
}

/// Call the C function `rm_sht_inverse_laplacian`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func inverseLaplacian(coefficients: inout [Complex<Double>], top: Int, radius: Double) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_inverse_laplacian(rm_sht_inverse_laplacian_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), top: top, radius: radius), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
}

/// Call the C function `rm_sht_gaussian_smooth`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaussianSmooth(coefficients: inout [Complex<Double>], top: Int, radius: Double, sigma: Double) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gaussian_smooth(rm_sht_gaussian_smooth_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), top: top, radius: radius, sigma: sigma), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
}

/// Call the C function `rm_sht_laplacian_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func laplacianU(coefficients: inout [Complex<Double>], stdDev: [Double], top: Int, radius: Double, uncertainty: inout [ComplexVariance<Double>]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_laplacian_u(rm_sht_laplacian_u_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, radius: radius, uncertainty: rm_sht_output_complexvariance(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
}

/// Call the C function `rm_sht_inverse_laplacian_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func inverseLaplacianU(coefficients: inout [Complex<Double>], stdDev: [Double], top: Int, radius: Double, uncertainty: inout [ComplexVariance<Double>]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_inverse_laplacian_u(rm_sht_inverse_laplacian_u_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, radius: radius, uncertainty: rm_sht_output_complexvariance(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
}

/// Call the C function `rm_sht_gaussian_smooth_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaussianSmoothU(coefficients: inout [Complex<Double>], stdDev: [Double], top: Int, radius: Double, sigma: Double, uncertainty: inout [ComplexVariance<Double>]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gaussian_smooth_u(rm_sht_gaussian_smooth_u_args(coefficients: rm_sht_output_complex(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, radius: radius, sigma: sigma, uncertainty: rm_sht_output_complexvariance(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
}

/// Call the C function `rm_sht_wigner_3j`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wigner3j(j1: Int, j2: Int, j3: Int, m1: Int, m2: Int, m3: Int, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_3j(rm_sht_wigner_3j_args(j1: j1, j2: j2, j3: j3, m1: m1, m2: m2, m3: m3, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_wigner_3j_range`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wigner3jRange(j1: Int, j2: Int, m1: Int, m2: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_3j_range(rm_sht_wigner_3j_range_args(j1: j1, j2: j2, m1: m1, m2: m2, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_wigner_3j_all`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wigner3jAll(j1: Int, j2: Int, m1: Int, m2: Int, out: inout [Double], first: inout [Int]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    let firstP = shtAlloc(first)
    defer { firstP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_3j_all(rm_sht_wigner_3j_all_args(j1: j1, j2: j2, m1: m1, m2: m2, out: rm_sht_output_real(ptr: outP, len: out.count), first: rm_sht_output_size(ptr: firstP, len: first.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
    first = shtRead(firstP, first.count)
}

/// Call the C function `rm_sht_clebsch_gordan`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func clebschGordan(j1: Int, m1: Int, j2: Int, m2: Int, j: Int, m: Int, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_clebsch_gordan(rm_sht_clebsch_gordan_args(j1: j1, m1: m1, j2: j2, m2: m2, j: j, m: m, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_gaunt`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaunt(l1: Int, l2: Int, l3: Int, m1: Int, m2: Int, m3: Int, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gaunt(rm_sht_gaunt_args(l1: l1, l2: l2, l3: l3, m1: m1, m2: m2, m3: m3, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_mask_coupling`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func maskCoupling(w: [Double], top: Int, out: inout [Double]) throws {
    let wP = shtAlloc(w)
    defer { wP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_mask_coupling(rm_sht_mask_coupling_args(w: rm_sht_input_real(ptr: UnsafePointer(wP), len: w.count), top: top, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_bin_matrix`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func binMatrix(m: [Double], top: Int, edges: [Int], out: inout [Double]) throws {
    let mP = shtAlloc(m)
    defer { mP.deallocate() }
    let edgesP = shtAlloc(edges)
    defer { edgesP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_bin_matrix(rm_sht_bin_matrix_args(m: rm_sht_input_real(ptr: UnsafePointer(mP), len: m.count), top: top, edges: rm_sht_input_size(ptr: UnsafePointer(edgesP), len: edges.count), out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_bin_spectrum`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func binSpectrum(c: [Double], edges: [Int], out: inout [Double]) throws {
    let cP = shtAlloc(c)
    defer { cP.deallocate() }
    let edgesP = shtAlloc(edges)
    defer { edgesP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_bin_spectrum(rm_sht_bin_spectrum_args(c: rm_sht_input_real(ptr: UnsafePointer(cP), len: c.count), edges: rm_sht_input_size(ptr: UnsafePointer(edgesP), len: edges.count), out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_decouple_work_len`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func decoupleWorkLen(n: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_decouple_work_len(rm_sht_decouple_work_len_args(n: n, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_decouple`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func decouple(k: [Double], n: Int, c: [Double], work: inout [Double], out: inout [Double]) throws {
    let kP = shtAlloc(k)
    defer { kP.deallocate() }
    let cP = shtAlloc(c)
    defer { cP.deallocate() }
    let workP = shtAlloc(work)
    defer { workP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_decouple(rm_sht_decouple_args(k: rm_sht_input_real(ptr: UnsafePointer(kP), len: k.count), n: n, c: rm_sht_input_real(ptr: UnsafePointer(cP), len: c.count), work: rm_sht_output_wide(ptr: workP, len: work.count), out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    work = shtRead(workP, work.count)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_decouple_u`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func decoupleU(k: [Double], n: Int, c: [Double], stdDev: [Double], work: inout [Double], out: inout [Double], uncertainty: inout [Double]) throws {
    let kP = shtAlloc(k)
    defer { kP.deallocate() }
    let cP = shtAlloc(c)
    defer { cP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let workP = shtAlloc(work)
    defer { workP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    let uncertaintyP = shtAlloc(uncertainty)
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_decouple_u(rm_sht_decouple_u_args(k: rm_sht_input_real(ptr: UnsafePointer(kP), len: k.count), n: n, c: rm_sht_input_real(ptr: UnsafePointer(cP), len: c.count), std_dev: rm_sht_input_real(ptr: UnsafePointer(stdDevP), len: stdDev.count), work: rm_sht_output_wide(ptr: workP, len: work.count), out: rm_sht_output_real(ptr: outP, len: out.count), uncertainty: rm_sht_output_real(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    work = shtRead(workP, work.count)
    out = shtRead(outP, out.count)
    uncertainty = shtRead(uncertaintyP, uncertainty.count)
}

/// Call the C function `rm_sht_apodised_cap`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func apodisedCap(theta: Double, radius: Double, width: Double, out: inout [Double]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_apodised_cap(rm_sht_apodised_cap_args(theta: theta, radius: radius, width: width, out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_apodised_cap_work_len`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func apodisedCapWorkLen(top: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_apodised_cap_work_len(rm_sht_apodised_cap_work_len_args(top: top, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_apodised_cap_spectrum`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func apodisedCapSpectrum(radius: Double, width: Double, top: Int, work: inout [Double], out: inout [Double]) throws {
    let workP = shtAlloc(work)
    defer { workP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_apodised_cap_spectrum(rm_sht_apodised_cap_spectrum_args(radius: radius, width: width, top: top, work: rm_sht_output_wide(ptr: workP, len: work.count), out: rm_sht_output_real(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    work = shtRead(workP, work.count)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_gauss_legendre_rings_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaussLegendreRings(cosines: inout [Float], weights: inout [Float]) throws {
    let cosinesP = shtAlloc(cosines)
    defer { cosinesP.deallocate() }
    let weightsP = shtAlloc(weights)
    defer { weightsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gauss_legendre_rings_f32(rm_sht_gauss_legendre_rings_f32_args(cosines: rm_sht_output_real_f32(ptr: cosinesP, len: cosines.count), weights: rm_sht_output_real_f32(ptr: weightsP, len: weights.count)), &detail)
    try shtCheck(status, detail)
    cosines = shtRead(cosinesP, cosines.count)
    weights = shtRead(weightsP, weights.count)
}

/// Call the C function `rm_sht_legendre_column_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func legendreColumn(m: Int, cosine: Float, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_legendre_column_f32(rm_sht_legendre_column_f32_args(m: m, cosine: cosine, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_legendre_value_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func legendreValue(m: Int, degree: Int, x: Float, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_legendre_value_f32(rm_sht_legendre_value_f32_args(m: m, degree: degree, x: x, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_ring_weights_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func ringWeights(rings: Grid, cosines: inout [Float], weights: inout [Float]) throws {
    let cosinesP = shtAlloc(cosines)
    defer { cosinesP.deallocate() }
    let weightsP = shtAlloc(weights)
    defer { weightsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_ring_weights_f32(rm_sht_ring_weights_f32_args(rings: rm_sht_grid(kind: rings.family.rawValue, count: rings.count, longitudes: rings.longitudes), cosines: rm_sht_output_real_f32(ptr: cosinesP, len: cosines.count), weights: rm_sht_output_real_f32(ptr: weightsP, len: weights.count)), &detail)
    try shtCheck(status, detail)
    cosines = shtRead(cosinesP, cosines.count)
    weights = shtRead(weightsP, weights.count)
}

/// Call the C function `rm_sht_coefficient_index_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func coefficientIndexF32(top: Int, l: Int, m: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_coefficient_index_f32(rm_sht_coefficient_index_f32_args(top: top, l: l, m: m, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_synthesis_at_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func synthesisAt(coefficients: [Complex<Float>], top: Int, longitude: Float, cosine: Float, out: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_synthesis_at_f32(rm_sht_synthesis_at_f32_args(coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, longitude: longitude, cosine: cosine, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_synthesis_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func synthesis(coefficients: [Complex<Float>], top: Int, grid: Grid, map: inout [Float], scratch: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_synthesis_f32(rm_sht_synthesis_f32_args(coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), map: rm_sht_output_real_f32(ptr: mapP, len: map.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = shtRead(mapP, map.count)
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_analysis_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func analysis(map: [Float], grid: Grid, top: Int, coefficients: inout [Complex<Float>], scratch: inout [Float]) throws {
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_analysis_f32(rm_sht_analysis_f32_args(map: rm_sht_input_real_f32(ptr: UnsafePointer(mapP), len: map.count), grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), top: top, coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_synthesis_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func synthesisU(coefficients: [Complex<Float>], stdDev: [Float], top: Int, grid: Grid, map: inout [Float], uncertainty: inout [Float], scratch: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let uncertaintyP = shtAlloc(uncertainty)
    defer { uncertaintyP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_synthesis_u_f32(rm_sht_synthesis_u_f32_args(coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), map: rm_sht_output_real_f32(ptr: mapP, len: map.count), uncertainty: rm_sht_output_real_f32(ptr: uncertaintyP, len: uncertainty.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = shtRead(mapP, map.count)
    uncertainty = shtRead(uncertaintyP, uncertainty.count)
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_analysis_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func analysisU(map: [Float], stdDev: [Float], grid: Grid, top: Int, coefficients: inout [Complex<Float>], variance: inout [ComplexVariance<Float>], scratch: inout [Float]) throws {
    let mapP = shtAlloc(map)
    defer { mapP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let varianceP = shtAlloc(toC(variance))
    defer { varianceP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_analysis_u_f32(rm_sht_analysis_u_f32_args(map: rm_sht_input_real_f32(ptr: UnsafePointer(mapP), len: map.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), top: top, coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), variance: rm_sht_output_complexvariance_f32(ptr: varianceP, len: variance.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    variance = fromC(shtRead(varianceP, variance.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_wigner_d_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wignerD(l: Int, beta: Float, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_d_f32(rm_sht_wigner_d_f32_args(l: l, beta: beta, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_rotate_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func rotate(coefficients: inout [Complex<Float>], top: Int, alpha: Float, beta: Float, gamma: Float, scratch: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_rotate_f32(rm_sht_rotate_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), top: top, alpha: alpha, beta: beta, gamma: gamma, scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_rotate_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func rotateU(coefficients: inout [Complex<Float>], stdDev: [Float], top: Int, alpha: Float, beta: Float, gamma: Float, uncertainty: inout [ComplexVariance<Float>], scratch: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_rotate_u_f32(rm_sht_rotate_u_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, alpha: alpha, beta: beta, gamma: gamma, uncertainty: rm_sht_output_complexvariance_f32(ptr: uncertaintyP, len: uncertainty.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_power_spectrum_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func powerSpectrum(coefficients: [Complex<Float>], top: Int, out: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_power_spectrum_f32(rm_sht_power_spectrum_f32_args(coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_power_spectrum_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func powerSpectrumU(coefficients: [Complex<Float>], stdDev: [Float], top: Int, out: inout [Float], uncertainty: inout [Float], noiseBias: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    let uncertaintyP = shtAlloc(uncertainty)
    defer { uncertaintyP.deallocate() }
    let noiseBiasP = shtAlloc(noiseBias)
    defer { noiseBiasP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_power_spectrum_u_f32(rm_sht_power_spectrum_u_f32_args(coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, out: rm_sht_output_real_f32(ptr: outP, len: out.count), uncertainty: rm_sht_output_real_f32(ptr: uncertaintyP, len: uncertainty.count), noise_bias: rm_sht_output_real_f32(ptr: noiseBiasP, len: noiseBias.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
    uncertainty = shtRead(uncertaintyP, uncertainty.count)
    noiseBias = shtRead(noiseBiasP, noiseBias.count)
}

/// Call the C function `rm_sht_spin_column_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinColumn(spin: Int32, m: Int32, theta: Float, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_column_f32(rm_sht_spin_column_f32_args(spin: spin, m: m, theta: theta, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_spin_value_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinValue(spin: Int32, m: Int32, degree: Int, theta: Float, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_value_f32(rm_sht_spin_value_f32_args(spin: spin, m: m, degree: degree, theta: theta, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_equal_area_rings_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func equalAreaRings(nSide: Int, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_equal_area_rings_f32(rm_sht_equal_area_rings_f32_args(n_side: nSide, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_spin_scratch_len_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinScratchLenF32(top: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_scratch_len_f32(rm_sht_spin_scratch_len_f32_args(top: top, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_equal_area_pixels_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func equalAreaPixelsF32(nSide: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_equal_area_pixels_f32(rm_sht_equal_area_pixels_f32_args(n_side: nSide, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_spin_coefficient_index_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinCoefficientIndexF32(top: Int, l: Int, m: Int32) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_coefficient_index_f32(rm_sht_spin_coefficient_index_f32_args(top: top, l: l, m: m, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_spin_synthesis_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinSynthesis(spin: Int32, coefficients: [Complex<Float>], top: Int, nSide: Int, map: inout [Complex<Float>], scratch: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_synthesis_f32(rm_sht_spin_synthesis_f32_args(spin: spin, coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, n_side: nSide, map: rm_sht_output_complex_f32(ptr: mapP, len: map.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = fromC(shtRead(mapP, map.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_analysis_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinAnalysis(spin: Int32, map: [Complex<Float>], nSide: Int, top: Int, coefficients: inout [Complex<Float>], scratch: inout [Float]) throws {
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_analysis_f32(rm_sht_spin_analysis_f32_args(spin: spin, map: rm_sht_input_complex_f32(ptr: UnsafePointer(mapP), len: map.count), n_side: nSide, top: top, coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_analysis_refined_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinAnalysisRefined(spin: Int32, map: [Complex<Float>], nSide: Int, top: Int, iterations: Int, coefficients: inout [Complex<Float>], residual: inout [Complex<Float>], delta: inout [Complex<Float>], scratch: inout [Float]) throws {
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let residualP = shtAlloc(toC(residual))
    defer { residualP.deallocate() }
    let deltaP = shtAlloc(toC(delta))
    defer { deltaP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_analysis_refined_f32(rm_sht_spin_analysis_refined_f32_args(spin: spin, map: rm_sht_input_complex_f32(ptr: UnsafePointer(mapP), len: map.count), n_side: nSide, top: top, iterations: iterations, coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), residual: rm_sht_output_complex_f32(ptr: residualP, len: residual.count), delta: rm_sht_output_complex_f32(ptr: deltaP, len: delta.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    residual = fromC(shtRead(residualP, residual.count))
    delta = fromC(shtRead(deltaP, delta.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_synthesis_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinSynthesisU(spin: Int32, coefficients: [Complex<Float>], stdDev: [Float], top: Int, nSide: Int, map: inout [Complex<Float>], variance: inout [ComplexVariance<Float>], scratch: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let varianceP = shtAlloc(toC(variance))
    defer { varianceP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_synthesis_u_f32(rm_sht_spin_synthesis_u_f32_args(spin: spin, coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, n_side: nSide, map: rm_sht_output_complex_f32(ptr: mapP, len: map.count), variance: rm_sht_output_complexvariance_f32(ptr: varianceP, len: variance.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    map = fromC(shtRead(mapP, map.count))
    variance = fromC(shtRead(varianceP, variance.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_spin_analysis_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func spinAnalysisU(spin: Int32, map: [Complex<Float>], stdDev: [Float], nSide: Int, top: Int, coefficients: inout [Complex<Float>], variance: inout [ComplexVariance<Float>], scratch: inout [Float]) throws {
    let mapP = shtAlloc(toC(map))
    defer { mapP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let varianceP = shtAlloc(toC(variance))
    defer { varianceP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_spin_analysis_u_f32(rm_sht_spin_analysis_u_f32_args(spin: spin, map: rm_sht_input_complex_f32(ptr: UnsafePointer(mapP), len: map.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), n_side: nSide, top: top, coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), variance: rm_sht_output_complexvariance_f32(ptr: varianceP, len: variance.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    variance = fromC(shtRead(varianceP, variance.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_polar_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func polar(value: Complex<Float>, variance: ComplexVariance<Float>, out: inout [PolarResult<Float>]) throws {
    let outP = shtAlloc(toC(out))
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_polar_f32(rm_sht_polar_f32_args(value: rm_sht_complex_f32(re: value.re, im: value.im), variance: rm_sht_complexvariance_f32(re: variance.re, im: variance.im, covariance: variance.covariance), out: rm_sht_output_polar_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = fromC(shtRead(outP, out.count))
}

/// Call the C function `rm_sht_grid_scratch_len_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gridScratchLenF32(grid: Grid, top: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_grid_scratch_len_f32(rm_sht_grid_scratch_len_f32_args(grid: rm_sht_grid(kind: grid.family.rawValue, count: grid.count, longitudes: grid.longitudes), top: top, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_vector_work_len_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func vectorWorkLenF32(top: Int, nSide: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vector_work_len_f32(rm_sht_vector_work_len_f32_args(top: top, n_side: nSide, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_vector_synthesis_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func vectorSynthesis(gradient: [Complex<Float>], curl: [Complex<Float>], top: Int, radius: Float, nSide: Int, north: inout [Float], east: inout [Float], work: inout [Complex<Float>], scratch: inout [Float]) throws {
    let gradientP = shtAlloc(toC(gradient))
    defer { gradientP.deallocate() }
    let curlP = shtAlloc(toC(curl))
    defer { curlP.deallocate() }
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vector_synthesis_f32(rm_sht_vector_synthesis_f32_args(gradient: rm_sht_input_complex_f32(ptr: UnsafePointer(gradientP), len: gradient.count), curl: rm_sht_input_complex_f32(ptr: UnsafePointer(curlP), len: curl.count), top: top, radius: radius, n_side: nSide, north: rm_sht_output_real_f32(ptr: northP, len: north.count), east: rm_sht_output_real_f32(ptr: eastP, len: east.count), work: rm_sht_output_complex_f32(ptr: workP, len: work.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    north = shtRead(northP, north.count)
    east = shtRead(eastP, east.count)
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_gradient_field_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gradientField(coefficients: [Complex<Float>], top: Int, radius: Float, nSide: Int, north: inout [Float], east: inout [Float], work: inout [Complex<Float>], scratch: inout [Float]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gradient_field_f32(rm_sht_gradient_field_f32_args(coefficients: rm_sht_input_complex_f32(ptr: UnsafePointer(coefficientsP), len: coefficients.count), top: top, radius: radius, n_side: nSide, north: rm_sht_output_real_f32(ptr: northP, len: north.count), east: rm_sht_output_real_f32(ptr: eastP, len: east.count), work: rm_sht_output_complex_f32(ptr: workP, len: work.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    north = shtRead(northP, north.count)
    east = shtRead(eastP, east.count)
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_vector_analysis_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func vectorAnalysis(north: [Float], east: [Float], nSide: Int, top: Int, radius: Float, iterations: Int, gradient: inout [Complex<Float>], curl: inout [Complex<Float>], work: inout [Complex<Float>], scratch: inout [Float]) throws {
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let gradientP = shtAlloc(toC(gradient))
    defer { gradientP.deallocate() }
    let curlP = shtAlloc(toC(curl))
    defer { curlP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vector_analysis_f32(rm_sht_vector_analysis_f32_args(north: rm_sht_input_real_f32(ptr: UnsafePointer(northP), len: north.count), east: rm_sht_input_real_f32(ptr: UnsafePointer(eastP), len: east.count), n_side: nSide, top: top, radius: radius, iterations: iterations, gradient: rm_sht_output_complex_f32(ptr: gradientP, len: gradient.count), curl: rm_sht_output_complex_f32(ptr: curlP, len: curl.count), work: rm_sht_output_complex_f32(ptr: workP, len: work.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    gradient = fromC(shtRead(gradientP, gradient.count))
    curl = fromC(shtRead(curlP, curl.count))
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_divergence_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func divergence(north: [Float], east: [Float], nSide: Int, top: Int, radius: Float, iterations: Int, out: inout [Complex<Float>], work: inout [Complex<Float>], scratch: inout [Float]) throws {
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let outP = shtAlloc(toC(out))
    defer { outP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_divergence_f32(rm_sht_divergence_f32_args(north: rm_sht_input_real_f32(ptr: UnsafePointer(northP), len: north.count), east: rm_sht_input_real_f32(ptr: UnsafePointer(eastP), len: east.count), n_side: nSide, top: top, radius: radius, iterations: iterations, out: rm_sht_output_complex_f32(ptr: outP, len: out.count), work: rm_sht_output_complex_f32(ptr: workP, len: work.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    out = fromC(shtRead(outP, out.count))
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_vertical_curl_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func verticalCurl(north: [Float], east: [Float], nSide: Int, top: Int, radius: Float, iterations: Int, out: inout [Complex<Float>], work: inout [Complex<Float>], scratch: inout [Float]) throws {
    let northP = shtAlloc(north)
    defer { northP.deallocate() }
    let eastP = shtAlloc(east)
    defer { eastP.deallocate() }
    let outP = shtAlloc(toC(out))
    defer { outP.deallocate() }
    let workP = shtAlloc(toC(work))
    defer { workP.deallocate() }
    let scratchP = shtAlloc(scratch)
    defer { scratchP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_vertical_curl_f32(rm_sht_vertical_curl_f32_args(north: rm_sht_input_real_f32(ptr: UnsafePointer(northP), len: north.count), east: rm_sht_input_real_f32(ptr: UnsafePointer(eastP), len: east.count), n_side: nSide, top: top, radius: radius, iterations: iterations, out: rm_sht_output_complex_f32(ptr: outP, len: out.count), work: rm_sht_output_complex_f32(ptr: workP, len: work.count), scratch: rm_sht_output_real_f32(ptr: scratchP, len: scratch.count)), &detail)
    try shtCheck(status, detail)
    out = fromC(shtRead(outP, out.count))
    work = fromC(shtRead(workP, work.count))
    scratch = shtRead(scratchP, scratch.count)
}

/// Call the C function `rm_sht_laplacian_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func laplacian(coefficients: inout [Complex<Float>], top: Int, radius: Float) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_laplacian_f32(rm_sht_laplacian_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), top: top, radius: radius), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
}

/// Call the C function `rm_sht_inverse_laplacian_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func inverseLaplacian(coefficients: inout [Complex<Float>], top: Int, radius: Float) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_inverse_laplacian_f32(rm_sht_inverse_laplacian_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), top: top, radius: radius), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
}

/// Call the C function `rm_sht_gaussian_smooth_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaussianSmooth(coefficients: inout [Complex<Float>], top: Int, radius: Float, sigma: Float) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gaussian_smooth_f32(rm_sht_gaussian_smooth_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), top: top, radius: radius, sigma: sigma), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
}

/// Call the C function `rm_sht_laplacian_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func laplacianU(coefficients: inout [Complex<Float>], stdDev: [Float], top: Int, radius: Float, uncertainty: inout [ComplexVariance<Float>]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_laplacian_u_f32(rm_sht_laplacian_u_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, radius: radius, uncertainty: rm_sht_output_complexvariance_f32(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
}

/// Call the C function `rm_sht_inverse_laplacian_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func inverseLaplacianU(coefficients: inout [Complex<Float>], stdDev: [Float], top: Int, radius: Float, uncertainty: inout [ComplexVariance<Float>]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_inverse_laplacian_u_f32(rm_sht_inverse_laplacian_u_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, radius: radius, uncertainty: rm_sht_output_complexvariance_f32(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
}

/// Call the C function `rm_sht_gaussian_smooth_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaussianSmoothU(coefficients: inout [Complex<Float>], stdDev: [Float], top: Int, radius: Float, sigma: Float, uncertainty: inout [ComplexVariance<Float>]) throws {
    let coefficientsP = shtAlloc(toC(coefficients))
    defer { coefficientsP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let uncertaintyP = shtAlloc(toC(uncertainty))
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gaussian_smooth_u_f32(rm_sht_gaussian_smooth_u_f32_args(coefficients: rm_sht_output_complex_f32(ptr: coefficientsP, len: coefficients.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), top: top, radius: radius, sigma: sigma, uncertainty: rm_sht_output_complexvariance_f32(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    coefficients = fromC(shtRead(coefficientsP, coefficients.count))
    uncertainty = fromC(shtRead(uncertaintyP, uncertainty.count))
}

/// Call the C function `rm_sht_wigner_3j_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wigner3j(j1: Int, j2: Int, j3: Int, m1: Int, m2: Int, m3: Int, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_3j_f32(rm_sht_wigner_3j_f32_args(j1: j1, j2: j2, j3: j3, m1: m1, m2: m2, m3: m3, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_wigner_3j_range_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wigner3jRangeF32(j1: Int, j2: Int, m1: Int, m2: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_3j_range_f32(rm_sht_wigner_3j_range_f32_args(j1: j1, j2: j2, m1: m1, m2: m2, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_wigner_3j_all_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func wigner3jAll(j1: Int, j2: Int, m1: Int, m2: Int, out: inout [Float], first: inout [Int]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    let firstP = shtAlloc(first)
    defer { firstP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_wigner_3j_all_f32(rm_sht_wigner_3j_all_f32_args(j1: j1, j2: j2, m1: m1, m2: m2, out: rm_sht_output_real_f32(ptr: outP, len: out.count), first: rm_sht_output_size(ptr: firstP, len: first.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
    first = shtRead(firstP, first.count)
}

/// Call the C function `rm_sht_clebsch_gordan_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func clebschGordan(j1: Int, m1: Int, j2: Int, m2: Int, j: Int, m: Int, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_clebsch_gordan_f32(rm_sht_clebsch_gordan_f32_args(j1: j1, m1: m1, j2: j2, m2: m2, j: j, m: m, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_gaunt_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func gaunt(l1: Int, l2: Int, l3: Int, m1: Int, m2: Int, m3: Int, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_gaunt_f32(rm_sht_gaunt_f32_args(l1: l1, l2: l2, l3: l3, m1: m1, m2: m2, m3: m3, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_mask_coupling_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func maskCoupling(w: [Float], top: Int, out: inout [Float]) throws {
    let wP = shtAlloc(w)
    defer { wP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_mask_coupling_f32(rm_sht_mask_coupling_f32_args(w: rm_sht_input_real_f32(ptr: UnsafePointer(wP), len: w.count), top: top, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_bin_matrix_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func binMatrix(m: [Float], top: Int, edges: [Int], out: inout [Float]) throws {
    let mP = shtAlloc(m)
    defer { mP.deallocate() }
    let edgesP = shtAlloc(edges)
    defer { edgesP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_bin_matrix_f32(rm_sht_bin_matrix_f32_args(m: rm_sht_input_real_f32(ptr: UnsafePointer(mP), len: m.count), top: top, edges: rm_sht_input_size(ptr: UnsafePointer(edgesP), len: edges.count), out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_bin_spectrum_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func binSpectrum(c: [Float], edges: [Int], out: inout [Float]) throws {
    let cP = shtAlloc(c)
    defer { cP.deallocate() }
    let edgesP = shtAlloc(edges)
    defer { edgesP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_bin_spectrum_f32(rm_sht_bin_spectrum_f32_args(c: rm_sht_input_real_f32(ptr: UnsafePointer(cP), len: c.count), edges: rm_sht_input_size(ptr: UnsafePointer(edgesP), len: edges.count), out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_decouple_work_len_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func decoupleWorkLenF32(n: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_decouple_work_len_f32(rm_sht_decouple_work_len_f32_args(n: n, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_decouple_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func decouple(k: [Float], n: Int, c: [Float], work: inout [Double], out: inout [Float]) throws {
    let kP = shtAlloc(k)
    defer { kP.deallocate() }
    let cP = shtAlloc(c)
    defer { cP.deallocate() }
    let workP = shtAlloc(work)
    defer { workP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_decouple_f32(rm_sht_decouple_f32_args(k: rm_sht_input_real_f32(ptr: UnsafePointer(kP), len: k.count), n: n, c: rm_sht_input_real_f32(ptr: UnsafePointer(cP), len: c.count), work: rm_sht_output_wide(ptr: workP, len: work.count), out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    work = shtRead(workP, work.count)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_decouple_u_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func decoupleU(k: [Float], n: Int, c: [Float], stdDev: [Float], work: inout [Double], out: inout [Float], uncertainty: inout [Float]) throws {
    let kP = shtAlloc(k)
    defer { kP.deallocate() }
    let cP = shtAlloc(c)
    defer { cP.deallocate() }
    let stdDevP = shtAlloc(stdDev)
    defer { stdDevP.deallocate() }
    let workP = shtAlloc(work)
    defer { workP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    let uncertaintyP = shtAlloc(uncertainty)
    defer { uncertaintyP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_decouple_u_f32(rm_sht_decouple_u_f32_args(k: rm_sht_input_real_f32(ptr: UnsafePointer(kP), len: k.count), n: n, c: rm_sht_input_real_f32(ptr: UnsafePointer(cP), len: c.count), std_dev: rm_sht_input_real_f32(ptr: UnsafePointer(stdDevP), len: stdDev.count), work: rm_sht_output_wide(ptr: workP, len: work.count), out: rm_sht_output_real_f32(ptr: outP, len: out.count), uncertainty: rm_sht_output_real_f32(ptr: uncertaintyP, len: uncertainty.count)), &detail)
    try shtCheck(status, detail)
    work = shtRead(workP, work.count)
    out = shtRead(outP, out.count)
    uncertainty = shtRead(uncertaintyP, uncertainty.count)
}

/// Call the C function `rm_sht_apodised_cap_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func apodisedCap(theta: Float, radius: Float, width: Float, out: inout [Float]) throws {
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_apodised_cap_f32(rm_sht_apodised_cap_f32_args(theta: theta, radius: radius, width: width, out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    out = shtRead(outP, out.count)
}

/// Call the C function `rm_sht_apodised_cap_work_len_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func apodisedCapWorkLenF32(top: Int) throws -> Int {
    let outP = shtAlloc([0])
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_apodised_cap_work_len_f32(rm_sht_apodised_cap_work_len_f32_args(top: top, out: rm_sht_output_size(ptr: outP, len: 1)), &detail)
    try shtCheck(status, detail)
    return shtRead(outP, 1)[0]
}

/// Call the C function `rm_sht_apodised_cap_spectrum_f32`.
/// - Throws: ``ShtError`` when the C library rejects an input.
public func apodisedCapSpectrum(radius: Float, width: Float, top: Int, work: inout [Double], out: inout [Float]) throws {
    let workP = shtAlloc(work)
    defer { workP.deallocate() }
    let outP = shtAlloc(out)
    defer { outP.deallocate() }
    var detail = rm_sht_detail()
    let status = rm_sht_apodised_cap_spectrum_f32(rm_sht_apodised_cap_spectrum_f32_args(radius: radius, width: width, top: top, work: rm_sht_output_wide(ptr: workP, len: work.count), out: rm_sht_output_real_f32(ptr: outP, len: out.count)), &detail)
    try shtCheck(status, detail)
    work = shtRead(workP, work.count)
    out = shtRead(outP, out.count)
}
