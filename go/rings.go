package sht

import "math"

// RingWeights is the Rust function ring_weights. It gives the colatitude cosines and the weights
// of the rings of a sphere grid, for any of the four ring families. Use it when you need to see or
// reuse the rings that a transform uses.
//
// It writes the cosines (unitless) and the integration weights (unitless, they sum to 2), from
// north to south. The weights integrate polynomials in the cosine through degree n-1.
// Clenshaw-Curtis uses the angles pi*j/(n-1) in radians and both poles. Fejer uses
// pi*(j+1/2)/n. Driscoll-Healy uses pi*j/n and the north pole. An odd Driscoll-Healy count uses
// the interpolatory rule on these same nodes. Gauss-Legendre calls GaussLegendreRings and
// integrates through degree 2n-1. The cosine sums take O(n^2) work with no allocation. The
// computation uses float64 for both types.
//
// It returns an InvalidInputError that names "rings" when the count is outside 1 to 65535, or
// below 2 for Clenshaw-Curtis. It returns a LengthError that names "cosines" or "weights" when its
// length differs from the ring count. An error leaves both slices unchanged.
func RingWeights[T Float](rings Rings, cosines []T, weights []T) error {
	count := rings.Count
	if count <= 0 || count > math.MaxUint16 {
		return invalid("rings", "count must be 1 to 65535")
	}
	if rings.Kind == RingsClenshawCurtis && count == 1 {
		return invalid("rings", "Clenshaw-Curtis needs both poles")
	}
	if err := lengthIs("cosines", len(cosines), count); err != nil {
		return err
	}
	if err := lengthIs("weights", len(weights), count); err != nil {
		return err
	}
	if rings.Kind == RingsGaussLegendre {
		return GaussLegendreRings(cosines, weights)
	}
	for j := range count {
		angle, weight := ringNode(rings.Kind, count, j)
		cosines[j] = fromF64[T](math.Cos(angle))
		weights[j] = fromF64[T](weight)
	}
	return nil
}

// ringNode gives the angle and the weight of ring j of an equiangular family of n rings.
func ringNode(kind RingsKind, n, j int) (angle, weight float64) {
	nf, jf := float64(n), float64(j)
	if kind == RingsClenshawCurtis {
		intervals := n - 1
		return math.Pi * jf / float64(intervals), clenshawCurtis(intervals, j)
	}
	if kind == RingsFejer {
		angle = math.Pi * (jf + 0.5) / nf
		return angle, cosineSum(n, angle, false)
	}
	// Remove the south endpoint of the (n+1)-node Clenshaw-Curtis rule. Its alternating null
	// vector has zero moments below degree n.
	sign, factor := 1.0, 1.0
	if (n+j)%2 != 0 {
		sign = -1.0
	}
	if j != 0 {
		factor = 2.0
	}
	return math.Pi * jf / nf, clenshawCurtis(n, j) - float64(sign*factor)*endpoint(n)
}

func endpoint(n int) float64 {
	square := float64(n) * float64(n)
	if n%2 == 0 {
		return 1.0 / (square - 1.0)
	}
	return 1.0 / square
}

func clenshawCurtis(n, j int) float64 {
	if j == 0 || j == n {
		return endpoint(n)
	}
	return cosineSum(n, math.Pi*float64(j)/float64(n), true)
}

func cosineSum(n int, angle float64, endpoints bool) float64 {
	sum := 1.0
	for k := 1; k <= n/2; k++ {
		frequency := 2.0 * float64(k)
		factor := 2.0
		if endpoints && 2*k == n {
			factor = 1.0
		}
		sum -= float64(factor*math.Cos(float64(frequency*angle))) / (float64(frequency*frequency) - 1.0)
	}
	return 2.0 * sum / float64(n)
}
