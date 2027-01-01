//go:build cgo

package shtcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_sht_capi.a -ldl -lpthread -lm
#include "ricemath_sht.h"
*/
import "C"

import (
	"fmt"
	"math"
	"unsafe"

	sht "ricemath.com/sht"
)

// InternalError means that the C library reported status 5, an internal failure or a caught
// panic. The pure Go package has no such error.
type InternalError struct {
	// Name is the argument name of the error record.
	Name string
	// Reason is the reason text of the error record.
	Reason string
}

// Error gives the name and the reason of the error record.
func (e *InternalError) Error() string { return "internal error: " + e.Name + ": " + e.Reason }

// text reads a zero-terminated field of the error record.
func text(field []C.uint8_t) string {
	b := make([]byte, 0, len(field))
	for _, c := range field {
		if c == 0 {
			break
		}
		b = append(b, byte(c))
	}
	return string(b)
}

// check maps a status of the C library to the error of package sht. The error record gives the
// name and the reason. A length error reads both sizes from the reason text.
func check(status C.int32_t, detail *C.rm_sht_detail) error {
	if status == C.RM_SHT_OK {
		return nil
	}
	name, reason := text(detail.argument[:]), text(detail.reason[:])
	switch status {
	case C.RM_SHT_INVALID, C.RM_SHT_NULL:
		return &sht.InvalidInputError{Name: name, Reason: reason}
	case C.RM_SHT_LENGTH:
		return lengthError(name, reason)
	case C.RM_SHT_OVERFLOW:
		return &sht.OverflowError{Function: name}
	case C.RM_SHT_INTERNAL:
		return &InternalError{Name: name, Reason: reason}
	}
	return fmt.Errorf("shtcgo: unknown status %d", int32(status))
}

// lengthError reads the C length record without changing its ABI layout.
func lengthError(name, reason string) error {
	var found, expected int
	if _, err := fmt.Sscanf(reason, "length %d, expected %d", &found, &expected); err != nil {
		return &InternalError{Name: name, Reason: reason}
	}
	return &sht.LengthError{Name: name, Expected: expected, Found: found}
}

// first gives the address of the first element, or nil for an empty slice.
func first[E any](s []E) *E {
	if len(s) == 0 {
		return nil
	}
	return &s[0]
}

// size converts a Go int to a C size_t. A negative value becomes the largest size_t, which the C
// library rejects.
func size(i int) C.size_t {
	if i < 0 {
		return C.size_t(math.MaxUint)
	}
	return C.size_t(i)
}

// cGrid converts a grid of package sht.
func cGrid(g sht.Grid) C.rm_sht_grid {
	return C.rm_sht_grid{kind: C.int32_t(g.Rings.Kind), count: size(g.Rings.Count), longitudes: size(g.Longitudes)}
}

// sizeOut makes a size output buffer of length one.
func sizeOut(p *C.size_t) C.rm_sht_output_size { return C.rm_sht_output_size{ptr: p, len: 1} }

// The helpers below make the buffer structs of the C library from Go slices. The pointer of an
// empty slice is nil, which the C library accepts for length 0. Complex and variance structs of
// package sht have the layout of the C structs.

func rIn(s []float64) C.rm_sht_input_real {
	return C.rm_sht_input_real{ptr: (*C.double)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func rOut(s []float64) C.rm_sht_output_real {
	return C.rm_sht_output_real{ptr: (*C.double)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func cIn(s []sht.Complex[float64]) C.rm_sht_input_complex {
	return C.rm_sht_input_complex{ptr: (*C.rm_sht_complex)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func cOut(s []sht.Complex[float64]) C.rm_sht_output_complex {
	return C.rm_sht_output_complex{ptr: (*C.rm_sht_complex)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func vOut(s []sht.ComplexVariance[float64]) C.rm_sht_output_complexvariance {
	return C.rm_sht_output_complexvariance{ptr: (*C.rm_sht_complexvariance)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func pOut(s []sht.Polar[float64]) C.rm_sht_output_polar {
	return C.rm_sht_output_polar{ptr: (*C.rm_sht_polar_result)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func rIn32(s []float32) C.rm_sht_input_real_f32 {
	return C.rm_sht_input_real_f32{ptr: (*C.float)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func rOut32(s []float32) C.rm_sht_output_real_f32 {
	return C.rm_sht_output_real_f32{ptr: (*C.float)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func cIn32(s []sht.Complex[float32]) C.rm_sht_input_complex_f32 {
	return C.rm_sht_input_complex_f32{ptr: (*C.rm_sht_complex_f32)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func cOut32(s []sht.Complex[float32]) C.rm_sht_output_complex_f32 {
	return C.rm_sht_output_complex_f32{ptr: (*C.rm_sht_complex_f32)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func vOut32(s []sht.ComplexVariance[float32]) C.rm_sht_output_complexvariance_f32 {
	return C.rm_sht_output_complexvariance_f32{ptr: (*C.rm_sht_complexvariance_f32)(unsafe.Pointer(first(s))), len: size(len(s))}
}

func pOut32(s []sht.Polar[float32]) C.rm_sht_output_polar_f32 {
	return C.rm_sht_output_polar_f32{ptr: (*C.rm_sht_polar_result_f32)(unsafe.Pointer(first(s))), len: size(len(s))}
}

// GaussLegendreRings is the Rust function gauss_legendre_rings with float64 values.
func GaussLegendreRings(cosines []float64, weights []float64) error {
	args := C.rm_sht_gauss_legendre_rings_args{
		cosines: rOut(cosines),
		weights: rOut(weights),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_gauss_legendre_rings(args, &detail)
	return check(status, &detail)
}

// LegendreColumn is the Rust function legendre_column with float64 values.
func LegendreColumn(m int, cosine float64, out []float64) error {
	args := C.rm_sht_legendre_column_args{
		m:      size(m),
		cosine: C.double(cosine),
		out:    rOut(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_legendre_column(args, &detail)
	return check(status, &detail)
}

// LegendreValue is the Rust function legendre_value with float64 values.
func LegendreValue(m int, degree int, x float64) (float64, error) {
	var res [1]float64
	args := C.rm_sht_legendre_value_args{
		m:      size(m),
		degree: size(degree),
		x:      C.double(x),
		out:    rOut(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_legendre_value(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return res[0], nil
}

// RingWeights is the Rust function ring_weights with float64 values.
func RingWeights(rings sht.Rings, cosines []float64, weights []float64) error {
	args := C.rm_sht_ring_weights_args{
		rings:   cGrid(sht.Grid{Rings: rings}),
		cosines: rOut(cosines),
		weights: rOut(weights),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_ring_weights(args, &detail)
	return check(status, &detail)
}

// CoefficientIndex is the Rust function coefficient_index with float64 values.
func CoefficientIndex(top int, l int, m int) (int, error) {
	var res C.size_t
	args := C.rm_sht_coefficient_index_args{
		top: size(top),
		l:   size(l),
		m:   size(m),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_coefficient_index(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// SynthesisAt is the Rust function synthesis_at with float64 values.
func SynthesisAt(coefficients []sht.Complex[float64], top int, longitude float64, cosine float64) (float64, error) {
	var res [1]float64
	args := C.rm_sht_synthesis_at_args{
		coefficients: cIn(coefficients),
		top:          size(top),
		longitude:    C.double(longitude),
		cosine:       C.double(cosine),
		out:          rOut(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_synthesis_at(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return res[0], nil
}

// Synthesis is the Rust function synthesis with float64 values.
func Synthesis(coefficients []sht.Complex[float64], top int, grid sht.Grid, mapValue []float64, scratch []float64) error {
	args := C.rm_sht_synthesis_args{
		coefficients: cIn(coefficients),
		top:          size(top),
		grid:         cGrid(grid),
		_map:         rOut(mapValue),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_synthesis(args, &detail)
	return check(status, &detail)
}

// Analysis is the Rust function analysis with float64 values.
func Analysis(mapValue []float64, grid sht.Grid, top int, coefficients []sht.Complex[float64], scratch []float64) error {
	args := C.rm_sht_analysis_args{
		_map:         rIn(mapValue),
		grid:         cGrid(grid),
		top:          size(top),
		coefficients: cOut(coefficients),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_analysis(args, &detail)
	return check(status, &detail)
}

// SynthesisU is the Rust function synthesis_u with float64 values.
func SynthesisU(coefficients []sht.Complex[float64], stdDev []float64, top int, grid sht.Grid, mapValue []float64, uncertainty []float64, scratch []float64) error {
	args := C.rm_sht_synthesis_u_args{
		coefficients: cIn(coefficients),
		std_dev:      rIn(stdDev),
		top:          size(top),
		grid:         cGrid(grid),
		_map:         rOut(mapValue),
		uncertainty:  rOut(uncertainty),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_synthesis_u(args, &detail)
	return check(status, &detail)
}

// AnalysisU is the Rust function analysis_u with float64 values.
func AnalysisU(mapValue []float64, stdDev []float64, grid sht.Grid, top int, coefficients []sht.Complex[float64], variance []sht.ComplexVariance[float64], scratch []float64) error {
	args := C.rm_sht_analysis_u_args{
		_map:         rIn(mapValue),
		std_dev:      rIn(stdDev),
		grid:         cGrid(grid),
		top:          size(top),
		coefficients: cOut(coefficients),
		variance:     vOut(variance),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_analysis_u(args, &detail)
	return check(status, &detail)
}

// WignerD is the Rust function wigner_d with float64 values.
func WignerD(l int, beta float64, out []float64) error {
	args := C.rm_sht_wigner_d_args{
		l:    size(l),
		beta: C.double(beta),
		out:  rOut(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_wigner_d(args, &detail)
	return check(status, &detail)
}

// Rotate is the Rust function rotate with float64 values.
func Rotate(coefficients []sht.Complex[float64], top int, alpha float64, beta float64, gamma float64, scratch []float64) error {
	args := C.rm_sht_rotate_args{
		coefficients: cOut(coefficients),
		top:          size(top),
		alpha:        C.double(alpha),
		beta:         C.double(beta),
		gamma:        C.double(gamma),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_rotate(args, &detail)
	return check(status, &detail)
}

// RotateU is the Rust function rotate_u with float64 values.
func RotateU(coefficients []sht.Complex[float64], stdDev []float64, top int, alpha float64, beta float64, gamma float64, uncertainty []sht.ComplexVariance[float64], scratch []float64) error {
	args := C.rm_sht_rotate_u_args{
		coefficients: cOut(coefficients),
		std_dev:      rIn(stdDev),
		top:          size(top),
		alpha:        C.double(alpha),
		beta:         C.double(beta),
		gamma:        C.double(gamma),
		uncertainty:  vOut(uncertainty),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_rotate_u(args, &detail)
	return check(status, &detail)
}

// PowerSpectrum is the Rust function power_spectrum with float64 values.
func PowerSpectrum(coefficients []sht.Complex[float64], top int, out []float64) error {
	args := C.rm_sht_power_spectrum_args{
		coefficients: cIn(coefficients),
		top:          size(top),
		out:          rOut(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_power_spectrum(args, &detail)
	return check(status, &detail)
}

// PowerSpectrumU is the Rust function power_spectrum_u with float64 values.
func PowerSpectrumU(coefficients []sht.Complex[float64], stdDev []float64, top int, out []float64, uncertainty []float64, noiseBias []float64) error {
	args := C.rm_sht_power_spectrum_u_args{
		coefficients: cIn(coefficients),
		std_dev:      rIn(stdDev),
		top:          size(top),
		out:          rOut(out),
		uncertainty:  rOut(uncertainty),
		noise_bias:   rOut(noiseBias),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_power_spectrum_u(args, &detail)
	return check(status, &detail)
}

// SpinColumn is the Rust function spin_column with float64 values.
func SpinColumn(spin int32, m int32, theta float64, out []float64) error {
	args := C.rm_sht_spin_column_args{
		spin:  C.int32_t(spin),
		m:     C.int32_t(m),
		theta: C.double(theta),
		out:   rOut(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_column(args, &detail)
	return check(status, &detail)
}

// SpinValue is the Rust function spin_value with float64 values.
func SpinValue(spin int32, m int32, degree int, theta float64) (float64, error) {
	var res [1]float64
	args := C.rm_sht_spin_value_args{
		spin:   C.int32_t(spin),
		m:      C.int32_t(m),
		degree: size(degree),
		theta:  C.double(theta),
		out:    rOut(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_value(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return res[0], nil
}

// EqualAreaRings is the Rust function equal_area_rings with float64 values.
func EqualAreaRings(nSide int, out []float64) error {
	args := C.rm_sht_equal_area_rings_args{
		n_side: size(nSide),
		out:    rOut(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_equal_area_rings(args, &detail)
	return check(status, &detail)
}

// SpinScratchLen is the Rust function spin_scratch_len with float64 values.
func SpinScratchLen(top int) int {
	var res C.size_t
	args := C.rm_sht_spin_scratch_len_args{
		top: size(top),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_scratch_len(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}

// EqualAreaPixels is the Rust function equal_area_pixels with float64 values.
func EqualAreaPixels(nSide int) (int, error) {
	var res C.size_t
	args := C.rm_sht_equal_area_pixels_args{
		n_side: size(nSide),
		out:    sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_equal_area_pixels(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// SpinCoefficientIndex is the Rust function spin_coefficient_index with float64 values.
func SpinCoefficientIndex(top int, l int, m int32) (int, error) {
	var res C.size_t
	args := C.rm_sht_spin_coefficient_index_args{
		top: size(top),
		l:   size(l),
		m:   C.int32_t(m),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_coefficient_index(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// SpinSynthesis is the Rust function spin_synthesis with float64 values.
func SpinSynthesis(spin int32, coefficients []sht.Complex[float64], top int, nSide int, mapValue []sht.Complex[float64], scratch []float64) error {
	args := C.rm_sht_spin_synthesis_args{
		spin:         C.int32_t(spin),
		coefficients: cIn(coefficients),
		top:          size(top),
		n_side:       size(nSide),
		_map:         cOut(mapValue),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_synthesis(args, &detail)
	return check(status, &detail)
}

// SpinAnalysis is the Rust function spin_analysis with float64 values.
func SpinAnalysis(spin int32, mapValue []sht.Complex[float64], nSide int, top int, coefficients []sht.Complex[float64], scratch []float64) error {
	args := C.rm_sht_spin_analysis_args{
		spin:         C.int32_t(spin),
		_map:         cIn(mapValue),
		n_side:       size(nSide),
		top:          size(top),
		coefficients: cOut(coefficients),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_analysis(args, &detail)
	return check(status, &detail)
}

// SpinAnalysisRefined is the Rust function spin_analysis_refined with float64 values.
func SpinAnalysisRefined(spin int32, mapValue []sht.Complex[float64], nSide int, top int, iterations int, coefficients []sht.Complex[float64], buffers sht.RefineBuffers[float64]) error {
	args := C.rm_sht_spin_analysis_refined_args{
		spin:         C.int32_t(spin),
		_map:         cIn(mapValue),
		n_side:       size(nSide),
		top:          size(top),
		iterations:   size(max(iterations, 0)),
		coefficients: cOut(coefficients),
		residual:     cOut(buffers.Residual),
		delta:        cOut(buffers.Delta),
		scratch:      rOut(buffers.Scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_analysis_refined(args, &detail)
	return check(status, &detail)
}

// SpinSynthesisU is the Rust function spin_synthesis_u with float64 values.
func SpinSynthesisU(spin int32, coefficients []sht.Complex[float64], stdDev []float64, top int, nSide int, mapValue []sht.Complex[float64], variance []sht.ComplexVariance[float64], scratch []float64) error {
	args := C.rm_sht_spin_synthesis_u_args{
		spin:         C.int32_t(spin),
		coefficients: cIn(coefficients),
		std_dev:      rIn(stdDev),
		top:          size(top),
		n_side:       size(nSide),
		_map:         cOut(mapValue),
		variance:     vOut(variance),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_synthesis_u(args, &detail)
	return check(status, &detail)
}

// SpinAnalysisU is the Rust function spin_analysis_u with float64 values.
func SpinAnalysisU(spin int32, mapValue []sht.Complex[float64], stdDev []float64, nSide int, top int, coefficients []sht.Complex[float64], variance []sht.ComplexVariance[float64], scratch []float64) error {
	args := C.rm_sht_spin_analysis_u_args{
		spin:         C.int32_t(spin),
		_map:         cIn(mapValue),
		std_dev:      rIn(stdDev),
		n_side:       size(nSide),
		top:          size(top),
		coefficients: cOut(coefficients),
		variance:     vOut(variance),
		scratch:      rOut(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_analysis_u(args, &detail)
	return check(status, &detail)
}

// NewPolar is the Rust function polar with float64 values.
func NewPolar(value sht.Complex[float64], variance sht.ComplexVariance[float64]) (sht.Polar[float64], error) {
	var res [1]sht.Polar[float64]
	args := C.rm_sht_polar_args{
		value:    C.rm_sht_complex{re: C.double(value.Re), im: C.double(value.Im)},
		variance: C.rm_sht_complexvariance{re: C.double(variance.Re), im: C.double(variance.Im), covariance: C.double(variance.Covariance)},
		out:      pOut(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_polar(args, &detail)
	if err := check(status, &detail); err != nil {
		return sht.Polar[float64]{}, err
	}
	return res[0], nil
}

// GridScratchLen is the Rust function grid_scratch_len, the method Grid::scratch_len with float64 values.
func GridScratchLen(grid sht.Grid, top int) (int, error) {
	var res C.size_t
	args := C.rm_sht_grid_scratch_len_args{
		grid: cGrid(grid),
		top:  size(top),
		out:  sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_grid_scratch_len(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// GaussLegendreRingsF32 is the Rust function gauss_legendre_rings with float32 values.
func GaussLegendreRingsF32(cosines []float32, weights []float32) error {
	args := C.rm_sht_gauss_legendre_rings_f32_args{
		cosines: rOut32(cosines),
		weights: rOut32(weights),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_gauss_legendre_rings_f32(args, &detail)
	return check(status, &detail)
}

// LegendreColumnF32 is the Rust function legendre_column with float32 values.
func LegendreColumnF32(m int, cosine float32, out []float32) error {
	args := C.rm_sht_legendre_column_f32_args{
		m:      size(m),
		cosine: C.float(cosine),
		out:    rOut32(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_legendre_column_f32(args, &detail)
	return check(status, &detail)
}

// LegendreValueF32 is the Rust function legendre_value with float32 values.
func LegendreValueF32(m int, degree int, x float32) (float32, error) {
	var res [1]float32
	args := C.rm_sht_legendre_value_f32_args{
		m:      size(m),
		degree: size(degree),
		x:      C.float(x),
		out:    rOut32(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_legendre_value_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return res[0], nil
}

// RingWeightsF32 is the Rust function ring_weights with float32 values.
func RingWeightsF32(rings sht.Rings, cosines []float32, weights []float32) error {
	args := C.rm_sht_ring_weights_f32_args{
		rings:   cGrid(sht.Grid{Rings: rings}),
		cosines: rOut32(cosines),
		weights: rOut32(weights),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_ring_weights_f32(args, &detail)
	return check(status, &detail)
}

// CoefficientIndexF32 is the Rust function coefficient_index with float32 values.
func CoefficientIndexF32(top int, l int, m int) (int, error) {
	var res C.size_t
	args := C.rm_sht_coefficient_index_f32_args{
		top: size(top),
		l:   size(l),
		m:   size(m),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_coefficient_index_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// SynthesisAtF32 is the Rust function synthesis_at with float32 values.
func SynthesisAtF32(coefficients []sht.Complex[float32], top int, longitude float32, cosine float32) (float32, error) {
	var res [1]float32
	args := C.rm_sht_synthesis_at_f32_args{
		coefficients: cIn32(coefficients),
		top:          size(top),
		longitude:    C.float(longitude),
		cosine:       C.float(cosine),
		out:          rOut32(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_synthesis_at_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return res[0], nil
}

// SynthesisF32 is the Rust function synthesis with float32 values.
func SynthesisF32(coefficients []sht.Complex[float32], top int, grid sht.Grid, mapValue []float32, scratch []float32) error {
	args := C.rm_sht_synthesis_f32_args{
		coefficients: cIn32(coefficients),
		top:          size(top),
		grid:         cGrid(grid),
		_map:         rOut32(mapValue),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_synthesis_f32(args, &detail)
	return check(status, &detail)
}

// AnalysisF32 is the Rust function analysis with float32 values.
func AnalysisF32(mapValue []float32, grid sht.Grid, top int, coefficients []sht.Complex[float32], scratch []float32) error {
	args := C.rm_sht_analysis_f32_args{
		_map:         rIn32(mapValue),
		grid:         cGrid(grid),
		top:          size(top),
		coefficients: cOut32(coefficients),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_analysis_f32(args, &detail)
	return check(status, &detail)
}

// SynthesisUF32 is the Rust function synthesis_u with float32 values.
func SynthesisUF32(coefficients []sht.Complex[float32], stdDev []float32, top int, grid sht.Grid, mapValue []float32, uncertainty []float32, scratch []float32) error {
	args := C.rm_sht_synthesis_u_f32_args{
		coefficients: cIn32(coefficients),
		std_dev:      rIn32(stdDev),
		top:          size(top),
		grid:         cGrid(grid),
		_map:         rOut32(mapValue),
		uncertainty:  rOut32(uncertainty),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_synthesis_u_f32(args, &detail)
	return check(status, &detail)
}

// AnalysisUF32 is the Rust function analysis_u with float32 values.
func AnalysisUF32(mapValue []float32, stdDev []float32, grid sht.Grid, top int, coefficients []sht.Complex[float32], variance []sht.ComplexVariance[float32], scratch []float32) error {
	args := C.rm_sht_analysis_u_f32_args{
		_map:         rIn32(mapValue),
		std_dev:      rIn32(stdDev),
		grid:         cGrid(grid),
		top:          size(top),
		coefficients: cOut32(coefficients),
		variance:     vOut32(variance),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_analysis_u_f32(args, &detail)
	return check(status, &detail)
}

// WignerDF32 is the Rust function wigner_d with float32 values.
func WignerDF32(l int, beta float32, out []float32) error {
	args := C.rm_sht_wigner_d_f32_args{
		l:    size(l),
		beta: C.float(beta),
		out:  rOut32(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_wigner_d_f32(args, &detail)
	return check(status, &detail)
}

// RotateF32 is the Rust function rotate with float32 values.
func RotateF32(coefficients []sht.Complex[float32], top int, alpha float32, beta float32, gamma float32, scratch []float32) error {
	args := C.rm_sht_rotate_f32_args{
		coefficients: cOut32(coefficients),
		top:          size(top),
		alpha:        C.float(alpha),
		beta:         C.float(beta),
		gamma:        C.float(gamma),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_rotate_f32(args, &detail)
	return check(status, &detail)
}

// RotateUF32 is the Rust function rotate_u with float32 values.
func RotateUF32(coefficients []sht.Complex[float32], stdDev []float32, top int, alpha float32, beta float32, gamma float32, uncertainty []sht.ComplexVariance[float32], scratch []float32) error {
	args := C.rm_sht_rotate_u_f32_args{
		coefficients: cOut32(coefficients),
		std_dev:      rIn32(stdDev),
		top:          size(top),
		alpha:        C.float(alpha),
		beta:         C.float(beta),
		gamma:        C.float(gamma),
		uncertainty:  vOut32(uncertainty),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_rotate_u_f32(args, &detail)
	return check(status, &detail)
}

// PowerSpectrumF32 is the Rust function power_spectrum with float32 values.
func PowerSpectrumF32(coefficients []sht.Complex[float32], top int, out []float32) error {
	args := C.rm_sht_power_spectrum_f32_args{
		coefficients: cIn32(coefficients),
		top:          size(top),
		out:          rOut32(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_power_spectrum_f32(args, &detail)
	return check(status, &detail)
}

// PowerSpectrumUF32 is the Rust function power_spectrum_u with float32 values.
func PowerSpectrumUF32(coefficients []sht.Complex[float32], stdDev []float32, top int, out []float32, uncertainty []float32, noiseBias []float32) error {
	args := C.rm_sht_power_spectrum_u_f32_args{
		coefficients: cIn32(coefficients),
		std_dev:      rIn32(stdDev),
		top:          size(top),
		out:          rOut32(out),
		uncertainty:  rOut32(uncertainty),
		noise_bias:   rOut32(noiseBias),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_power_spectrum_u_f32(args, &detail)
	return check(status, &detail)
}

// SpinColumnF32 is the Rust function spin_column with float32 values.
func SpinColumnF32(spin int32, m int32, theta float32, out []float32) error {
	args := C.rm_sht_spin_column_f32_args{
		spin:  C.int32_t(spin),
		m:     C.int32_t(m),
		theta: C.float(theta),
		out:   rOut32(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_column_f32(args, &detail)
	return check(status, &detail)
}

// SpinValueF32 is the Rust function spin_value with float32 values.
func SpinValueF32(spin int32, m int32, degree int, theta float32) (float32, error) {
	var res [1]float32
	args := C.rm_sht_spin_value_f32_args{
		spin:   C.int32_t(spin),
		m:      C.int32_t(m),
		degree: size(degree),
		theta:  C.float(theta),
		out:    rOut32(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_value_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return res[0], nil
}

// EqualAreaRingsF32 is the Rust function equal_area_rings with float32 values.
func EqualAreaRingsF32(nSide int, out []float32) error {
	args := C.rm_sht_equal_area_rings_f32_args{
		n_side: size(nSide),
		out:    rOut32(out),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_equal_area_rings_f32(args, &detail)
	return check(status, &detail)
}

// SpinScratchLenF32 is the Rust function spin_scratch_len with float32 values.
func SpinScratchLenF32(top int) int {
	var res C.size_t
	args := C.rm_sht_spin_scratch_len_f32_args{
		top: size(top),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_scratch_len_f32(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}

// EqualAreaPixelsF32 is the Rust function equal_area_pixels with float32 values.
func EqualAreaPixelsF32(nSide int) (int, error) {
	var res C.size_t
	args := C.rm_sht_equal_area_pixels_f32_args{
		n_side: size(nSide),
		out:    sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_equal_area_pixels_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// SpinCoefficientIndexF32 is the Rust function spin_coefficient_index with float32 values.
func SpinCoefficientIndexF32(top int, l int, m int32) (int, error) {
	var res C.size_t
	args := C.rm_sht_spin_coefficient_index_f32_args{
		top: size(top),
		l:   size(l),
		m:   C.int32_t(m),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_coefficient_index_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// SpinSynthesisF32 is the Rust function spin_synthesis with float32 values.
func SpinSynthesisF32(spin int32, coefficients []sht.Complex[float32], top int, nSide int, mapValue []sht.Complex[float32], scratch []float32) error {
	args := C.rm_sht_spin_synthesis_f32_args{
		spin:         C.int32_t(spin),
		coefficients: cIn32(coefficients),
		top:          size(top),
		n_side:       size(nSide),
		_map:         cOut32(mapValue),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_synthesis_f32(args, &detail)
	return check(status, &detail)
}

// SpinAnalysisF32 is the Rust function spin_analysis with float32 values.
func SpinAnalysisF32(spin int32, mapValue []sht.Complex[float32], nSide int, top int, coefficients []sht.Complex[float32], scratch []float32) error {
	args := C.rm_sht_spin_analysis_f32_args{
		spin:         C.int32_t(spin),
		_map:         cIn32(mapValue),
		n_side:       size(nSide),
		top:          size(top),
		coefficients: cOut32(coefficients),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_analysis_f32(args, &detail)
	return check(status, &detail)
}

// SpinAnalysisRefinedF32 is the Rust function spin_analysis_refined with float32 values.
func SpinAnalysisRefinedF32(spin int32, mapValue []sht.Complex[float32], nSide int, top int, iterations int, coefficients []sht.Complex[float32], buffers sht.RefineBuffers[float32]) error {
	args := C.rm_sht_spin_analysis_refined_f32_args{
		spin:         C.int32_t(spin),
		_map:         cIn32(mapValue),
		n_side:       size(nSide),
		top:          size(top),
		iterations:   size(max(iterations, 0)),
		coefficients: cOut32(coefficients),
		residual:     cOut32(buffers.Residual),
		delta:        cOut32(buffers.Delta),
		scratch:      rOut32(buffers.Scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_analysis_refined_f32(args, &detail)
	return check(status, &detail)
}

// SpinSynthesisUF32 is the Rust function spin_synthesis_u with float32 values.
func SpinSynthesisUF32(spin int32, coefficients []sht.Complex[float32], stdDev []float32, top int, nSide int, mapValue []sht.Complex[float32], variance []sht.ComplexVariance[float32], scratch []float32) error {
	args := C.rm_sht_spin_synthesis_u_f32_args{
		spin:         C.int32_t(spin),
		coefficients: cIn32(coefficients),
		std_dev:      rIn32(stdDev),
		top:          size(top),
		n_side:       size(nSide),
		_map:         cOut32(mapValue),
		variance:     vOut32(variance),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_synthesis_u_f32(args, &detail)
	return check(status, &detail)
}

// SpinAnalysisUF32 is the Rust function spin_analysis_u with float32 values.
func SpinAnalysisUF32(spin int32, mapValue []sht.Complex[float32], stdDev []float32, nSide int, top int, coefficients []sht.Complex[float32], variance []sht.ComplexVariance[float32], scratch []float32) error {
	args := C.rm_sht_spin_analysis_u_f32_args{
		spin:         C.int32_t(spin),
		_map:         cIn32(mapValue),
		std_dev:      rIn32(stdDev),
		n_side:       size(nSide),
		top:          size(top),
		coefficients: cOut32(coefficients),
		variance:     vOut32(variance),
		scratch:      rOut32(scratch),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_spin_analysis_u_f32(args, &detail)
	return check(status, &detail)
}

// NewPolarF32 is the Rust function polar with float32 values.
func NewPolarF32(value sht.Complex[float32], variance sht.ComplexVariance[float32]) (sht.Polar[float32], error) {
	var res [1]sht.Polar[float32]
	args := C.rm_sht_polar_f32_args{
		value:    C.rm_sht_complex_f32{re: C.float(value.Re), im: C.float(value.Im)},
		variance: C.rm_sht_complexvariance_f32{re: C.float(variance.Re), im: C.float(variance.Im), covariance: C.float(variance.Covariance)},
		out:      pOut32(res[:]),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_polar_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return sht.Polar[float32]{}, err
	}
	return res[0], nil
}

// GridScratchLenF32 is the Rust function grid_scratch_len, the method Grid::scratch_len with float32 values.
func GridScratchLenF32(grid sht.Grid, top int) (int, error) {
	var res C.size_t
	args := C.rm_sht_grid_scratch_len_f32_args{
		grid: cGrid(grid),
		top:  size(top),
		out:  sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_grid_scratch_len_f32(args, &detail)
	if err := check(status, &detail); err != nil {
		return 0, err
	}
	return int(res), nil
}

// VectorWorkLen is the Rust function vector_work_len with float64 values. It gives -1 when the C library reports an error.
func VectorWorkLen(top int, nSide int) int {
	var res C.size_t
	args := C.rm_sht_vector_work_len_args{
		top:    size(top),
		n_side: size(nSide),
		out:    sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_vector_work_len(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}

// DecoupleWorkLen is the Rust function decouple_work_len with float64 values. It gives -1 when the C library reports an error.
func DecoupleWorkLen(n int) int {
	var res C.size_t
	args := C.rm_sht_decouple_work_len_args{
		n:   size(n),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_decouple_work_len(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}

// ApodisedCapWorkLen is the Rust function apodised_cap_work_len with float64 values. It gives -1 when the C library reports an error.
func ApodisedCapWorkLen(top int) int {
	var res C.size_t
	args := C.rm_sht_apodised_cap_work_len_args{
		top: size(top),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_apodised_cap_work_len(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}

// VectorWorkLenF32 is the Rust function vector_work_len with float32 values. It gives -1 when the C library reports an error.
func VectorWorkLenF32(top int, nSide int) int {
	var res C.size_t
	args := C.rm_sht_vector_work_len_f32_args{
		top:    size(top),
		n_side: size(nSide),
		out:    sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_vector_work_len_f32(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}

// DecoupleWorkLenF32 is the Rust function decouple_work_len with float32 values. It gives -1 when the C library reports an error.
func DecoupleWorkLenF32(n int) int {
	var res C.size_t
	args := C.rm_sht_decouple_work_len_f32_args{
		n:   size(n),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_decouple_work_len_f32(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}

// ApodisedCapWorkLenF32 is the Rust function apodised_cap_work_len with float32 values. It gives -1 when the C library reports an error.
func ApodisedCapWorkLenF32(top int) int {
	var res C.size_t
	args := C.rm_sht_apodised_cap_work_len_f32_args{
		top: size(top),
		out: sizeOut(&res),
	}
	var detail C.rm_sht_detail
	status := C.rm_sht_apodised_cap_work_len_f32(args, &detail)
	if check(status, &detail) != nil {
		return -1
	}
	return int(res)
}
