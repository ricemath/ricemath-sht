package sht

// The power spectrum of a masked sky (src/masked/mod.rs): coupling matrix, binning, solve, and the
// spectrum of an apodised cap. All sums use float64 inside; results are rounded to T.

import "math"

const maskTopMax = 1023

func maskBad(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func maskLength(name string, found, expected int) error {
	if found != expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

// MaskCoupling fills out[l1*(top+1)+l2] with the coupling matrix of the mask spectrum w
// (the output of PowerSpectrum for the mask coefficients). w must not be empty, and must hold
// finite values that are not negative; top <= 1023. Errors: InvalidInputError naming top or w;
// LengthError naming out when len(out) != (top+1)^2.
func MaskCoupling[T Float](w []T, top int, out []T) error {
	if top < 0 || top > maskTopMax {
		return maskBad("top", "must be at most 1023")
	}
	if len(w) == 0 {
		return maskBad("w", "must be not empty, finite and not negative")
	}
	for _, v := range w {
		if !isFinite(v) || v < 0 {
			return maskBad("w", "must be not empty, finite and not negative")
		}
	}
	n := top + 1
	if err := maskLength("out", len(out), n*n); err != nil {
		return err
	}
	for l1 := 0; l1 < n; l1++ {
		family := make([]float64, 2*l1+1)
		for l2 := l1; l2 < n; l2++ {
			first, err := Wigner3jAll(l1, l2, 0, 0, family)
			if err != nil {
				return err
			}
			sum := 0.0
			for i, f := range family {
				l3 := first + i
				wl := 0.0
				if l3 < len(w) {
					wl = float64(w[l3])
				}
				sum += float64(2*float64(l3)+1) * wl * f * f
			}
			out[l1*n+l2] = T((2*float64(l2) + 1) / (4 * math.Pi) * sum)
			out[l2*n+l1] = T((2*float64(l1) + 1) / (4 * math.Pi) * sum)
		}
	}
	return nil
}

func maskEdges(edges []int, limit int) (int, error) {
	ok := len(edges) >= 2
	for i := 1; ok && i < len(edges); i++ {
		ok = edges[i-1] < edges[i]
	}
	if !ok {
		return 0, maskBad("edges", "need 2 or more edges that rise strictly")
	}
	if edges[len(edges)-1] > limit {
		return 0, maskBad("edges", "the last edge is too large")
	}
	return len(edges) - 1, nil
}

// BinMatrix bins the coupling matrix m (top+1 by top+1) into len(edges)-1 bins: out[b*nb+c] is
// the mean over l1 in bin b of the sum over l2 in bin c. Errors: InvalidInputError naming top or
// edges; LengthError naming m or out.
func BinMatrix[T Float](m []T, top int, edges []int, out []T) error {
	if top < 0 || top > maskTopMax {
		return maskBad("top", "must be at most 1023")
	}
	n := top + 1
	if err := maskLength("m", len(m), n*n); err != nil {
		return err
	}
	nb, err := maskEdges(edges, n)
	if err != nil {
		return err
	}
	if err := maskLength("out", len(out), nb*nb); err != nil {
		return err
	}
	for b := 0; b < nb; b++ {
		for c := 0; c < nb; c++ {
			sum := 0.0
			for l1 := edges[b]; l1 < edges[b+1]; l1++ {
				for l2 := edges[c]; l2 < edges[c+1]; l2++ {
					sum += float64(m[l1*n+l2])
				}
			}
			out[b*nb+c] = T(sum / float64(edges[b+1]-edges[b]))
		}
	}
	return nil
}

// BinSpectrum gives the mean of c in each bin. Errors: InvalidInputError naming edges;
// LengthError naming out.
func BinSpectrum[T Float](c []T, edges []int, out []T) error {
	nb, err := maskEdges(edges, len(c))
	if err != nil {
		return err
	}
	if err := maskLength("out", len(out), nb); err != nil {
		return err
	}
	for b := 0; b < nb; b++ {
		sum := 0.0
		for _, v := range c[edges[b]:edges[b+1]] {
			sum += float64(v)
		}
		out[b] = T(sum / float64(edges[b+1]-edges[b]))
	}
	return nil
}

// DecoupleWorkLen gives the length of the work slice of Decouple for n bins: 2 n^2.
func DecoupleWorkLen(n int) int { return 2 * n * n }

func maskEliminate(work []float64, n int, tiny float64) error {
	w := 2 * n
	for col := 0; col < n; col++ {
		best, bestAbs := col, 0.0
		for r := col; r < n; r++ {
			if a := math.Abs(work[r*w+col]); a > bestAbs {
				bestAbs, best = a, r
			}
		}
		if !(bestAbs > tiny) {
			return maskBad("k", "the coupling matrix cannot be solved: use wider bins")
		}
		if best != col {
			for j := 0; j < w; j++ {
				work[best*w+j], work[col*w+j] = work[col*w+j], work[best*w+j]
			}
		}
		pivot := work[col*w+col]
		for j := 0; j < w; j++ {
			work[col*w+j] /= pivot
		}
		for r := 0; r < n; r++ {
			if r == col {
				continue
			}
			f := work[r*w+col]
			for j := 0; j < w; j++ {
				work[r*w+j] -= float64(f * work[col*w+j])
			}
		}
	}
	return nil
}

func maskInvert[T Float](k []T, n int, work []float64) error {
	if n < 1 {
		return maskBad("n", "must be at least 1")
	}
	if err := maskLength("k", len(k), n*n); err != nil {
		return err
	}
	if err := maskLength("work", len(work), DecoupleWorkLen(n)); err != nil {
		return err
	}
	for _, v := range k {
		if !isFinite(v) {
			return maskBad("k", "must be finite")
		}
	}
	w := 2 * n
	scale, normK := 0.0, 0.0
	for i := 0; i < n; i++ {
		rowSum := 0.0
		for j := 0; j < w; j++ {
			switch {
			case j < n:
				a := float64(k[i*n+j])
				scale = math.Max(scale, math.Abs(a))
				rowSum += math.Abs(a)
				work[i*w+j] = a
			case j-n == i:
				work[i*w+j] = 1
			default:
				work[i*w+j] = 0
			}
		}
		normK = math.Max(normK, rowSum)
	}
	if err := maskEliminate(work, n, float64(n)*math.Ldexp(1, -52)*scale); err != nil {
		return err
	}
	normInv := 0.0
	for i := 0; i < n; i++ {
		s := 0.0
		for _, x := range work[i*w+n : (i+1)*w] {
			s += math.Abs(x)
		}
		normInv = math.Max(normInv, s)
	}
	if normK*normInv*math.Sqrt(math.Ldexp(1, -52)) > 1 {
		return maskBad("k", "the coupling matrix cannot be solved: use wider bins")
	}
	return nil
}

// Decouple solves K x = c for the n binned values. work has length DecoupleWorkLen(n). Errors:
// InvalidInputError naming n or k (also "use wider bins" for a matrix that cannot be solved);
// LengthError naming c, out, k or work.
func Decouple[T Float](k []T, n int, c []T, work []float64, out []T) error {
	if err := maskLength("c", len(c), n); err != nil {
		return err
	}
	if err := maskLength("out", len(out), n); err != nil {
		return err
	}
	if err := maskInvert(k, n, work); err != nil {
		return err
	}
	for i := 0; i < n; i++ {
		sum := 0.0
		for j := 0; j < n; j++ {
			sum += work[i*2*n+n+j] * float64(c[j])
		}
		out[i] = T(sum)
	}
	return nil
}

// DecoupleU is Decouple with the exact linear uncertainty: uncertainty[i] is the square root of
// the sum over j of (inverse[i][j] stdDev[j])^2. Errors as Decouple, and InvalidInputError naming
// std_dev for a value that is not finite or is negative; LengthError naming std_dev or uncertainty.
func DecoupleU[T Float](k []T, n int, c, stdDev []T, work []float64, out, uncertainty []T) error {
	if err := maskLength("std_dev", len(stdDev), n); err != nil {
		return err
	}
	if err := maskLength("uncertainty", len(uncertainty), n); err != nil {
		return err
	}
	for _, s := range stdDev {
		if !isFinite(s) || s < 0 {
			return maskBad("std_dev", "must be finite and not negative")
		}
	}
	if err := Decouple(k, n, c, work, out); err != nil {
		return err
	}
	for i := 0; i < n; i++ {
		v := 0.0
		for j := 0; j < n; j++ {
			p := work[i*2*n+n+j] * float64(stdDev[j])
			v += float64(p * p)
		}
		uncertainty[i] = T(math.Sqrt(v))
	}
	return nil
}

func maskCapValid[T Float](radius, width T) (r, w float64, err error) {
	r, w = float64(radius), float64(width)
	if !isFinite(radius) || r <= 0 || r > math.Pi {
		return 0, 0, maskBad("radius", "must be in (0, pi] radians")
	}
	if !isFinite(width) || w < 0 || w > r {
		return 0, 0, maskBad("width", "must be in [0, radius] radians")
	}
	return r, w, nil
}

func maskCapValue(theta, r, w float64) float64 {
	switch {
	case theta <= r-w:
		return 1
	case theta >= r:
		return 0
	}
	return (1 + math.Cos(math.Pi*(theta-(r-w))/w)) / 2
}

// ApodisedCap gives the cap mask at the angle theta: 1 inside radius-width, 0 beyond radius, and a
// raised-cosine taper between. Errors: InvalidInputError naming theta (in [0, pi]), radius (in
// (0, pi]) or width (in [0, radius]).
func ApodisedCap[T Float](theta, radius, width T) (T, error) {
	t := float64(theta)
	if !isFinite(theta) || t < 0 || t > math.Pi {
		return 0, maskBad("theta", "must be in [0, pi] radians")
	}
	r, w, err := maskCapValid(radius, width)
	if err != nil {
		return 0, err
	}
	return T(maskCapValue(t, r, w)), nil
}

// ApodisedCapWorkLen gives the length of the work slice of ApodisedCapSpectrum.
func ApodisedCapWorkLen(top int) int { return 2*(2*top+32) + 2*(top+1) }

// ApodisedCapSpectrum fills out[0..=top] with the spectrum W(l) of the apodised cap mask.
// work has length ApodisedCapWorkLen(top). Errors: InvalidInputError naming top (<= 2046), radius
// or width; LengthError naming out or work.
func ApodisedCapSpectrum[T Float](radius, width T, top int, work []float64, out []T) error {
	if top < 0 || top > 2*maskTopMax {
		return maskBad("top", "must be at most 2046")
	}
	r, wd, err := maskCapValid(radius, width)
	if err != nil {
		return err
	}
	if err := maskLength("out", len(out), top+1); err != nil {
		return err
	}
	if err := maskLength("work", len(work), ApodisedCapWorkLen(top)); err != nil {
		return err
	}
	nodes := 2*top + 32
	xs, ws := work[:nodes], work[nodes:2*nodes]
	acc, column := work[2*nodes:2*nodes+top+1], work[2*nodes+top+1:]
	if err := GaussLegendreRings(xs, ws); err != nil {
		return err
	}
	for i := range acc {
		acc[i] = 0
	}
	for _, p := range [2][2]float64{{0, r - wd}, {r - wd, r}} {
		lo, hi := p[0], p[1]
		if hi <= lo {
			continue
		}
		mid, half := (hi+lo)/2, 0.5*(hi-lo)
		for i, x := range xs {
			theta := mid + half*x
			weight := half * ws[i] * math.Sin(theta) * maskCapValue(theta, r, wd)
			if err := LegendreColumn(0, math.Cos(theta), column); err != nil {
				return err
			}
			for l := range acc {
				acc[l] += float64(weight * column[l])
			}
		}
	}
	for l := range out {
		a := 2 * math.Pi * acc[l]
		out[l] = T(a * a / (2*float64(l) + 1))
	}
	return nil
}
