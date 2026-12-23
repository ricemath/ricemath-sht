package sht

import "math"

// The spin-weighted function is (-1)^s sqrt((2l+1)/(4 pi)) d^l_(m,-s)(theta) e^(i m phi). The grid
// has 4 nSide - 1 rings and 12 nSide^2 pixels of equal area (Gorski et al. 2005). A map holds the
// pixels ring by ring from the north, and each ring from its first longitude eastward. The
// computation is in float64 for both types (src/spin.rs).

const (
	spinLimit  = 4096
	spinStep   = 1e100
	spinStepLn = 230.2585092994046
	fourPi     = 4.0 * math.Pi
)

func spinInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func checkSpin(spin int32) error {
	if spin < -2 || spin > 2 {
		return spinInvalid("spin", "must be from -2 to 2")
	}
	return nil
}

// lengthAtLeast gives a LengthError when found is below expected.
func lengthAtLeast(name string, found, expected int) error {
	if found < expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

// lengthExact gives a LengthError when found is not expected.
func lengthExact(name string, found, expected int) error {
	if found != expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

// toInt32 gives i limited to the range of int32.
func toInt32(i int) int32 { return int32(min(max(i, math.MinInt32), math.MaxInt32)) }

func absInt32(m int32) int { return int(math.Abs(float64(m))) }

func firstDegree(spin, m int32) int { return max(absInt32(m), absInt32(spin)) }

func logFactorial(n int32) float64 {
	v, _ := math.Lgamma(float64(n) + 1)
	return v
}

// walkStart gives the log scale and the start value of the recurrence.
func walkStart(spin, m int32, c, s float64) (scale, cur float64) {
	a, b := m, -spin
	l0 := toInt32(firstDegree(spin, m))
	s0 := max(b-a, 0)
	p := 2*l0 + b - a - 2*s0
	q := a - b + 2*s0
	scale = 0.5*(logFactorial(l0+a)+logFactorial(l0-a)+logFactorial(l0+b)+logFactorial(l0-b)) -
		logFactorial(l0+b-s0) - logFactorial(s0) - logFactorial(a-b+s0) - logFactorial(l0-a-s0)
	cur = 1.0
	if ((a-b+s0)%2+2)%2 == 1 {
		cur = -1.0
	}
	for _, t := range []struct {
		e int32
		x float64
	}{{p, c}, {q, s}} {
		if t.e <= 0 {
			continue
		}
		if t.x == 0 {
			cur = 0
			continue
		}
		scale += float64(t.e) * math.Log(math.Abs(t.x))
		if t.x < 0 && t.e%2 == 1 {
			cur = -cur
		}
	}
	return scale, cur
}

// walkNext gives the next value of the three-term recurrence in degree.
func walkNext(fl, fa, fb, cosb, cur, prev float64) float64 {
	f1 := fl + 1
	up := fl * math.Sqrt(math.Max(float64(f1*f1)-float64(fa*fa), 0)) *
		math.Sqrt(math.Max(float64(f1*f1)-float64(fb*fb), 0))
	down := f1 * math.Sqrt(math.Max(float64(fl*fl)-float64(fa*fa), 0)) *
		math.Sqrt(math.Max(float64(fl*fl)-float64(fb*fb), 0))
	lead := float64((2*fl+1)*(float64(fl*(fl+1)*cosb)-float64(fa*fb))) * cur
	return (lead - float64(down*prev)) / up
}

// walk visits count degrees of the spin function from degree max(|m|, |spin|), without the phase.
// The recurrence runs on a scaled value, so a start below the range of float64 is exact.
func walk(spin, m int32, theta float64, count int, visit func(i int, v float64)) {
	s, c := math.Sincos(0.5 * theta)
	cosb := math.Cos(theta)
	scale, cur := walkStart(spin, m, c, s)
	sign := 1.0
	if ((spin%2)+2)%2 == 1 {
		sign = -1.0
	}
	fa, fb := float64(m), float64(-spin)
	l0 := firstDegree(spin, m)
	prev := 0.0
	for i := range count {
		l := l0 + i
		fl := float64(l)
		visit(i, sign*math.Sqrt((2*fl+1)/fourPi)*cur*math.Exp(scale))
		var next float64
		if l == 0 {
			next = cosb * cur
		} else {
			next = walkNext(fl, fa, fb, cosb, cur, prev)
		}
		prev, cur = cur, next
		if math.Abs(cur) > spinStep {
			cur /= spinStep
			prev /= spinStep
			scale += spinStepLn
		}
	}
}

func checkPoint(spin, m int32, theta float64) error {
	if err := checkSpin(spin); err != nil {
		return err
	}
	if absInt32(m) > spinLimit {
		return spinInvalid("m", "exceeds supported degree")
	}
	if math.IsInf(theta, 0) || math.IsNaN(theta) {
		return spinInvalid("theta", "must be finite")
	}
	return nil
}

// SpinColumn is the Rust function spin_column. It writes the spin-weighted function of order m for
// the degrees from max(|m|, |spin|), without the factor e^(i m phi): out[i] is the value for
// degree max(|m|, |spin|) + i. The recurrence in degree is scaled, so large orders do not
// underflow. The angle theta is in radians, spin is from -2 to 2, the degree limit is 4096; the
// values are unitless.
//
// It returns an InvalidInputError that names "spin", "m" or "theta"; a LengthError that names
// "out" when out is empty; and an InvalidInputError that names "out" when out reaches a degree
// above 4096. out is unchanged on an error.
func SpinColumn[T Float](spin int32, m int32, theta T, out []T) error {
	if err := checkPoint(spin, m, float64(theta)); err != nil {
		return err
	}
	if err := lengthAtLeast("out", len(out), 1); err != nil {
		return err
	}
	if firstDegree(spin, m)+len(out) > spinLimit+1 {
		return spinInvalid("out", "reaches a degree above 4096")
	}
	walk(spin, m, float64(theta), len(out), func(i int, v float64) { out[i] = T(v) })
	return nil
}

// SpinValue is the Rust function spin_value. It gives the value of the spin-weighted function of
// order m and degree degree at theta, without the factor e^(i m phi). It is the last item of
// SpinColumn for the same arguments. The angle is in radians; the value is unitless.
//
// It returns an InvalidInputError that names "spin", "m", "theta", or "degree" when degree is
// below max(|m|, |spin|) or above 4096.
func SpinValue[T Float](spin int32, m int32, degree int, theta T) (T, error) {
	if err := checkPoint(spin, m, float64(theta)); err != nil {
		return 0, err
	}
	l0 := firstDegree(spin, m)
	if degree < l0 || degree > spinLimit {
		return 0, spinInvalid("degree", "must be from max(|m|, |spin|) to 4096")
	}
	last := 0.0
	walk(spin, m, float64(theta), degree-l0+1, func(_ int, v float64) { last = v })
	return T(last), nil
}

// ringInfo is one ring: the cosine of the colatitude, the pixel count and the first longitude.
type ringInfo struct {
	z     float64
	count int
	phi0  float64
}

// ring gives ring i (from 1) of the grid with nSide.
func ring(n, i int) ringInfo {
	near := min(i, 4*n-i)
	var z, shift float64
	var count int
	if near < n {
		z = float64(3*n*n-near*near) / float64(3*n*n)
		count, shift = 4*near, 0.5
	} else {
		z = float64(4*n-2*near) / float64(3*n)
		count = 4 * n
		if (near+1-n)%2 == 1 {
			shift = 0.5
		}
	}
	if near != i {
		z = -z
	}
	return ringInfo{z: z, count: count, phi0: 2 * math.Pi * shift / float64(count)}
}

func checkSide(nSide int) error {
	if nSide == 0 || nSide > spinLimit {
		return spinInvalid("n_side", "must be from 1 to 4096")
	}
	return nil
}

// EqualAreaRings is the Rust function equal_area_rings. It lists the rings of the equal-area
// pixel grid with 12 nSide^2 pixels (Gorski et al. 2005). There are 4 nSide - 1 rings from the
// north. For each ring out holds three values: the cosine of the colatitude of its pixel centres
// (unitless), the number of pixels, and the first longitude in radians.
//
// It returns an InvalidInputError that names "n_side" when it is 0 or above 4096, and a
// LengthError that names "out" when its length is not 3 * (4 * nSide - 1). out is unchanged on an
// error.
func EqualAreaRings[T Float](nSide int, out []T) error {
	if err := checkSide(nSide); err != nil {
		return err
	}
	if err := lengthExact("out", len(out), 3*(4*nSide-1)); err != nil {
		return err
	}
	for k := range 4*nSide - 1 {
		r := ring(nSide, k+1)
		out[3*k], out[3*k+1], out[3*k+2] = T(r.z), T(float64(r.count)), T(r.phi0)
	}
	return nil
}

// SpinScratchLen is the Rust function spin_scratch_len. It gives the scratch length that the spin
// transforms need for degree top: 5 * top + 3. It has no errors.
func SpinScratchLen(top int) int { return 5*top + 3 }

// EqualAreaPixels is the Rust function equal_area_pixels. It gives the number of pixels of the
// grid: 12 nSide^2.
//
// It returns an InvalidInputError that names "n_side" when it is 0 or above 4096.
func EqualAreaPixels(nSide int) (int, error) {
	if err := checkSide(nSide); err != nil {
		return 0, err
	}
	return 12 * nSide * nSide, nil
}

// SpinCoefficientIndex is the Rust function spin_coefficient_index. It gives the index of degree
// l and order m (from -l to l) in the coefficients of a complex field of top degree top: the
// orders go from -top to top and the degrees rise inside an order. The length of the coefficients
// is (top + 1)^2.
//
// It returns an InvalidInputError that names "top" (above 4096), "l" (above top) or "m" (|m|
// above l), in this order.
func SpinCoefficientIndex(top int, l int, m int32) (int, error) {
	if top < 0 || top > spinLimit {
		return 0, spinInvalid("top", "exceeds supported degree")
	}
	j := absInt32(m)
	if l > top {
		return 0, spinInvalid("l", "must not exceed top")
	}
	if j > l {
		return 0, spinInvalid("m", "must not exceed l in absolute value")
	}
	return block(top, m) + l - j, nil
}

func block(top int, m int32) int {
	j := absInt32(m)
	if m < 0 {
		t := top - j
		return t * (t + 1) / 2
	}
	return top*(top+1)/2 + j*(top+1) - j*max(j-1, 0)/2
}

// used gives the number of degrees of order m that a transform of top degree top uses.
func used(spin, m int32, top int) int {
	l0 := firstDegree(spin, m)
	if l0 > top {
		return 0
	}
	return top - l0 + 1
}

func column[T Float](spin, m int32, theta float64, top int, col []T) int {
	n := used(spin, m, top)
	walk(spin, m, theta, n, func(i int, v float64) { col[i] = T(v) })
	return n
}

// start gives the coefficient index of the first used degree of order m.
func start(spin, m int32, top int) int {
	return block(top, m) + firstDegree(spin, m) - absInt32(m)
}

// angle gives the phase m (phi0 + 2 pi j / count) with the multiple of the full turn removed.
func angle(m int32, j, count int, phi0 float64) float64 {
	k := (int64(m) * int64(j)) % int64(count)
	if k < 0 {
		k += int64(count)
	}
	return float64(m)*phi0 + float64(2*math.Pi*float64(k))/float64(count)
}

func checkShape(spin int32, nSide, top, coefficients, mapLen, scratch int) error {
	if err := checkSpin(spin); err != nil {
		return err
	}
	if err := checkSide(nSide); err != nil {
		return err
	}
	if top < 0 || top > spinLimit {
		return spinInvalid("top", "exceeds supported degree")
	}
	if err := lengthExact("coefficients", coefficients, (top+1)*(top+1)); err != nil {
		return err
	}
	if err := lengthExact("map", mapLen, 12*nSide*nSide); err != nil {
		return err
	}
	return lengthAtLeast("scratch", scratch, SpinScratchLen(top))
}

func allFinite[T Float](v []Complex[T], name string) error {
	for _, x := range v {
		if !isFinite(x.Re) || !isFinite(x.Im) {
			return spinInvalid(name, "must be finite")
		}
	}
	return nil
}

func checkDev[T Float](stdDev []T, samples int) error {
	if len(stdDev) != 1 {
		if err := lengthExact("std_dev", len(stdDev), 2*samples); err != nil {
			return err
		}
	}
	for _, x := range stdDev {
		if !isFinite(x) || x < 0 {
			return spinInvalid("std_dev", "must be finite and nonnegative")
		}
	}
	return nil
}

// dev gives the variances of the real and the imaginary part of sample i.
func dev[T Float](stdDev []T, i int) (float64, float64) {
	r, m := 0, 0
	if len(stdDev) != 1 {
		r, m = 2*i, 2*i+1
	}
	a, b := float64(stdDev[r]), float64(stdDev[m])
	return float64(a * a), float64(b * b)
}

// SpinSynthesis is the Rust function spin_synthesis. It builds a map of spin spin on the
// equal-area grid from the coefficients: each pixel is the sum over l and m of a_lm sY_lm. The cost
// is O(pixels * top). scratch has at least SpinScratchLen(top) items. The unit of the map is the
// unit of the coefficients.
//
// It returns an InvalidInputError that names "spin", "n_side", "top" or "coefficients" (not
// finite), and a LengthError that names "coefficients" (not (top+1)^2), "map" (not 12 nSide^2) or
// "scratch". mapValue is unchanged on an error.
func SpinSynthesis[T Float](spin int32, coefficients []Complex[T], top int, nSide int, mapValue []Complex[T], scratch []T) error {
	if err := checkShape(spin, nSide, top, len(coefficients), len(mapValue), len(scratch)); err != nil {
		return err
	}
	if err := allFinite(coefficients, "coefficients"); err != nil {
		return err
	}
	col, rest := scratch[:top+1], scratch[top+1:]
	offset := 0
	for i := 1; i < 4*nSide; i++ {
		r := ring(nSide, i)
		theta := math.Acos(r.z)
		for k := range 2*top + 1 {
			m := toInt32(k - top)
			n := column(spin, m, theta, top, col)
			first := start(spin, m, top)
			var sre, sim float64
			for t := range n {
				y := float64(col[t])
				c := coefficients[first+t]
				sre += float64(float64(c.Re) * y)
				sim += float64(float64(c.Im) * y)
			}
			rest[2*k], rest[2*k+1] = T(sre), T(sim)
		}
		synthesisRing(top, r, offset, rest, mapValue)
		offset += r.count
	}
	return nil
}

// synthesisRing sums the orders of one ring into the pixels.
func synthesisRing[T Float](top int, r ringInfo, offset int, rest []T, mapValue []Complex[T]) {
	for j := range r.count {
		var vre, vim float64
		for k := range 2*top + 1 {
			m := toInt32(k - top)
			s, c := math.Sincos(angle(m, j, r.count, r.phi0))
			re, im := float64(rest[2*k]), float64(rest[2*k+1])
			vre = vre + float64(re*c) - float64(im*s)
			vim = vim + float64(re*s) + float64(im*c)
		}
		mapValue[offset+j] = NewComplex(T(vre), T(vim))
	}
}

// SpinAnalysis is the Rust function spin_analysis. It analyzes a map of spin spin on the
// equal-area grid: a_lm is w times the sum over pixels of f conj(sY_lm), with the equal weight
// w = 4 pi / (12 nSide^2). The weights are equal, so the sum is not an exact quadrature: the
// result for a band-limited map has an error (see SpinAnalysisRefined). The cost is
// O(pixels * top). The unit of the coefficients is the unit of the map.
//
// It returns the errors of SpinSynthesis, with "map" for a value that is not finite.
// coefficients is unchanged on an error.
func SpinAnalysis[T Float](spin int32, mapValue []Complex[T], nSide int, top int, coefficients []Complex[T], scratch []T) error {
	if err := checkShape(spin, nSide, top, len(coefficients), len(mapValue), len(scratch)); err != nil {
		return err
	}
	if err := allFinite(mapValue, "map"); err != nil {
		return err
	}
	w := math.Pi / float64(3*float64(nSide*nSide))
	for i := range coefficients {
		coefficients[i] = Complex[T]{}
	}
	offset := 0
	for i := 1; i < 4*nSide; i++ {
		r := ring(nSide, i)
		theta := math.Acos(r.z)
		for k := range 2*top + 1 {
			m := toInt32(k - top)
			n := column(spin, m, theta, top, scratch)
			fre, fim := analysisSum(m, r, mapValue[offset:offset+r.count])
			first := start(spin, m, top)
			for t := range n {
				y := float64(w * float64(scratch[t]))
				old := coefficients[first+t]
				coefficients[first+t] = NewComplex(
					T(float64(old.Re)+float64(fre*y)),
					T(float64(old.Im)+float64(fim*y)))
			}
		}
		offset += r.count
	}
	return nil
}

// analysisSum sums the pixels of one ring with the phase of order m.
func analysisSum[T Float](m int32, r ringInfo, pixels []Complex[T]) (fre, fim float64) {
	for j := range r.count {
		s, c := math.Sincos(angle(m, j, r.count, r.phi0))
		re, im := float64(pixels[j].Re), float64(pixels[j].Im)
		fre = fre + float64(re*c) + float64(im*s)
		fim = fim + float64(im*c) - float64(re*s)
	}
	return fre, fim
}

// RefineBuffers holds the work buffers of SpinAnalysisRefined (the Rust struct RefineBuffers).
type RefineBuffers[T Float] struct {
	// Residual has the length of the map.
	Residual []Complex[T]
	// Delta has the length of the coefficients.
	Delta []Complex[T]
	// Scratch has SpinScratchLen values.
	Scratch []T
}

// SpinAnalysisRefined is the Rust function spin_analysis_refined. It analyzes like SpinAnalysis
// and then repeats the analysis on what is left over: a starts as the analysis of the map; then
// iterations times the map minus the synthesis of a is analyzed and added to a. It makes the
// error of the equal-weight analysis smaller for a band-limited map. The unit is the unit of the
// map.
//
// It returns a LengthError that names "residual" or "delta" (checked first, in this order), and
// then the errors of SpinAnalysis. A negative iterations count means no repeat.
func SpinAnalysisRefined[T Float](spin int32, mapValue []Complex[T], nSide int, top int, iterations int, coefficients []Complex[T], buffers RefineBuffers[T]) error {
	if err := lengthExact("residual", len(buffers.Residual), len(mapValue)); err != nil {
		return err
	}
	if err := lengthExact("delta", len(buffers.Delta), len(coefficients)); err != nil {
		return err
	}
	scratch := buffers.Scratch
	if err := SpinAnalysis(spin, mapValue, nSide, top, coefficients, scratch); err != nil {
		return err
	}
	for range iterations {
		if err := SpinSynthesis(spin, coefficients, top, nSide, buffers.Residual, scratch); err != nil {
			return err
		}
		for i, f := range mapValue {
			r := buffers.Residual[i]
			buffers.Residual[i] = NewComplex(f.Re-r.Re, f.Im-r.Im)
		}
		if err := SpinAnalysis(spin, buffers.Residual, nSide, top, buffers.Delta, scratch); err != nil {
			return err
		}
		for i, d := range buffers.Delta {
			a := coefficients[i]
			coefficients[i] = NewComplex(a.Re+d.Re, a.Im+d.Im)
		}
	}
	return nil
}

// SpinSynthesisU is the Rust function spin_synthesis_u. It is SpinSynthesis with the exact
// variances of the pixels. stdDev is one value for all parts, or interleaved real and imaginary
// values for each coefficient (2 (top+1)^2 items). The errors of the parts are independent. The
// map is linear in the coefficients, so the variances are exact: for a pixel they are the sums of
// the squares of the real and the imaginary part of each term. The map has the same bits as
// SpinSynthesis. variance has the length of the map; its unit is the square of the unit of the
// map.
//
// It returns the errors of SpinSynthesis, an InvalidInputError that names "std_dev" for a value
// that is negative or not finite, and a LengthError for a wrong length of "std_dev" or
// "variance". Outputs are unchanged on an error.
func SpinSynthesisU[T Float](spin int32, coefficients []Complex[T], stdDev []T, top int, nSide int, mapValue []Complex[T], variance []ComplexVariance[T], scratch []T) error {
	if err := checkShape(spin, nSide, top, len(coefficients), len(mapValue), len(scratch)); err != nil {
		return err
	}
	if err := checkDev(stdDev, (top+1)*(top+1)); err != nil {
		return err
	}
	if err := lengthExact("variance", len(variance), len(mapValue)); err != nil {
		return err
	}
	if err := SpinSynthesis(spin, coefficients, top, nSide, mapValue, scratch); err != nil {
		return err
	}
	col, rest := scratch[:top+1], scratch[top+1:]
	offset := 0
	for i := 1; i < 4*nSide; i++ {
		r := ring(nSide, i)
		theta := math.Acos(r.z)
		for k := range 2*top + 1 {
			m := toInt32(k - top)
			n := column(spin, m, theta, top, col)
			first := start(spin, m, top)
			var gre, gim float64
			for t := range n {
				vr, vi := dev(stdDev, first+t)
				y := float64(col[t])
				y2 := float64(y * y)
				gre += float64(y2 * vr)
				gim += float64(y2 * vi)
			}
			rest[2*k], rest[2*k+1] = T(gre), T(gim)
		}
		synthesisVariance(top, r, offset, rest, variance)
		offset += r.count
	}
	return nil
}

// synthesisVariance sums the variances of the orders of one ring into the pixels.
func synthesisVariance[T Float](top int, r ringInfo, offset int, rest []T, variance []ComplexVariance[T]) {
	for j := range r.count {
		var v0, v1, v2 float64
		for k := range 2*top + 1 {
			m := toInt32(k - top)
			s, c := math.Sincos(angle(m, j, r.count, r.phi0))
			gr, gi := float64(rest[2*k]), float64(rest[2*k+1])
			v0 = v0 + float64(float64(c*c)*gr) + float64(float64(s*s)*gi)
			v1 = v1 + float64(float64(s*s)*gr) + float64(float64(c*c)*gi)
			v2 += float64(float64(s*c) * (gr - gi))
		}
		variance[offset+j] = ComplexVariance[T]{Re: T(v0), Im: T(v1), Covariance: T(v2)}
	}
}

// SpinAnalysisU is the Rust function spin_analysis_u. It is SpinAnalysis with the exact variances
// of the coefficients. stdDev is one value for all parts, or interleaved real and imaginary
// values for each pixel (2 * 12 nSide^2 items). The errors of the parts are independent. The
// analysis is linear in the map, so the variances are exact. The coefficients have the same bits
// as SpinAnalysis. variance has the length of the coefficients; its unit is the square of the
// unit of the map.
//
// It returns the errors of SpinAnalysis, an InvalidInputError that names "std_dev" for a value
// that is negative or not finite, and a LengthError for a wrong length of "std_dev" or
// "variance". Outputs are unchanged on an error.
func SpinAnalysisU[T Float](spin int32, mapValue []Complex[T], stdDev []T, nSide int, top int, coefficients []Complex[T], variance []ComplexVariance[T], scratch []T) error {
	if err := checkShape(spin, nSide, top, len(coefficients), len(mapValue), len(scratch)); err != nil {
		return err
	}
	if err := checkDev(stdDev, len(mapValue)); err != nil {
		return err
	}
	if err := lengthExact("variance", len(variance), len(coefficients)); err != nil {
		return err
	}
	if err := SpinAnalysis(spin, mapValue, nSide, top, coefficients, scratch); err != nil {
		return err
	}
	w := math.Pi / float64(3*float64(nSide*nSide))
	for i := range variance {
		variance[i] = ComplexVariance[T]{}
	}
	offset := 0
	for i := 1; i < 4*nSide; i++ {
		r := ring(nSide, i)
		theta := math.Acos(r.z)
		for k := range 2*top + 1 {
			m := toInt32(k - top)
			n := column(spin, m, theta, top, scratch)
			q := analysisVariance(m, r, offset, stdDev)
			first := start(spin, m, top)
			for t := range n {
				y := float64(scratch[t])
				y2 := float64(float64(float64(w*w)*y) * y)
				e := variance[first+t]
				variance[first+t] = ComplexVariance[T]{
					Re:         T(float64(e.Re) + float64(y2*q[0])),
					Im:         T(float64(e.Im) + float64(y2*q[1])),
					Covariance: T(float64(e.Covariance) + float64(y2*q[2])),
				}
			}
		}
		offset += r.count
	}
	return nil
}

// analysisVariance sums the squared phase over the pixels of one ring and one order.
func analysisVariance[T Float](m int32, r ringInfo, offset int, stdDev []T) [3]float64 {
	var q [3]float64
	for j := range r.count {
		s, c := math.Sincos(angle(m, j, r.count, r.phi0))
		vr, vi := dev(stdDev, offset+j)
		q[0] = q[0] + float64(float64(vr*c)*c) + float64(float64(vi*s)*s)
		q[1] = q[1] + float64(float64(vi*c)*c) + float64(float64(vr*s)*s)
		q[2] += float64(float64((vi-vr)*s) * c)
	}
	return q
}
