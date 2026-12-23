package sht

import "math"

// Rotation of real-map coefficients and their power (src/rotation.rs). Errors of stored real and
// imaginary parts are independent. Negative orders follow real-map conjugate symmetry; they are
// not independent samples.

const wignerLimit = 1024

func invalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func lengthIs(name string, found, expected int) error {
	if found != expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

func degreeWithin(l int, name string, limit int) error {
	if l < 0 {
		return invalid(name, "must not be negative")
	}
	if l > limit {
		return invalid(name, "exceeds supported degree")
	}
	return nil
}

// at gives a[i] as float64, or 0 outside the slice.
func at[T Float](a []T, i int) float64 {
	if i < 0 || i >= len(a) {
		return 0
	}
	return float64(a[i])
}

// put stores v in a[i] when i is inside the slice.
func put[T Float](a []T, i int, v float64) {
	if i >= 0 && i < len(a) {
		a[i] = fromF64[T](v)
	}
}

// coefficientIndex gives the place of degree l and order m in the packed coefficients.
func coefficientIndex(top, l, m int) int { return m*(2*top+3-m)/2 + l - m }

func coefficientsValid[T Float](a []Complex[T], top int) error {
	if err := degreeWithin(top, "top", MaxDegree); err != nil {
		return err
	}
	if err := lengthIs("coefficients", len(a), (top+1)*(top+2)/2); err != nil {
		return err
	}
	for i, v := range a {
		if !isFinite(v.Re) || !isFinite(v.Im) || (i <= top && v.Im != 0) {
			return invalid("coefficients", "must be finite with real order-zero entries")
		}
	}
	return nil
}

func deviations[T Float](stdDev []T, count int) error {
	if len(stdDev) != 1 {
		if err := lengthIs("std_dev", len(stdDev), 2*count); err != nil {
			return err
		}
	}
	for _, v := range stdDev {
		if !isFinite(v) || v < 0 {
			return invalid("std_dev", "must be finite and nonnegative")
		}
	}
	return nil
}

func deviation[T Float](s []T, i int) float64 {
	if len(s) == 1 {
		return at(s, 0)
	}
	return at(s, i)
}

// WignerD is the Rust function wigner_d. It gives the table of numbers that says how the wave
// patterns of one degree mix when you tilt the sphere.
//
// It writes d^l_ab(beta) in row order, with both orders from -l to l. Angles are radians. A scaled
// three-term recurrence runs inward from both endpoints and joins near b = a cos(beta). Each row
// has unit norm. Work and output size are O(l^2). The degree limit is 1024 for both floats. The
// entries are unitless.
//
// It returns an InvalidInputError that names "l" (above 1024) or "beta" (not finite), and a
// LengthError that names "out" when out does not have exactly (2l+1)^2 entries. Validation leaves
// out unchanged.
func WignerD[T Float](l int, beta T, out []T) error {
	if err := degreeWithin(l, "l", wignerLimit); err != nil {
		return err
	}
	if !isFinite(beta) {
		return invalid("beta", "must be finite")
	}
	n := 2*l + 1
	if err := lengthIs("out", len(out), n*n); err != nil {
		return err
	}
	s, c := math.Sincos(float64(beta))
	if l == 0 || math.Abs(s) < 1e-150 {
		wignerEndpoint(l, c, out)
		return nil
	}
	for r := range n {
		wignerRow(l, r, s, c, out[r*n:(r+1)*n])
	}
	return nil
}

// wignerEndpoint fills the matrix for beta = 0 or beta = pi.
func wignerEndpoint[T Float](l int, c float64, out []T) {
	n := 2*l + 1
	clear(out)
	for r := range n {
		col := r
		if c < 0 {
			col = n - 1 - r
		}
		v := 1.0
		if c < 0 && (l+r)%2 == 1 {
			v = -1
		}
		put(out[r*n:(r+1)*n], col, v)
	}
}

func wignerDiagonal(a, b, s, c float64) float64 {
	// Half-angle identities avoid cancellation at beta close to zero or pi.
	if c >= 0 {
		return (a - b) + float64(float64(b*s)*s)/(1+c)
	}
	return (a + b) - float64(float64(b*s)*s)/(1-c)
}

// wignerForward runs the recurrence from b = 0 up to the join and gives the values there.
func wignerForward[T Float](l, r, split int, a, s, c float64, row []T) (first, second float64) {
	n := 2*l + 1
	put(row, 0, 1)
	if s > 0 && r%2 == 1 {
		put(row, 0, -1)
	}
	activeStart := 0
	for b := 0; b <= split; b++ {
		prev := 0.0
		if b > 0 {
			prev = at(row, b-1)
		}
		bf := float64(b)
		step := float64(float64(-2*wignerDiagonal(a, bf-float64(l), s, c)/s)*at(row, b)) -
			float64(math.Sqrt(float64(bf*float64(n-b)))*prev)
		next := step / math.Sqrt(float64(float64(b+1)*float64(n-1-b)))
		if math.Abs(next) > 1e10 {
			for i := activeStart; i < b+2 && i < len(row); i++ {
				put(row, i, at(row, i)/math.Abs(next))
			}
			put(row, b+1, next/math.Abs(next))
		} else {
			put(row, b+1, next)
		}
		for activeStart < b && math.Abs(at(row, activeStart)) < 1e-30 {
			put(row, activeStart, 0)
			activeStart++
		}
	}
	return at(row, split), at(row, split+1)
}

// wignerBackward runs the recurrence from b = n - 1 down to the join and gives the values there.
func wignerBackward[T Float](l, split int, a, s, c float64, row []T) (first, second float64) {
	n := 2*l + 1
	put(row, n-1, 1)
	activeEnd := n
	for b := n - 1; b >= split+1; b-- {
		next := 0.0
		if b+1 != n {
			next = at(row, b+1)
		}
		bf := float64(b)
		step := float64(float64(-2*wignerDiagonal(a, bf-float64(l), s, c)/s)*at(row, b)) -
			float64(math.Sqrt(float64(float64(b+1)*float64(n-1-b)))*next)
		prev := step / math.Sqrt(float64(bf*float64(n-b)))
		if math.Abs(prev) > 1e10 {
			for i := b - 1; i < activeEnd; i++ {
				put(row, i, at(row, i)/math.Abs(prev))
			}
			put(row, b-1, prev/math.Abs(prev))
		} else {
			put(row, b-1, prev)
		}
		for activeEnd > b+1 && math.Abs(at(row, activeEnd-1)) < 1e-30 {
			activeEnd--
			put(row, activeEnd, 0)
		}
	}
	return at(row, split), at(row, split+1)
}

func wignerRow[T Float](l, r int, s, c float64, row []T) {
	n := 2*l + 1
	a := float64(r) - float64(l)
	// Select the join by comparison, without a float-to-integer conversion.
	target := float64(a*c) + float64(l)
	split := 0
	for split < n-1 && float64(split)+0.5 < target {
		split++
	}
	split = min(split, n-2)
	l0, l1 := wignerForward(l, r, split, a, s, c, row)
	r0, r1 := wignerBackward(l, split, a, s, c, row)
	ratio := (float64(l0*r0) + float64(l1*r1)) / (float64(r0*r0) + float64(r1*r1))
	for i := split; i < n; i++ {
		put(row, i, float64(at(row, i)*ratio))
	}
	sum := 0.0
	for i := range row {
		v := at(row, i)
		sum += float64(v * v)
	}
	norm := math.Sqrt(sum)
	for i := range row {
		put(row, i, at(row, i)/norm)
	}
}

func phase(angle float64) Complex[float64] {
	s, c := math.Sincos(angle)
	return NewComplex(c, -s)
}

// kernels gives the kernels for the independent real and imaginary part of a stored coefficient.
func kernels[T Float](d []T, l, m, k int, alpha, gamma T) (re, im Complex[float64]) {
	n := 2*l + 1
	ma := float64(m) * math.Mod(float64(alpha), 2*math.Pi)
	kg := float64(k) * math.Mod(float64(gamma), 2*math.Pi)
	p := phase(float64(ma) + float64(kg))
	positive := at(d, (l+m)*n+l+k)
	re = NewComplex(p.Re*positive, p.Im*positive)
	if k == 0 {
		return re, Complex[float64]{}
	}
	q := phase(float64(ma) - float64(kg))
	negative := at(d, (l+m)*n+l-k)
	if k%2 != 0 {
		negative = -negative
	}
	neg := NewComplex(q.Re*negative, q.Im*negative)
	diff := re.Sub(neg)
	re = re.Add(neg)
	return re, NewComplex(-diff.Im, diff.Re)
}

func rotationValid[T Float](a []Complex[T], top int, angles [3]T, scratch []T) error {
	if err := coefficientsValid(a, top); err != nil {
		return err
	}
	if err := degreeWithin(top, "top", wignerLimit); err != nil {
		return err
	}
	for i, name := range [3]string{"alpha", "beta", "gamma"} {
		if !isFinite(angles[i]) {
			return invalid(name, "must be finite")
		}
	}
	expected := (2*top+1)*(2*top+1) + 2*(top+1)
	if len(scratch) < expected {
		return &LengthError{Name: "scratch", Expected: expected, Found: len(scratch)}
	}
	return nil
}

// Rotate is the Rust function rotate. It turns a whole map to a new orientation by changing its
// coefficients in place.
//
// It rotates real-map coefficients in place with D_ab = exp(-i a alpha) d_ab exp(-i b gamma).
// The angles are Euler angles in radians. Each degree uses only its own input coefficients.
// Scratch needs at least (2*top+1)^2 + 2*(top+1) entries. Work is O(top^3); top is at most 1024.
// The unit of the coefficients does not change.
//
// It returns an InvalidInputError or a LengthError that names "coefficients", "top", an angle
// ("alpha", "beta", "gamma") or "scratch". Validation leaves coefficients unchanged.
func Rotate[T Float](coefficients []Complex[T], top int, alpha, beta, gamma T, scratch []T) error {
	if err := rotationValid(coefficients, top, [3]T{alpha, beta, gamma}, scratch); err != nil {
		return err
	}
	for l := 0; l <= top; l++ {
		sq := (2*l + 1) * (2*l + 1)
		d, values := scratch[:sq], scratch[sq:]
		if err := WignerD(l, beta, d); err != nil {
			return err
		}
		for k := 0; k <= l; k++ {
			if i := coefficientIndex(top, l, k); i < len(coefficients) {
				put(values, 2*k, float64(coefficients[i].Re))
				put(values, 2*k+1, float64(coefficients[i].Im))
			}
		}
		for m := 0; m <= l; m++ {
			sum := rotatedSum(d, values, l, m, alpha, gamma)
			if i := coefficientIndex(top, l, m); i < len(coefficients) {
				coefficients[i] = NewComplex(fromF64[T](sum.Re), fromF64[T](sum.Im))
				if m == 0 {
					coefficients[i].Im = 0
				}
			}
		}
	}
	return nil
}

// rotatedSum gives the rotated coefficient of order m of one degree.
func rotatedSum[T Float](d, values []T, l, m int, alpha, gamma T) Complex[float64] {
	var sum Complex[float64]
	for k := 0; k <= l; k++ {
		re, im := kernels(d, l, m, k, alpha, gamma)
		vr, vi := at(values, 2*k), at(values, 2*k+1)
		sum = sum.Add(NewComplex(
			float64(re.Re*vr)+float64(im.Re*vi),
			float64(re.Im*vr)+float64(im.Im*vi),
		))
	}
	return sum
}

// RotateU is the Rust function rotate_u. It rotates coefficients like Rotate and also gives the
// variance and covariance of each rotated coefficient.
//
// It rotates values and writes exact variances for independent stored input parts. stdDev has one
// value or interleaved real and imaginary values for all coefficients. Imaginary order-zero
// deviations have no effect. The variance uses the full real-map kernel, including dependent
// negative orders. The values have the same bits as Rotate. Scratch and work bounds are those of
// Rotate. The unit of the variances is the square of the unit of the coefficients.
//
// It returns the errors of Rotate, and an error that names "std_dev" or "uncertainty" for invalid
// inputs. Validation leaves coefficients and uncertainty unchanged.
func RotateU[T Float](
	coefficients []Complex[T], stdDev []T, top int, alpha, beta, gamma T,
	uncertainty []ComplexVariance[T], scratch []T,
) error {
	if err := rotationValid(coefficients, top, [3]T{alpha, beta, gamma}, scratch); err != nil {
		return err
	}
	if err := deviations(stdDev, len(coefficients)); err != nil {
		return err
	}
	if err := lengthIs("uncertainty", len(uncertainty), len(coefficients)); err != nil {
		return err
	}
	if err := Rotate(coefficients, top, alpha, beta, gamma, scratch); err != nil {
		return err
	}
	for l := 0; l <= top; l++ {
		d := scratch[:(2*l+1)*(2*l+1)]
		if err := WignerD(l, beta, d); err != nil {
			return err
		}
		for m := 0; m <= l; m++ {
			v := rotatedVariance(d, stdDev, top, l, m, alpha, gamma)
			if i := coefficientIndex(top, l, m); i < len(uncertainty) {
				uncertainty[i] = v
				if m == 0 {
					uncertainty[i].Im, uncertainty[i].Covariance = 0, 0
				}
			}
		}
	}
	return nil
}

// rotatedVariance gives the variances of the rotated coefficient of order m of one degree.
func rotatedVariance[T Float](d, stdDev []T, top, l, m int, alpha, gamma T) ComplexVariance[T] {
	var vr, vi, cov float64
	for k := 0; k <= l; k++ {
		re, im := kernels(d, l, m, k, alpha, gamma)
		i := 2 * coefficientIndex(top, l, k)
		pairs := [2]struct {
			kernel Complex[float64]
			sigma  float64
		}{{re, deviation(stdDev, i)}, {im, deviation(stdDev, i+1)}}
		for _, p := range pairs {
			x, y := float64(p.kernel.Re*p.sigma), float64(p.kernel.Im*p.sigma)
			vr += float64(x * x)
			vi += float64(y * y)
			cov += float64(x * y)
		}
	}
	return ComplexVariance[T]{Re: fromF64[T](vr), Im: fromF64[T](vi), Covariance: fromF64[T](cov)}
}

// PowerSpectrum is the Rust function power_spectrum. It finds how strong a map is at each size of
// pattern: the mean squared coefficient of each degree.
//
// It writes C_l = (|a_l0|^2 + 2 sum_(m>0) |a_lm|^2)/(2*l+1). The unit is the square of the unit of
// the coefficients.
//
// It returns an error that names "top", "coefficients" or "out". Validation leaves out unchanged.
func PowerSpectrum[T Float](coefficients []Complex[T], top int, out []T) error {
	if err := coefficientsValid(coefficients, top); err != nil {
		return err
	}
	if err := lengthIs("out", len(out), top+1); err != nil {
		return err
	}
	for l := range out {
		sum := 0.0
		for m := 0; m <= l; m++ {
			if i := coefficientIndex(top, l, m); i < len(coefficients) {
				a := coefficients[i]
				weight := 2.0
				if m == 0 {
					weight = 1
				}
				re, im := float64(a.Re), float64(a.Im)
				sum += float64(weight * (float64(re*re) + float64(im*im)))
			}
		}
		out[l] = fromF64[T](sum / float64(2*l+1))
	}
	return nil
}

// PowerSpectrumU is the Rust function power_spectrum_u. It finds the power spectrum like
// PowerSpectrum and also gives its uncertainty and the bias that noise adds.
//
// It writes the power, its first-derivative standard uncertainty, and the additive noise bias.
// Independent input parts use one deviation or interleaved real and imaginary deviations.
// Imaginary order-zero deviations have no effect. The bias is exact for zero-mean noise. Cosmic
// variance is separate and is not included. The values match PowerSpectrum. The unit is the
// square of the unit of the coefficients.
//
// It returns the errors of PowerSpectrum, and an error that names "std_dev", "uncertainty" or
// "noise_bias". Validation leaves all outputs unchanged.
func PowerSpectrumU[T Float](
	coefficients []Complex[T], stdDev []T, top int, out, uncertainty, noiseBias []T,
) error {
	if err := coefficientsValid(coefficients, top); err != nil {
		return err
	}
	if err := deviations(stdDev, len(coefficients)); err != nil {
		return err
	}
	if err := lengthIs("uncertainty", len(uncertainty), top+1); err != nil {
		return err
	}
	if err := lengthIs("noise_bias", len(noiseBias), top+1); err != nil {
		return err
	}
	if err := PowerSpectrum(coefficients, top, out); err != nil {
		return err
	}
	for l := range uncertainty {
		variance, noise := powerVariance(coefficients, stdDev, top, l)
		uncertainty[l] = fromF64[T](math.Sqrt(variance))
		noiseBias[l] = fromF64[T](noise)
	}
	return nil
}

// powerVariance gives the variance and the noise bias of the power of degree l.
func powerVariance[T Float](coefficients []Complex[T], stdDev []T, top, l int) (variance, noise float64) {
	for m := 0; m <= l; m++ {
		i := coefficientIndex(top, l, m)
		if i >= len(coefficients) {
			continue
		}
		weight := 2.0
		if m == 0 {
			weight = 1
		}
		weight /= float64(2*l + 1)
		a := coefficients[i]
		sigmaIm := 0.0
		if m != 0 {
			sigmaIm = deviation(stdDev, 2*i+1)
		}
		for _, p := range [2][2]float64{{float64(a.Re), deviation(stdDev, 2*i)}, {float64(a.Im), sigmaIm}} {
			derivative := float64(2*weight) * float64(p[0]*p[1])
			variance += float64(derivative * derivative)
			noise += float64(float64(weight*p[1]) * p[1])
		}
	}
	return variance, noise
}
