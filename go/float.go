// Float helpers: the operations that the Rust Float trait gives, for float32 and float64.
//
// The Rust crate calls libm for each one. The bits of these wrappers match libm as follows.
// Exact or correctly rounded, also for float32: round, sqrt (IEEE square root), and the
// conversions. For float32 the sqrt is computed in float64 and rounded once, which gives the
// correctly rounded float32 result.
//
// Other algorithms than libm: cos, ln, exp, sinCos, atan2 and hypot use the Go math package. For
// float32 they are computed in float64 and rounded to float32. The results agree with the Rust
// results within the tolerances of the fixtures, not always to the last bit.

package sht

import "math"

// is32 reports whether T has the precision of float32.
func is32[T Float]() bool {
	v := T(16777216)
	return v+1 == v
}

// epsilon is the machine epsilon of T.
func epsilon[T Float]() T {
	e := math.Ldexp(1, -52)
	if is32[T]() {
		e = math.Ldexp(1, -23)
	}
	return fromF64[T](e)
}

// fromF64 gives the value of T nearest to v.
func fromF64[T Float](v float64) T { return T(v) }

// isFinite reports whether x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	f := float64(x)
	return !math.IsInf(f, 0) && !math.IsNaN(f)
}

// round gives the nearest integer, a tie away from 0.
func round[T Float](x T) T { return T(math.Round(float64(x))) }

// sqrt gives the square root.
func sqrt[T Float](x T) T { return T(math.Sqrt(float64(x))) }

// cos gives the cosine of an angle in radians.
func cos[T Float](x T) T { return T(math.Cos(float64(x))) }

// ln gives the natural logarithm.
func ln[T Float](x T) T { return T(math.Log(float64(x))) }

// exp gives the exponential function.
func exp[T Float](x T) T { return T(math.Exp(float64(x))) }

// sinCos gives the sine and the cosine of an angle in radians.
func sinCos[T Float](x T) (sin, cos T) {
	s, c := math.Sincos(float64(x))
	return T(s), T(c)
}

// atan2 gives the angle of the point (x, y).
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }

// hypot gives the square root of x*x + y*y.
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
