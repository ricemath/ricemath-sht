package sht

// Vector harmonics, gradient, divergence, vertical curl, Laplacian and Gaussian smoothing on the
// sphere (src/vector/mod.rs). A scalar field has coefficients in the layout of CoefficientIndex.
// The spin-1 field v_n - i v_e has coefficients sqrt(l(l+1)) (S_lm + i T_lm) / R, where
// v = grad S + r x grad T. Maps have 12 nSide^2 values in the order of the Rust crate; north and
// east are the two components. Sums run in float64; results are rounded to T.

import "math"

const vectorLimit = 4096

func vecInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func vecExact(name string, found, expected int) error {
	if found != expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

func vecAtLeast(name string, found, expected int) error {
	if found < expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

func vecScalarLen(top int) int { return (top + 1) * (top + 2) / 2 }

func vecCheckTop(top int) error {
	if top < 0 || top > vectorLimit {
		return vecInvalid("top", "exceeds supported degree")
	}
	return nil
}

func vecCheckRadius[T Float](radius T) error {
	if !isFinite(radius) || radius <= 0 {
		return vecInvalid("radius", "must be finite and positive")
	}
	return nil
}

func vecCheckSide(nSide int) error {
	if nSide < 1 || nSide > vectorLimit {
		return vecInvalid("n_side", "must be from 1 to 4096")
	}
	return nil
}

func vecCheckScalar[T Float](c []Complex[T], top int, name string) error {
	if err := vecExact(name, len(c), vecScalarLen(top)); err != nil {
		return err
	}
	for _, v := range c {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return vecInvalid(name, "must be finite")
		}
	}
	for l := 0; l <= top; l++ {
		i, err := CoefficientIndex(top, l, 0)
		if err != nil {
			return err
		}
		if c[i].Im != 0 {
			return vecInvalid(name, "order 0 must have no imaginary part")
		}
	}
	return nil
}

// VectorWorkLen gives the length of VectorBuffers.Work: 2 (12 nSide^2 + (top+1)^2).
func VectorWorkLen(top, nSide int) int { return 2 * (12*nSide*nSide + (top+1)*(top+1)) }

// VectorBuffers holds the work buffers of the vector functions (the Rust struct VectorBuffers).
type VectorBuffers[T Float] struct {
	// Work has at least VectorWorkLen values.
	Work []Complex[T]
	// Scratch has at least SpinScratchLen values.
	Scratch []T
}

// Wind holds the north and east components of a vector map (the Rust struct Wind).
type Wind[T Float] struct {
	// North is the north component, one value for each pixel.
	North []T
	// East is the east component, one value for each pixel.
	East []T
}

func vecKappa(l int) float64 { return math.Sqrt(float64(l) * (float64(l) + 1)) }

func vecSign(m int) float64 {
	if m%2 == 0 {
		return 1
	}
	return -1
}

func vecPut[T Float](a []Complex[T], i int, re, im float64) { a[i] = Complex[T]{Re: T(re), Im: T(im)} }

func vecGet[T Float](a []Complex[T], i int) (float64, float64) {
	return float64(a[i].Re), float64(a[i].Im)
}

func vecCheckSynthesis[T Float](gradient, curl []Complex[T], hasCurl bool, top int, radius T, nSide int, north, east []T, b VectorBuffers[T]) error {
	if err := vecCheckTop(top); err != nil {
		return err
	}
	if err := vecCheckSide(nSide); err != nil {
		return err
	}
	if err := vecCheckRadius(radius); err != nil {
		return err
	}
	if err := vecCheckScalar(gradient, top, "gradient"); err != nil {
		return err
	}
	if hasCurl {
		if err := vecCheckScalar(curl, top, "curl"); err != nil {
			return err
		}
	}
	pixels := 12 * nSide * nSide
	if err := vecExact("north", len(north), pixels); err != nil {
		return err
	}
	if err := vecExact("east", len(east), pixels); err != nil {
		return err
	}
	if err := vecAtLeast("work", len(b.Work), VectorWorkLen(top, nSide)); err != nil {
		return err
	}
	if err := vecAtLeast("scratch", len(b.Scratch), SpinScratchLen(top)); err != nil {
		return err
	}
	return nil
}

func vecSynthesize[T Float](gradient, curl []Complex[T], hasCurl bool, top int, radius T, nSide int, north, east []T, b VectorBuffers[T]) error {
	if err := vecCheckSynthesis(gradient, curl, hasCurl, top, radius, nSide, north, east, b); err != nil {
		return err
	}
	pixels := 12 * nSide * nSide
	r := float64(radius)
	count := (top + 1) * (top + 1)
	spin, field := b.Work[:count], b.Work[count:count+pixels]
	for i := range spin {
		spin[i] = Complex[T]{}
	}
	for l := 1; l <= top; l++ {
		k := vecKappa(l) / r
		for m := 0; m <= l; m++ {
			ci, err := CoefficientIndex(top, l, m)
			if err != nil {
				return err
			}
			gr, gi := vecGet(gradient, ci)
			cr, cim := 0.0, 0.0
			if hasCurl {
				cr, cim = vecGet(curl, ci)
			}
			pos, err := SpinCoefficientIndex(top, l, int32(m))
			if err != nil {
				return err
			}
			neg, err := SpinCoefficientIndex(top, l, -int32(m))
			if err != nil {
				return err
			}
			vecPut(spin, pos, k*(gr-cim), k*(gi+cr))
			s := vecSign(m) * k
			vecPut(spin, neg, s*(gr+cim), s*(cr-gi))
		}
	}
	if err := SpinSynthesis(1, spin, top, nSide, field, b.Scratch); err != nil {
		return err
	}
	for i, f := range field {
		north[i] = f.Re
		east[i] = T(0) - f.Im
	}
	return nil
}

// VectorSynthesis makes the wind map v = grad S + r x grad T from the coefficients of S
// (gradient) and T (curl) on a sphere of the given radius. Units: the unit of a coefficient
// divided by the unit of radius. Errors: InvalidInputError naming top (> 4096), nSide (not in
// 1..=4096), radius (not finite and positive), gradient or curl (not finite, or order 0 with an
// imaginary part); LengthError naming gradient, curl, north, east, work or scratch.
func VectorSynthesis[T Float](gradient, curl []Complex[T], top int, radius T, nSide int, north, east []T, buffers VectorBuffers[T]) error {
	return vecSynthesize(gradient, curl, true, top, radius, nSide, north, east, buffers)
}

// GradientField makes the gradient of a scalar field with the coefficients given. Errors as
// VectorSynthesis, without curl.
func GradientField[T Float](coefficients []Complex[T], top int, radius T, nSide int, north, east []T, buffers VectorBuffers[T]) error {
	return vecSynthesize(coefficients, nil, false, top, radius, nSide, north, east, buffers)
}

<<<<<<< HEAD
//nolint:gocyclo,funlen // two passes validate every result before writing any output
func vecDecompose[T Float](wind Wind[T], nSide, top int, radius T, iterations int, gradient, curl []Complex[T], wantGrad, wantCurl, laplace bool, b VectorBuffers[T]) error {
=======
func vecCheckDecomposition[T Float](wind Wind[T], nSide, top int, radius T, gradient, curl []Complex[T], wantGrad, wantCurl bool, b VectorBuffers[T]) error {
>>>>>>> 8df483c4ebe3a8c687e6e4abb832cdb4a4fa6573
	if err := vecCheckTop(top); err != nil {
		return err
	}
	if err := vecCheckSide(nSide); err != nil {
		return err
	}
	if err := vecCheckRadius(radius); err != nil {
		return err
	}
	pixels := 12 * nSide * nSide
	if err := vecExact("north", len(wind.North), pixels); err != nil {
		return err
	}
	if err := vecExact("east", len(wind.East), pixels); err != nil {
		return err
	}
	if wantGrad {
		if err := vecExact("gradient", len(gradient), vecScalarLen(top)); err != nil {
			return err
		}
	}
	if wantCurl {
		if err := vecExact("curl", len(curl), vecScalarLen(top)); err != nil {
			return err
		}
	}
	if err := vecAtLeast("work", len(b.Work), VectorWorkLen(top, nSide)); err != nil {
		return err
	}
	if err := vecAtLeast("scratch", len(b.Scratch), SpinScratchLen(top)); err != nil {
		return err
	}
	for i := 0; i < pixels; i++ {
		if !isFinite(wind.North[i]) || !isFinite(wind.East[i]) {
			return vecInvalid("north", "north and east must be finite")
		}
	}
	return nil
}

func vecDecompose[T Float](wind Wind[T], nSide, top int, radius T, iterations int, gradient, curl []Complex[T], wantGrad, wantCurl, laplace bool, b VectorBuffers[T]) error {
	if err := vecCheckDecomposition(wind, nSide, top, radius, gradient, curl, wantGrad, wantCurl, b); err != nil {
		return err
	}
	pixels := 12 * nSide * nSide
	r := float64(radius)
	count := (top + 1) * (top + 1)
	field := b.Work[:pixels]
	residual := b.Work[pixels : 2*pixels]
	spin := b.Work[2*pixels : 2*pixels+count]
	delta := b.Work[2*pixels+count : 2*pixels+2*count]
	for i := range field {
		field[i] = Complex[T]{Re: wind.North[i], Im: T(0) - wind.East[i]}
	}
	rb := RefineBuffers[T]{Residual: residual, Delta: delta, Scratch: b.Scratch}
	if err := SpinAnalysisRefined(1, field, nSide, top, iterations, spin, rb); err != nil {
		return err
	}
<<<<<<< HEAD
	for pass := 0; pass < 2; pass++ {
		for l := 0; l <= top; l++ {
			k := 0.0
			if l != 0 {
				k = r / vecKappa(l)
=======
	return vecRecover(spin, top, r, gradient, curl, wantGrad, wantCurl, laplace)
}

func vecRecover[T Float](spin []Complex[T], top int, r float64, gradient, curl []Complex[T], wantGrad, wantCurl, laplace bool) error {
	for l := 0; l <= top; l++ {
		k := 0.0
		if l != 0 {
			k = r / vecKappa(l)
		}
		factor := 1.0
		if laplace {
			factor = -float64(l) * (float64(l) + 1) / (r * r)
		}
		for m := 0; m <= l; m++ {
			m32 := vecOrder(m)
			pos, err := SpinCoefficientIndex(top, l, m32)
			if err != nil {
				return err
>>>>>>> 8df483c4ebe3a8c687e6e4abb832cdb4a4fa6573
			}
			factor := 1.0
			if laplace {
				factor = -float64(l) * (float64(l) + 1) / (r * r)
			}
			for m := 0; m <= l; m++ {
				m32 := vecOrder(m)
				pos, err := SpinCoefficientIndex(top, l, m32)
				if err != nil {
					return err
				}
				neg, err := SpinCoefficientIndex(top, l, -m32)
				if err != nil {
					return err
				}
				ar, ai := vecGet(spin, pos)
				br, bi := vecGet(spin, neg)
				s := vecSign(m)
				gr, gi := (ar+s*br)/2, (ai-s*bi)/2
				dr, di := (ar-s*br)/2, (ai+s*bi)/2
				at, err := CoefficientIndex(top, l, m)
				if err != nil {
					return err
				}
				im := func(x float64) float64 {
					if m == 0 {
						return 0
					}
					return x
				}
				grRe, grIm := factor*k*gr, factor*k*im(gi)
				cuRe, cuIm := factor*k*di, -factor*k*im(dr)
				if pass == 0 {
					if !isFinite(grRe) || !isFinite(grIm) || !isFinite(cuRe) || !isFinite(cuIm) {
						return &OverflowError{Function: "vector_analysis"}
					}
					continue
				}
				if wantGrad {
					vecPut(gradient, at, grRe, grIm)
				}
				if wantCurl {
					vecPut(curl, at, cuRe, cuIm)
				}
			}
		}
	}
	return nil
}

// VectorAnalysis splits a wind map into the coefficients of S (gradient) and T (curl), with
// iterations repeats of the refinement. Errors: InvalidInputError as VectorSynthesis, and naming
// north when a wind value is not finite; LengthError naming north, east, gradient, curl, work or
// scratch.
func VectorAnalysis[T Float](wind Wind[T], nSide, top int, radius T, iterations int, gradient, curl []Complex[T], buffers VectorBuffers[T]) error {
	return vecDecompose(wind, nSide, top, radius, iterations, gradient, curl, true, true, false, buffers)
}

// Divergence gives the coefficients of the divergence of a wind map. Errors as VectorAnalysis.
func Divergence[T Float](wind Wind[T], nSide, top int, radius T, iterations int, out []Complex[T], buffers VectorBuffers[T]) error {
	return vecDecompose(wind, nSide, top, radius, iterations, out, nil, true, false, true, buffers)
}

// VerticalCurl gives the coefficients of the vertical component of the curl of a wind map.
// Errors as VectorAnalysis.
func VerticalCurl[T Float](wind Wind[T], nSide, top int, radius T, iterations int, out []Complex[T], buffers VectorBuffers[T]) error {
	return vecDecompose(wind, nSide, top, radius, iterations, nil, out, false, true, true, buffers)
}

type vecKind int

const (
	vecLaplacian vecKind = iota
	vecInverse
	vecSmooth
)

func vecFactor(kind vecKind, sigma float64, l int, r float64) float64 {
	eigen := float64(l) * (float64(l) + 1)
	switch kind {
	case vecLaplacian:
		return -eigen / (r * r)
	case vecInverse:
		if l == 0 {
			return 0
		}
		return -(r * r) / eigen
	case vecSmooth:
		return math.Exp(-eigen * sigma * sigma / (2 * r * r))
	}
	return 1
}

<<<<<<< HEAD
//nolint:gocyclo // two passes validate every result before writing any output
=======
func vecCheckVariance[T Float](stdDev []T, uncertainty []ComplexVariance[T], n int) error {
	if len(stdDev) != 1 {
		if err := vecExact("std_dev", len(stdDev), 2*n); err != nil {
			return err
		}
	}
	for _, x := range stdDev {
		if !isFinite(x) || x < 0 {
			return vecInvalid("std_dev", "must be finite and nonnegative")
		}
	}
	return vecExact("uncertainty", len(uncertainty), n)
}

func vecVariance[T Float](stdDev []T, i, m int, f float64) ComplexVariance[T] {
	var a, b float64
	if len(stdDev) == 1 {
		a, b = float64(stdDev[0])*f, float64(stdDev[0])*f
	} else {
		a, b = float64(stdDev[2*i])*f, float64(stdDev[2*i+1])*f
	}
	v := ComplexVariance[T]{Re: T(a * a)}
	if m != 0 {
		v.Im = T(b * b)
	}
	return v
}

>>>>>>> 8df483c4ebe3a8c687e6e4abb832cdb4a4fa6573
func vecDiagonal[T Float](c []Complex[T], stdDev []T, uncertainty []ComplexVariance[T], withVar bool, top int, radius T, kind vecKind, sigma float64) error {
	if err := vecCheckTop(top); err != nil {
		return err
	}
	if err := vecCheckRadius(radius); err != nil {
		return err
	}
	if kind == vecSmooth && (math.IsInf(sigma, 0) || math.IsNaN(sigma) || sigma < 0) {
		return vecInvalid("sigma", "must be finite and not negative")
	}
	if err := vecCheckScalar(c, top, "coefficients"); err != nil {
		return err
	}
	if withVar {
		if err := vecCheckVariance(stdDev, uncertainty, len(c)); err != nil {
			return err
		}
	}
	r := float64(radius)
<<<<<<< HEAD
	for pass := 0; pass < 2; pass++ {
		for l := 0; l <= top; l++ {
			f := vecFactor(kind, sigma, l, r)
			for m := 0; m <= l; m++ {
				i, err := CoefficientIndex(top, l, m)
				if err != nil {
					return err
				}
				re, im := vecGet(c, i)
				newRe, newIm := f*re, f*im
				var a, b float64
				if withVar {
					if len(stdDev) == 1 {
						a, b = float64(stdDev[0])*f, float64(stdDev[0])*f
					} else {
						a, b = float64(stdDev[2*i])*f, float64(stdDev[2*i+1])*f
					}
				}
				if pass == 0 {
					if !isFinite(newRe) || !isFinite(newIm) || !isFinite(a*a) || !isFinite(b*b) {
						return &OverflowError{Function: "laplacian"}
					}
					continue
				}
				vecPut(c, i, newRe, newIm)
				if withVar {
					v := ComplexVariance[T]{Re: T(a * a)}
					if m != 0 {
						v.Im = T(b * b)
					}
					uncertainty[i] = v
				}
=======
	for l := 0; l <= top; l++ {
		f := vecFactor(kind, sigma, l, r)
		for m := 0; m <= l; m++ {
			i, err := CoefficientIndex(top, l, m)
			if err != nil {
				return err
			}
			re, im := vecGet(c, i)
			vecPut(c, i, f*re, f*im)
			if withVar {
				v := vecVariance(stdDev, i, m, f)
				uncertainty[i] = v
>>>>>>> 8df483c4ebe3a8c687e6e4abb832cdb4a4fa6573
			}
		}
	}

	return nil
}

// Laplacian multiplies each coefficient of degree l by -l(l+1)/radius^2, in place. Errors:
// InvalidInputError naming top, radius or coefficients; LengthError naming coefficients.
func Laplacian[T Float](coefficients []Complex[T], top int, radius T) error {
	return vecDiagonal(coefficients, nil, nil, false, top, radius, vecLaplacian, 0)
}

// InverseLaplacian undoes Laplacian and sets degree 0 to zero, in place. Errors as Laplacian.
func InverseLaplacian[T Float](coefficients []Complex[T], top int, radius T) error {
	return vecDiagonal(coefficients, nil, nil, false, top, radius, vecInverse, 0)
}

// GaussianSmooth multiplies each coefficient of degree l by exp(-l(l+1) sigma^2 / (2 radius^2)),
// in place. sigma is a length in the unit of radius. Errors as Laplacian, and InvalidInputError
// naming sigma when it is negative or not finite.
func GaussianSmooth[T Float](coefficients []Complex[T], top int, radius, sigma T) error {
	return vecDiagonal(coefficients, nil, nil, false, top, radius, vecSmooth, float64(sigma))
}

// LaplacianU is Laplacian with uncertainty. stdDev has one value (for all parts) or 2 values for
// each coefficient. uncertainty gets the variances. Errors as Laplacian, and InvalidInputError
// naming std_dev (not finite or negative); LengthError naming std_dev or uncertainty.
func LaplacianU[T Float](coefficients []Complex[T], stdDev []T, top int, radius T, uncertainty []ComplexVariance[T]) error {
	return vecDiagonal(coefficients, stdDev, uncertainty, true, top, radius, vecLaplacian, 0)
}

// InverseLaplacianU is InverseLaplacian with uncertainty. Errors as LaplacianU.
func InverseLaplacianU[T Float](coefficients []Complex[T], stdDev []T, top int, radius T, uncertainty []ComplexVariance[T]) error {
	return vecDiagonal(coefficients, stdDev, uncertainty, true, top, radius, vecInverse, 0)
}

// GaussianSmoothU is GaussianSmooth with uncertainty. Errors as LaplacianU and GaussianSmooth.
func GaussianSmoothU[T Float](coefficients []Complex[T], stdDev []T, top int, radius, sigma T, uncertainty []ComplexVariance[T]) error {
	return vecDiagonal(coefficients, stdDev, uncertainty, true, top, radius, vecSmooth, float64(sigma))
}

// vecOrder narrows an order m with 0 <= m <= top to int32; the callers bound top by vecCheckTop.
func vecOrder(m int) int32 {
	if m < 0 || m > math.MaxInt32 {
		return 0
	}
	return int32(m & math.MaxInt32)
}
