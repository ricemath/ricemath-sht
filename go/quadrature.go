package sht

import "math"

// GaussLegendreRings is the Rust function gauss_legendre_rings. It writes the cosines of the
// colatitudes and the weights of the Gauss-Legendre grid with len(cosines) rings, from the north
// pole to the south pole.
//
// The sum of weights[i] p(cosines[i]) is the integral of p from -1 to 1 for each polynomial p of
// degree below 2n; the weights have the sum 2. The computation is in float64 for both types:
// Newton's method on the Legendre polynomial. The two halves have the same bits. The work is of
// order n*n. The cosines and weights are unitless.
//
// It returns a LengthError that names "cosines" when cosines is empty or has more than 65535
// items, and one that names "weights" when weights has another length.
func GaussLegendreRings[T Float](cosines, weights []T) error {
	found := len(cosines)
	if found == 0 || found > math.MaxUint16 {
		return &LengthError{Name: "cosines", Expected: 1, Found: found}
	}
	if len(weights) != found {
		return &LengthError{Name: "weights", Expected: found, Found: len(weights)}
	}
	n := found
	half := n / 2
	for i := range n {
		// The middle ring of an odd grid is the equator; the second half mirrors the first.
		ring, sign := i, 1.0
		if i >= half {
			ring, sign = n-1-i, -1.0
		}
		var x, weight float64
		if 2*i+1 == n {
			_, slope := legendrePolynomial(n, 0)
			weight = 2 / square(slope)
		} else {
			x, weight = quadratureNode(n, ring)
			x *= sign
		}
		cosines[i] = fromF64[T](x)
		weights[i] = fromF64[T](weight)
	}
	return nil
}

func square(v float64) float64 { return v * v }

// legendrePolynomial gives the Legendre polynomial of degree n at x and its derivative, for |x| < 1.
func legendrePolynomial(n int, x float64) (value, slope float64) {
	before, p := 1.0, x
	for l := 2; l <= n; l++ {
		lf := float64(l)
		// The difference form keeps the error small near x = 1.
		xp := float64(x * p)
		next := xp + float64((lf-1)/lf*(xp-before))
		before = p
		p = next
	}
	return p, float64(n) * (before - float64(x*p)) / float64((1-x)*(1+x))
}

// quadratureNode gives one positive node and its weight.
func quadratureNode(n, ring int) (x, weight float64) {
	angle := (float64(ring) + 0.75) / (float64(n) + 0.5)
	x = math.Cos(math.Pi * angle)
	for range 8 {
		p, slope := legendrePolynomial(n, x)
		step := p / slope
		x -= step
		if math.Abs(step) < 1e-15 {
			break
		}
	}
	_, slope := legendrePolynomial(n, x)
	return x, 2 / (float64((1-x)*(1+x)) * square(slope))
}
