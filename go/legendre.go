package sht

import "math"

// MaxDegree is the largest degree that the Legendre functions accept. It bounds the run time of
// one call.
const MaxDegree = 16384

var (
	// legendreBig is 2^256.
	legendreBig = math.Float64frombits((1023 + 256) << 52)
	// legendreSmall is 2^-256.
	legendreSmall = math.Float64frombits((1023 - 256) << 52)
	// legendreTiny is 2^-128: below this the start value is scaled up.
	legendreTiny = math.Float64frombits((1023 - 128) << 52)
	// legendreLimit is 2^128: above this the running values are scaled down.
	legendreLimit = math.Float64frombits((1023 + 128) << 52)
)

// invSqrt4Pi is 1 / sqrt(4 pi).
const invSqrt4Pi = 0.282_094_791_773_878_14

// unscale gives v * 2^(256 e) for e <= 0, or 0 when it is below the range.
func unscale(v, e float64) float64 {
	if e == 0 {
		return v
	}
	if e < -8 {
		return 0
	}
	r := v
	for k := e; k < 0; k++ {
		r *= legendreSmall
	}
	return r
}

// legendreCheck checks the common arguments.
func legendreCheck(m, count int, x float64) error {
	if math.IsNaN(x) || math.IsInf(x, 0) || math.Abs(x) > 1 {
		return &InvalidInputError{Name: "cosine", Reason: "must be finite and in [-1, 1]"}
	}
	if m < 0 {
		return &InvalidInputError{Name: "m", Reason: "must not be negative"}
	}
	if m > MaxDegree {
		return &InvalidInputError{Name: "m", Reason: "is larger than the largest degree 16384"}
	}
	if count > MaxDegree+1-min(m, MaxDegree) {
		return &InvalidInputError{Name: "out", Reason: "reaches a degree above 16384"}
	}
	return nil
}

// startFactor gives the factor sqrt((2 k + 1) / (2 k)) of the start value, for the step k - 1.
func startFactor(index int) float64 {
	k := float64(index) + 1
	return math.Sqrt((2*k + 1) / (2 * k))
}

// legendreCoefficients gives the two recurrence coefficients of the step with index i for the
// order mf.
func legendreCoefficients(mf float64, i int) (a, b float64) {
	n := mf + float64(i) + 1
	l := n - 1
	a = math.Sqrt((float64(4*n*n) - 1) / (float64(n*n) - float64(mf*mf)))
	b = math.Sqrt((float64(l*l) - float64(mf*mf)) / max(float64(4*l*l)-1, 1))
	return a, b
}

// legendreAdvance makes one step of the start value, from order k to order k + 1. It gives false
// when the value is 0, and then later steps change nothing.
func legendreAdvance(v, e *float64, factor, x float64) bool {
	s := math.Sqrt(max(1-float64(x*x), 0))
	*v *= -factor * s
	if *v == 0 {
		return false
	}
	if math.Abs(*v) < legendreTiny {
		*v *= legendreBig
		*e--
	}
	return true
}

// legendreRun runs the upward recurrence from the start value (v, e) of the order m and gives
// each value to sink.
func legendreRun(m, count int, v, e, x float64, sink func(int, float64)) {
	mf := float64(m)
	prev, cur := 0.0, v
	for i := range count {
		sink(i, unscale(cur, e))
		if i+1 < count {
			a, b := legendreCoefficients(mf, i)
			next := a * (float64(x*cur) - float64(b*prev))
			prev = cur
			cur = next
			if e < 0 && math.Abs(cur) > legendreLimit {
				cur *= legendreSmall
				prev *= legendreSmall
				e++
			}
		}
	}
}

// legendreWalk runs the recurrence for the degrees m to m + count - 1 and gives each value to sink.
func legendreWalk(m, count int, x float64, sink func(int, float64)) {
	v, e := invSqrt4Pi, 0.0
	for k := range m {
		if !legendreAdvance(&v, &e, startFactor(k), x) {
			break
		}
	}
	legendreRun(m, count, v, e, x, sink)
}

// LegendreColumn is the Rust function legendre_column. It gives the latitude part of the wave
// patterns on a sphere for one order and many degrees at once.
//
// It writes the orthonormal associated Legendre functions of order m for the degrees
// m, m + 1, ... at cosine: out[i] is the function of degree m + i. The function is
// (-1)^m sqrt((2 l + 1) / (4 pi) (l - m)! / (l + m)!) P_l^m(cosine), with the Condon-Shortley
// sign in the factor (-1)^m. The functions are unitless. The recurrence runs in float64 with a
// separate exponent, so it is stable to degree 4096 and beyond; a value below the range of float64
// gives 0.
//
// It returns an InvalidInputError that names "cosine" when cosine is not finite or not in
// [-1, 1], names "m" when it is above 16384 (or negative), and names "out" when it reaches a
// degree above 16384. It returns a LengthError that names "out" when out is empty. On an error
// out is unchanged.
func LegendreColumn[T Float](m int, cosine T, out []T) error {
	if len(out) == 0 {
		return &LengthError{Name: "out", Expected: 1, Found: 0}
	}
	x := float64(cosine)
	if err := legendreCheck(m, len(out), x); err != nil {
		return err
	}
	legendreWalk(m, len(out), x, func(i int, v float64) { out[i] = fromF64[T](v) })
	return nil
}

// LegendreValue is the Rust function legendre_value. It gives one value of the latitude part of a
// wave pattern on a sphere, for one order and one degree.
//
// It is the orthonormal associated Legendre function of order m and degree degree at x
// (unitless). It equals the last item of LegendreColumn(m, x, out) with
// len(out) == degree - m + 1, and it needs no buffer.
//
// It returns an InvalidInputError that names "degree" when degree is below m or above 16384,
// names "x" when x is not finite or not in [-1, 1], and names "m" when m is above 16384 (or
// negative).
func LegendreValue[T Float](m, degree int, x T) (T, error) {
	if m < 0 {
		return 0, &InvalidInputError{Name: "m", Reason: "must not be negative"}
	}
	if degree < m {
		return 0, &InvalidInputError{Name: "degree", Reason: "must not be below m"}
	}
	if degree > MaxDegree {
		return 0, &InvalidInputError{Name: "degree", Reason: "is larger than the largest degree 16384"}
	}
	xf := float64(x)
	if math.IsNaN(xf) || math.IsInf(xf, 0) || math.Abs(xf) > 1 {
		return 0, &InvalidInputError{Name: "x", Reason: "must be finite and in [-1, 1]"}
	}
	if err := legendreCheck(m, degree-m+1, xf); err != nil {
		return 0, err
	}
	last := 0.0
	legendreWalk(m, degree-m+1, xf, func(_ int, v float64) { last = v })
	return fromF64[T](last), nil
}
