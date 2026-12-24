package sht

import "math/bits"

// Real maps on complete spherical ring grids (src/transform.rs). Coefficients use nonnegative
// orders, order first, then degree. The imaginary part at order zero must be zero. Sample errors
// are independent. The exact uncertainty paths square the Legendre kernels ring by ring, in
// O(top^3) work on a grid with O(top) rings. Fourier kernel squares use doubled frequencies.

// RingsKind names a ring family.
type RingsKind int

// The ring families.
const (
	// RingsGaussLegendre has Gauss-Legendre nodes, north first.
	RingsGaussLegendre RingsKind = iota
	// RingsClenshawCurtis has Clenshaw-Curtis nodes, including both poles.
	RingsClenshawCurtis
	// RingsFejer has Fejer midpoint nodes, with neither pole.
	RingsFejer
	// RingsDriscollHealy has Driscoll-Healy nodes, including only the north pole.
	RingsDriscollHealy
)

// Rings is the Rust type Rings: a ring family and the number of rings.
type Rings struct {
	// Kind is the ring family.
	Kind RingsKind
	// Count is the number of rings.
	Count int
}

// NewGaussLegendre is the Rust variant Rings::GaussLegendre(n).
func NewGaussLegendre(n int) Rings { return Rings{Kind: RingsGaussLegendre, Count: n} }

// NewClenshawCurtis is the Rust variant Rings::ClenshawCurtis(n).
func NewClenshawCurtis(n int) Rings { return Rings{Kind: RingsClenshawCurtis, Count: n} }

// NewFejer is the Rust variant Rings::Fejer(n).
func NewFejer(n int) Rings { return Rings{Kind: RingsFejer, Count: n} }

// NewDriscollHealy is the Rust variant Rings::DriscollHealy(n).
func NewDriscollHealy(n int) Rings { return Rings{Kind: RingsDriscollHealy, Count: n} }

// Grid is the Rust type Grid, a complete grid. Ring samples have longitude 2 pi j / Longitudes.
type Grid struct {
	// Rings is the ring family and count.
	Rings Rings
	// Longitudes is the number of samples on each ring.
	Longitudes int
}

func packedCount(top int) (int, error) {
	if top < 0 || top > MaxDegree {
		return 0, invalid("top", "must not exceed MAX_DEGREE")
	}
	return (top + 1) * (top + 2) / 2, nil
}

func packedOffset(top, m int) int { return m * (2*top + 3 - m) / 2 }

func nextPowerOfTwo(x int) int { return 1 << bits.Len(uint(x-1)) }

func (g Grid) dimensions(top int) (rings, longitudes int, err error) {
	if _, err := packedCount(top); err != nil {
		return 0, 0, err
	}
	r, minimum := g.Rings.Count, 2*(top+1)
	if g.Rings.Kind == RingsGaussLegendre {
		minimum = top + 1
	}
	if r < minimum || r > 65535 || g.Longitudes <= 2*top || g.Longitudes > 65535 {
		return 0, 0, invalid("grid",
			"need top+1 Gauss or 2*(top+1) equiangular rings, 2*top+1 longitudes; counts <= 65535")
	}
	return r, g.Longitudes, nil
}

// ScratchLen is the Rust method Grid::scratch_len. It tells how many work slots a transform needs
// for a grid and a top degree. Call it before you make the scratch buffer.
//
// It gives the number of real scratch slots that either transform needs, with or without
// uncertainty, as a count of slots with no unit. The rule is 2*rings + top+1 + 2*n +
// 4*nextPowerOfTwo(2*n-1) + 9*(top+1) + 6*rings + 2*rings*(top+1), where n is Longitudes. The
// last terms hold the tables of the start factors and of one order, the start values of all
// rings, and the sums of all rings.
//
// It returns an InvalidInputError that names "top" or "grid" for an unsupported degree or grid.
func (g Grid) ScratchLen(top int) (int, error) {
	r, n, err := g.dimensions(top)
	if err != nil {
		return 0, err
	}
	return 2*r + top + 1 + 2*n + 4*nextPowerOfTwo(2*n-1) + 3*(top+1) + 6*(top+1) +
		6*r + 2*r*(top+1), nil
}

// CoefficientIndex is the Rust function coefficient_index. It tells where the coefficient of one
// degree and one order sits in the coefficient array of a real map.
//
// The index of degree l and order m in order-first triangular storage is
// m*(2*top+3-m)/2 + l - m. It has no unit.
//
// It returns an InvalidInputError that names "top", "l" or "m" when the degree limit or
// 0 <= m <= l <= top fails.
func CoefficientIndex(top int, l int, m int) (int, error) {
	if _, err := packedCount(top); err != nil {
		return 0, err
	}
	if l < 0 || l > top {
		return 0, invalid("l", "must not exceed top")
	}
	if m < 0 || m > l {
		return 0, invalid("m", "must not exceed l")
	}
	return packedOffset(top, m) + l - m, nil
}

// SynthesisAt is the Rust function synthesis_at. It gives the value of a map at one point on the
// sphere, from its coefficients. Use it for a single place. For a whole grid use Synthesis.
//
// It evaluates the real sum a_l0 Y_l0 + 2 Re(a_lm Y_lm) over the positive orders, with the
// longitude in radians and the cosine of the colatitude (unitless). The result has the unit of the
// coefficients.
//
// It returns an InvalidInputError that names "top", "coefficients", "longitude" or "cosine" for
// invalid input, and a LengthError that names "coefficients".
func SynthesisAt[T Float](coefficients []Complex[T], top int, longitude T, cosine T) (T, error) {
	if err := coefficientsValid(coefficients, top); err != nil {
		return 0, err
	}
	if !isFinite(longitude) {
		return 0, invalid("longitude", "must be finite")
	}
	if !isFinite(cosine) || cosine < -1 || cosine > 1 {
		return 0, invalid("cosine", "must be finite and in [-1, 1]")
	}
	value := T(0)
	sine, cosineLongitude := sinCos(longitude)
	step := NewComplex(cosineLongitude, sine)
	turn := NewComplex[T](1, 0)
	for m := 0; m <= top; m++ {
		s, c := turn.Im, turn.Re
		factor := T(1)
		if m != 0 {
			factor = fftNumber[T](2)
		}
		for l := m; l <= top; l++ {
			a := coefficients[packedOffset(top, m)+l-m]
			p, err := LegendreValue(m, l, cosine)
			if err != nil {
				return 0, err
			}
			value += T(T(factor*p) * (T(a.Re*c) - T(a.Im*s)))
		}
		turn = turn.Mul(step)
	}
	return value, nil
}

func lengthMatches(name string, found, expected int) error {
	return lengthIs(name, found, expected)
}

func validateTransform[T Float](grid Grid, top, mapLen int, scratch []T) (r, n int, err error) {
	r, n, err = grid.dimensions(top)
	if err != nil {
		return 0, 0, err
	}
	if err := lengthMatches("map", mapLen, r*n); err != nil {
		return 0, 0, err
	}
	expected, err := grid.ScratchLen(top)
	if err != nil {
		return 0, 0, err
	}
	if len(scratch) < expected {
		return 0, 0, &LengthError{Name: "scratch", Expected: expected, Found: len(scratch)}
	}
	return r, n, nil
}

// scratchParts is the split of the scratch slice that the transforms use.
type scratchParts[T Float] struct {
	z, w, column, fourier, work []T
}

func splitScratch[T Float](scratch []T, r, n, top int) scratchParts[T] {
	var s scratchParts[T]
	s.z, scratch = scratch[:r], scratch[r:]
	s.w, scratch = scratch[:r], scratch[r:]
	s.column, scratch = scratch[:top+1], scratch[top+1:]
	s.fourier, s.work = scratch[:2*n], scratch[2*n:]
	return s
}

// Synthesis is the Rust function synthesis. It builds a real map on a ring grid from its
// coefficients. Use it to see the field that the coefficients describe.
//
// It writes a real map, ring by ring from the north, with a private FFT for each ring. The map has
// the unit of the coefficients. Work is O(rings^2 + rings*top^2 + rings*n log n). Scratch needs
// Grid.ScratchLen slots. Equiangular grids need 2*(top+1) rings; Gauss-Legendre needs top+1. Each
// grid needs 2*top+1 longitudes or more.
//
// It returns an InvalidInputError that names "coefficients", "top" or "grid", and a LengthError
// that names "coefficients", "map" or "scratch". Validation leaves the map unchanged.
func Synthesis[T Float](coefficients []Complex[T], top int, grid Grid, mapValue []T, scratch []T) error {
	if err := coefficientsValid(coefficients, top); err != nil {
		return err
	}
	r, n, err := validateTransform(grid, top, len(mapValue), scratch)
	if err != nil {
		return err
	}
	s := splitScratch(scratch, r, n, top)
	if err := RingWeights(grid.Rings, s.z, s.w); err != nil {
		return err
	}
	for ring, x := range s.z {
		s.fourier = s.fourier[:2*n]
		clear(s.fourier)
		for m := 0; m <= top; m++ {
			p := s.column[:top+1-m]
			if err := LegendreColumn(m, x, p); err != nil {
				return err
			}
			v := orderSum(coefficients[packedOffset(top, m):], p)
			fftSet(s.fourier, m, v)
			if m > 0 {
				fftSet(s.fourier, n-m, NewComplex(v.Re, -v.Im))
			}
		}
		fftTransform(s.fourier, s.work, true)
		row := mapValue[ring*n : (ring+1)*n]
		for j := range row {
			row[j] = fftGet(s.fourier, j).Re
		}
	}
	return nil
}

func orderSum[T Float](coefficients []Complex[T], p []T) Complex[T] {
	v := NewComplex[T](0, 0)
	for i, pv := range p {
		a := coefficients[i]
		v = v.Add(NewComplex(T(a.Re*pv), T(a.Im*pv)))
	}
	return v
}

// Analysis is the Rust function analysis. It finds the coefficients of a real map that you
// measured on a ring grid. Use it to learn which wave patterns the map holds.
//
// It integrates a real map against conjugate harmonics with its ring weights. The coefficients
// have the unit of the map. The FFT and Legendre work and the scratch size are the same as for
// Synthesis. Gauss-Legendre needs at least top+1 rings. Each equiangular grid needs at least
// 2*(top+1) rings. All grids need at least 2*top+1 longitudes.
//
// It returns an InvalidInputError that names "map", "top" or "grid", and a LengthError that names
// "map", "coefficients" or "scratch". Validation leaves the coefficients unchanged.
func Analysis[T Float](mapValue []T, grid Grid, top int, coefficients []Complex[T], scratch []T) error {
	r, n, err := validateTransform(grid, top, len(mapValue), scratch)
	if err != nil {
		return err
	}
	count, err := packedCount(top)
	if err != nil {
		return err
	}
	if err := lengthMatches("coefficients", len(coefficients), count); err != nil {
		return err
	}
	for _, v := range mapValue {
		if !isFinite(v) {
			return invalid("map", "must be finite")
		}
	}
	s := splitScratch(scratch, r, n, top)
	if err := RingWeights(grid.Rings, s.z, s.w); err != nil {
		return err
	}
	clear(coefficients)
	for ring, x := range s.z {
		row := mapValue[ring*n : (ring+1)*n]
		for j, v := range row {
			fftSet(s.fourier, j, NewComplex(v, 0))
		}
		fftTransform(s.fourier, s.work, false)
		weight := ringFactor(s.w[ring], n)
		for m := 0; m <= top; m++ {
			p := s.column[:top+1-m]
			if err := LegendreColumn(m, x, p); err != nil {
				return err
			}
			addOrder(coefficients[packedOffset(top, m):], p, fftGet(s.fourier, m), weight, m)
		}
	}
	return nil
}

// ringFactor gives weight * 2 pi / n in type T.
func ringFactor[T Float](weight T, n int) T {
	return T(weight*fromF64[T](2*3.14159265358979323846)) / fftNumber[T](n)
}

func addOrder[T Float](coefficients []Complex[T], p []T, v Complex[T], weight T, m int) {
	for i, pv := range p {
		scale := T(pv * weight)
		im := T(0)
		if m != 0 {
			im = T(v.Im * scale)
		}
		coefficients[i] = coefficients[i].Add(NewComplex(T(v.Re*scale), im))
	}
}

func sampleDeviations[T Float](stdDev []T, expected int) error {
	if len(stdDev) != 1 && len(stdDev) != expected {
		return &LengthError{Name: "std_dev", Expected: expected, Found: len(stdDev)}
	}
	for _, x := range stdDev {
		if !isFinite(x) || x < 0 {
			return invalid("std_dev", "must be finite and nonnegative")
		}
	}
	return nil
}

func deviationOf[T Float](stdDev []T, i int) T {
	if len(stdDev) == 1 {
		i = 0
	}
	if i < 0 || i >= len(stdDev) {
		return 0
	}
	return stdDev[i]
}

// SynthesisU is the Rust function synthesis_u. It builds a real map like Synthesis and also gives
// the standard uncertainty of each map value. Use it when your coefficients have known errors.
//
// It synthesizes the values and the exact standard uncertainties for independent coefficient
// errors. stdDev has one entry for all parts, or interleaved real and imaginary entries for each
// coefficient, in the unit of the coefficients. The imaginary order-zero entries have no effect.
// The values have the same bits as Synthesis. The Legendre squares cost O(rings*top^2). The
// Fourier squares use doubled frequencies. A negative variance from roundoff is clipped to zero.
// The uncertainty has the unit of the map.
//
// It returns the errors of Synthesis, an InvalidInputError that names "std_dev" for invalid
// deviations, and a LengthError that names "std_dev" or "uncertainty" for a wrong length.
// Validation leaves the outputs unchanged.
func SynthesisU[T Float](
	coefficients []Complex[T], stdDev []T, top int, grid Grid,
	mapValue []T, uncertainty []T, scratch []T,
) error {
	count, err := packedCount(top)
	if err != nil {
		return err
	}
	if err := sampleDeviations(stdDev, 2*count); err != nil {
		return err
	}
	if err := lengthMatches("uncertainty", len(uncertainty), len(mapValue)); err != nil {
		return err
	}
	if err := Synthesis(coefficients, top, grid, mapValue, scratch); err != nil {
		return err
	}
	r, n, err := grid.dimensions(top)
	if err != nil {
		return err
	}
	s := splitScratch(scratch, r, n, top)
	for ring, x := range s.z {
		clear(s.fourier)
		constant := T(0)
		for m := 0; m <= top; m++ {
			p := s.column[:top+1-m]
			if err := LegendreColumn(m, x, p); err != nil {
				return err
			}
			constant += kernelSquares(s.fourier, p, stdDev, top, m, n)
		}
		fftSet(s.fourier, 0, fftGet(s.fourier, 0).Add(NewComplex(constant, 0)))
		fftTransform(s.fourier, s.work, true)
		row := uncertainty[ring*n : (ring+1)*n]
		for j := range row {
			row[j] = nonnegativeRoot(fftGet(s.fourier, j).Re)
		}
	}
	return nil
}

func nonnegativeRoot[T Float](v T) T {
	if v > 0 {
		return sqrt(v)
	}
	return 0
}

// kernelSquares adds the squared kernels of order m to the Fourier slots and gives the part of
// the constant term.
func kernelSquares[T Float](fourier, p, stdDev []T, top, m, n int) T {
	var real, imaginary T
	for i, pv := range p {
		k := packedOffset(top, m) + i
		re := T(pv * deviationOf(stdDev, 2*k))
		im := T(pv * deviationOf(stdDev, 2*k+1))
		real += T(re * re)
		imaginary += T(im * im)
	}
	if m == 0 {
		return real
	}
	v := NewComplex(real-imaginary, 0)
	k := (2 * m) % n
	fftSet(fourier, k, fftGet(fourier, k).Add(v))
	k = (n - k) % n
	fftSet(fourier, k, fftGet(fourier, k).Add(v))
	return T(fftNumber[T](2) * (real + imaginary))
}

// AnalysisU is the Rust function analysis_u. It finds the coefficients of a real map like
// Analysis and also gives their variances and covariances. Use it when your map values have known
// errors.
//
// It analyzes the values and gives the exact variances of the real and imaginary parts and their
// covariance. stdDev has one entry for all map samples, or one entry for each sample, in the unit
// of the map. The errors of different samples are independent. The values have the bits of
// Analysis. The Legendre squares cost O(rings*top^2); the Fourier squares use doubled
// frequencies. A negative variance from roundoff is clipped to zero. The covariance is bounded by
// the product of the two standard uncertainties. The variances have the square of the unit of the
// map.
//
// It returns the errors of Analysis, an InvalidInputError that names "std_dev" for invalid
// deviations, and a LengthError that names "std_dev" or "variance" for a wrong length.
// Validation leaves the outputs unchanged.
func AnalysisU[T Float](
	mapValue []T, stdDev []T, grid Grid, top int,
	coefficients []Complex[T], variance []ComplexVariance[T], scratch []T,
) error {
	if err := sampleDeviations(stdDev, len(mapValue)); err != nil {
		return err
	}
	count, err := packedCount(top)
	if err != nil {
		return err
	}
	if err := lengthMatches("variance", len(variance), count); err != nil {
		return err
	}
	if err := Analysis(mapValue, grid, top, coefficients, scratch); err != nil {
		return err
	}
	r, n, err := grid.dimensions(top)
	if err != nil {
		return err
	}
	s := splitScratch(scratch, r, n, top)
	clear(variance)
	for ring, x := range s.z {
		for j := range n {
			d := deviationOf(stdDev, ring*n+j)
			fftSet(s.fourier, j, NewComplex(T(d*d), 0))
		}
		fftTransform(s.fourier, s.work, false)
		sum := fftGet(s.fourier, 0).Re
		weight := ringFactor(s.w[ring], n)
		for m := 0; m <= top; m++ {
			p := s.column[:top+1-m]
			if err := LegendreColumn(m, x, p); err != nil {
				return err
			}
			addVariance(variance[packedOffset(top, m):], p, sum, fftGet(s.fourier, (2*m)%n), weight, m)
		}
	}
	for i := range variance {
		bound := T(sqrt(variance[i].Re) * sqrt(variance[i].Im))
		variance[i].Covariance = min(max(variance[i].Covariance, -bound), bound)
	}
	return nil
}

func nonnegative[T Float](v T) T { return max(v, 0) }

func addVariance[T Float](variance []ComplexVariance[T], p []T, sum T, doubled Complex[T], weight T, m int) {
	for i, pv := range p {
		scale := T(pv * weight)
		scale = T(T(scale*scale) / fftNumber[T](2))
		v := &variance[i]
		v.Re += T(scale * nonnegative(sum+doubled.Re))
		if m > 0 {
			v.Im += T(scale * nonnegative(sum-doubled.Re))
			v.Covariance += T(scale * doubled.Im)
		}
	}
}

// The private interleaved Fourier transform. Bluestein reduces arbitrary lengths to radix two.

func fftNumber[T Float](n int) T { return fromF64[T](float64(n)) }

func fftGet[T Float](a []T, i int) Complex[T] {
	return NewComplex(a[2*i], a[2*i+1])
}

func fftSet[T Float](a []T, i int, v Complex[T]) {
	a[2*i] = v.Re
	a[2*i+1] = v.Im
}

func unitPhase[T Float](angle T) Complex[T] {
	s, c := sinCos(angle)
	return NewComplex(c, s)
}

func fftReverse[T Float](a []T) {
	n := len(a) / 2
	j := 0
	for i := 1; i < n; i++ {
		bit := n / 2
		for j&bit != 0 {
			j ^= bit
			bit /= 2
		}
		j ^= bit
		if i < j {
			x, y := fftGet(a, i), fftGet(a, j)
			fftSet(a, i, y)
			fftSet(a, j, x)
		}
	}
}

func fftRadix[T Float](a []T, inverse bool) {
	n := len(a) / 2
	fftReverse(a)
	sign := -1.0
	if inverse {
		sign = 1.0
	}
	for width := 2; width <= n; width *= 2 {
		step := unitPhase(fromF64[T](sign*(2*3.14159265358979323846)) / fftNumber[T](width))
		for start := 0; start < n; start += width {
			w := NewComplex[T](1, 0)
			for k := 0; k < width/2; k++ {
				x := fftGet(a, start+k)
				y := fftGet(a, start+k+width/2).Mul(w)
				fftSet(a, start+k, x.Add(y))
				fftSet(a, start+k+width/2, x.Sub(y))
				w = w.Mul(step)
			}
		}
	}
	if inverse {
		scale := fftNumber[T](n)
		for i := range a {
			a[i] = a[i] / scale
		}
	}
}

func chirp[T Float](sign float64, j, n int) Complex[T] {
	angle := T(T(fromF64[T](sign*3.14159265358979323846)*fftNumber[T]((j*j)%(2*n)))) / fftNumber[T](n)
	return unitPhase(angle)
}

// fftTransform is the unnormalised transform, with positive sign for the inverse.
func fftTransform[T Float](data, work []T, inverse bool) {
	n := len(data) / 2
	if n&(n-1) == 0 {
		fftRadix(data, inverse)
		if inverse {
			for i := range data {
				data[i] = T(data[i] * fftNumber[T](n))
			}
		}
		return
	}
	p := nextPowerOfTwo(2*n - 1)
	a, b := work[:2*p], work[2*p:4*p]
	clear(a)
	clear(b)
	sign := -1.0
	if inverse {
		sign = 1.0
	}
	for j := range n {
		w := chirp[T](sign, j, n)
		fftSet(a, j, fftGet(data, j).Mul(w))
		conjugate := NewComplex(w.Re, -w.Im)
		fftSet(b, j, conjugate)
		if j > 0 {
			fftSet(b, p-j, conjugate)
		}
	}
	fftRadix(a, false)
	fftRadix(b, false)
	for j := range p {
		fftSet(a, j, fftGet(a, j).Mul(fftGet(b, j)))
	}
	fftRadix(a, true)
	for j := range n {
		fftSet(data, j, fftGet(a, j).Mul(chirp[T](sign, j, n)))
	}
}
