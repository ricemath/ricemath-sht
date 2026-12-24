package sht

// Ports of tests/rings.rs. The ring_weights rows of values.tsv are replayed in both types.

import (
	"errors"
	"math"
	"testing"
)

func families(n int) []Rings {
	return []Rings{NewClenshawCurtis(n), NewFejer(n), NewDriscollHealy(n)}
}

// errName gives the input name of an InvalidInputError or a LengthError, or "other".
func errName(err error) string {
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	return "other"
}

func eps[T Float]() float64 { return float64(epsilon[T]()) }

func sameBits[T Float](a, b []T) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if math.Float64bits(float64(a[i])) != math.Float64bits(float64(b[i])) {
			return false
		}
	}
	return true
}

func ringsFromFixture(name string, n int) (Rings, error) {
	switch name {
	case "clenshaw_curtis":
		return NewClenshawCurtis(n), nil
	case "fejer":
		return NewFejer(n), nil
	case "driscoll_healy":
		return NewDriscollHealy(n), nil
	}
	return Rings{}, errors.New("unknown ring fixture " + name)
}

func replayRingWeights[T Float](t *testing.T) {
	t.Helper()
	rep := replayLists[T](t, "ring_weights", true,
		func(args []string) ([]T, error) {
			n, err := integer(args[1])
			if err != nil {
				return nil, err
			}
			rings, err := ringsFromFixture(args[0], n)
			if err != nil {
				return nil, err
			}
			z, w := make([]T, n), make([]T, n)
			return w, RingWeights(rings, z, w)
		},
		func(scale, _ float64) float64 { return 64 * eps[T]() * scale })
	if rep.rows != 12 {
		t.Fatalf("rows %d, want 12", rep.rows)
	}
	t.Logf("ring_weights %s: %s", typeName[T](), rep)
}

// Given the 12 ring_weights rows, when each is replayed in both types, then every weight is within
// 64 epsilon times the scale.
func TestEveryFixtureAgreesInBothTypes(t *testing.T) {
	replayRingWeights[float64](t)
	replayRingWeights[float32](t)
}

func qualityProperties[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []int{2, 4, 5, 7, 10, 17, 32, 65} {
		for _, rings := range families(n) {
			z, w := make([]T, n), make([]T, n)
			if err := RingWeights(rings, z, w); err != nil {
				t.Fatal(err)
			}
			for j := 1; j < n; j++ {
				if z[j-1] <= z[j] {
					t.Fatalf("%v: nodes not decreasing at %d", rings, j)
				}
			}
			for j, x := range z {
				turn := float64(j) / float64(n)
				if rings.Kind == RingsClenshawCurtis {
					turn = float64(j) / float64(n-1)
				}
				if rings.Kind == RingsFejer {
					turn = (float64(j) + 0.5) / float64(n)
				}
				if w[j] < 0 || !isFinite(w[j]) || !isFinite(x) || math.Abs(float64(x)-math.Cos(math.Pi*turn)) >= 8*eps[T]() {
					t.Fatalf("%v ring %d: node %v weight %v", rings, j, x, w[j])
				}
			}
			for degree := range n {
				got := 0.0
				for j := range z {
					got += float64(w[j]) * math.Pow(float64(z[j]), float64(degree))
				}
				want := 0.0
				if degree%2 == 0 {
					want = 2.0 / float64(degree+1)
				}
				if !(math.Abs(got-want) < 64*eps[T]()) {
					t.Fatalf("%v, degree %d: %v != %v", rings, degree, got, want)
				}
			}
		}
	}
}

// Given unlisted sizes, when the weights are built, then they integrate polynomials through
// degree n-1 and the nodes decrease.
func TestUnlistedSizesIntegratePolynomialsAndOrderNodes(t *testing.T) {
	qualityProperties[float64](t)
	qualityProperties[float32](t)
}

func ringCoefficients[T Float](top int) []Complex[T] {
	out := make([]Complex[T], (top+1)*(top+2)/2)
	for i := range out {
		v := float64(i + 1)
		im := fromF64[T](math.Cos(v) / v)
		if i <= top {
			im = 0
		}
		out[i] = NewComplex(fromF64[T](math.Sin(v)/v), im)
	}
	return out
}

func roundTrips[T Float](t *testing.T) {
	t.Helper()
	for _, top := range []int{0, 1, 3, 8, 15} {
		for _, extra := range []int{0, 1} {
			r := 2*(top+1) + extra
			for _, rings := range families(r) {
				n := 2*top + 1
				grid := Grid{Rings: rings, Longitudes: n}
				input := ringCoefficients[T](top)
				output := make([]Complex[T], len(input))
				mapValue := make([]T, r*n)
				size, err := grid.ScratchLen(top)
				if err != nil {
					t.Fatal(err)
				}
				scratch := make([]T, size)
				if err := Synthesis(input, top, grid, mapValue, scratch); err != nil {
					t.Fatal(err)
				}
				if err := Analysis(mapValue, grid, top, output, scratch); err != nil {
					t.Fatal(err)
				}
				for i, a := range input {
					b := output[i]
					if !(math.Abs(float64(a.Re-b.Re)) < 512*eps[T]()) || !(math.Abs(float64(a.Im-b.Im)) < 512*eps[T]()) {
						t.Fatalf("%v top %d: %v != %v", rings, top, a, b)
					}
				}
			}
		}
	}
}

// Given coefficients, when synthesis and analysis run on each equiangular grid, then the
// coefficients return within 512 epsilon.
func TestAnalysisOfSynthesisRecoversEachGrid(t *testing.T) {
	roundTrips[float64](t)
	roundTrips[float32](t)
}

// Given invalid rings or lengths, when RingWeights and the transforms run, then each error names
// its input and the buffers keep their values.
func TestRingErrorsNameArgumentsAndPreserveBuffers(t *testing.T) {
	for _, rings := range []Rings{
		NewClenshawCurtis(0), NewClenshawCurtis(1), NewFejer(0), NewDriscollHealy(0),
		NewFejer(65536), NewDriscollHealy(math.MaxInt), NewFejer(-1),
	} {
		z, w := []float64{7, 7}, []float64{8, 8}
		err := RingWeights(rings, z, w)
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != "rings" {
			t.Fatalf("%v: %v", rings, err)
		}
		if z[0] != 7 || z[1] != 7 || w[0] != 8 || w[1] != 8 {
			t.Fatalf("%v: buffers changed", rings)
		}
	}
	for _, rings := range families(4) {
		checkGridBufferErrors(t, rings)
	}
	for _, rings := range families(3) {
		if _, err := (Grid{Rings: rings, Longitudes: 3}).ScratchLen(1); errName(err) != "grid" {
			t.Fatalf("%v: %v", rings, err)
		}
	}
}

func checkGridBufferErrors(t *testing.T, rings Rings) {
	t.Helper()
	if errName(RingWeights(rings, make([]float64, 3), make([]float64, 4))) != "cosines" {
		t.Fatalf("%v: cosines", rings)
	}
	if errName(RingWeights(rings, make([]float64, 4), make([]float64, 3))) != "weights" {
		t.Fatalf("%v: weights", rings)
	}
	grid := Grid{Rings: rings, Longitudes: 3}
	a := ringCoefficients[float64](1)
	mapValue := make([]float64, 12)
	size, _ := grid.ScratchLen(1)
	scratch := make([]float64, size)
	if errName(Synthesis(a, 1, grid, nil, scratch)) != "map" {
		t.Fatalf("%v: map", rings)
	}
	if errName(Synthesis(a, 1, grid, mapValue, nil)) != "scratch" {
		t.Fatalf("%v: scratch", rings)
	}
	if errName(Analysis(mapValue, grid, 1, nil, scratch)) != "coefficients" {
		t.Fatalf("%v: coefficients", rings)
	}
	mapValue[0] = math.NaN()
	if errName(Analysis(mapValue, grid, 1, make([]Complex[float64], 3), scratch)) != "map" {
		t.Fatalf("%v: NaN map", rings)
	}
}

func closeTo[T Float](t *testing.T, got, want T) {
	t.Helper()
	w := float64(want)
	if !(math.Abs(float64(got)-w) < 512*eps[T]()*(1+math.Abs(w))) {
		t.Fatalf("%v != %v", got, want)
	}
}

func testDeviations[T Float](mode, length int) []T {
	n := 1
	if mode == 2 {
		n = length
	}
	out := make([]T, n)
	for j := range out {
		if mode != 0 {
			out[j] = fromF64[T](float64(j+1) / 10)
		}
	}
	return out
}

func allZero[T Float](s []T) bool {
	for _, v := range s {
		if v != 0 {
			return false
		}
	}
	return true
}

func synthesisVariances[T Float](t *testing.T, input []Complex[T], grid Grid, plain, stdDev, scratch []T) {
	t.Helper()
	mapValue, u := make([]T, len(plain)), make([]T, len(plain))
	if err := SynthesisU(input, stdDev, 2, grid, mapValue, u, scratch); err != nil {
		t.Fatal(err)
	}
	if !sameBits(mapValue, plain) {
		t.Fatal("values differ from Synthesis")
	}
	direct := make([]T, len(mapValue))
	for k := 0; k < 2*len(input); k++ {
		if k < 6 && k%2 == 1 {
			continue
		}
		basis := make([]Complex[T], len(input))
		if k%2 == 0 {
			basis[k/2].Re = 1
		} else {
			basis[k/2].Im = 1
		}
		kernel := make([]T, len(mapValue))
		if err := Synthesis(basis, 2, grid, kernel, scratch); err != nil {
			t.Fatal(err)
		}
		s := deviationOf(stdDev, k)
		for i, h := range kernel {
			direct[i] += T(T(s*h) * T(s*h))
		}
	}
	for i, got := range u {
		closeTo(t, T(got*got), direct[i])
		if allZero(stdDev) && math.Float64bits(float64(got)) != 0 {
			t.Fatalf("zero deviation gave %v", got)
		}
	}
}

func analysisVariances[T Float](t *testing.T, mapValue []T, grid Grid, plain []Complex[T], stdDev, scratch []T) {
	t.Helper()
	output := append([]Complex[T](nil), plain...)
	variance := make([]ComplexVariance[T], len(plain))
	if err := AnalysisU(mapValue, stdDev, grid, 2, output, variance, scratch); err != nil {
		t.Fatal(err)
	}
	for i := range plain {
		if output[i] != plain[i] {
			t.Fatalf("coefficient %d differs from Analysis", i)
		}
	}
	direct := make([]ComplexVariance[T], len(plain))
	for j := range mapValue {
		basis := make([]T, len(mapValue))
		basis[j] = 1
		kernel := append([]Complex[T](nil), output...)
		if err := Analysis(basis, grid, 2, kernel, scratch); err != nil {
			t.Fatal(err)
		}
		s := deviationOf(stdDev, j)
		for i, h := range kernel {
			direct[i].Re += T(T(s*h.Re) * T(s*h.Re))
			direct[i].Im += T(T(s*h.Im) * T(s*h.Im))
			direct[i].Covariance += T(T(T(s*s)*h.Re) * h.Im)
		}
	}
	for i, got := range variance {
		closeTo(t, got.Re, direct[i].Re)
		closeTo(t, got.Im, direct[i].Im)
		closeTo(t, got.Covariance, direct[i].Covariance)
		if allZero(stdDev) && got != (ComplexVariance[T]{}) {
			t.Fatalf("zero deviation gave %v", got)
		}
	}
}

func uncertaintyProperties[T Float](t *testing.T) {
	t.Helper()
	for _, r := range []int{6, 7} {
		for _, rings := range families(r) {
			for _, n := range []int{5, 8} {
				grid := Grid{Rings: rings, Longitudes: n}
				input := ringCoefficients[T](2)
				size, err := grid.ScratchLen(2)
				if err != nil {
					t.Fatal(err)
				}
				scratch := make([]T, size)
				mapValue := make([]T, r*n)
				if err := Synthesis(input, 2, grid, mapValue, scratch); err != nil {
					t.Fatal(err)
				}
				plain := make([]Complex[T], len(input))
				if err := Analysis(mapValue, grid, 2, plain, scratch); err != nil {
					t.Fatal(err)
				}
				for mode := range 3 {
					synthesisVariances(t, input, grid, mapValue, testDeviations[T](mode, 2*len(input)), scratch)
					analysisVariances(t, mapValue, grid, plain, testDeviations[T](mode, len(mapValue)), scratch)
				}
			}
		}
	}
}

// Given each equiangular grid, when the uncertainty forms run, then they match the direct squares
// and the values have the bits of the plain transforms.
func TestUncertaintiesMatchDirectSquaresAndValueBitsOnEachGrid(t *testing.T) {
	uncertaintyProperties[float64](t)
	uncertaintyProperties[float32](t)
}

// Given invalid deviations, when the uncertainty forms run on each grid, then they name std_dev
// and keep the outputs.
func TestInvalidDeviationsNameStdDevOnEachGrid(t *testing.T) {
	for _, rings := range families(4) {
		grid := Grid{Rings: rings, Longitudes: 3}
		input := ringCoefficients[float64](1)
		mapValue, u := fill(12, 7), fill(12, 8)
		output := []Complex[float64]{{Re: 9}, {Re: 9}, {Re: 9}}
		variance := make([]ComplexVariance[float64], 3)
		size, _ := grid.ScratchLen(1)
		scratch := make([]float64, size)
		for _, s := range [][]float64{
			{}, {1, 1}, {-1}, {math.NaN()}, {math.Inf(1)}, {math.Inf(-1)},
		} {
			if errName(SynthesisU(input, s, 1, grid, mapValue, u, scratch)) != "std_dev" {
				t.Fatalf("%v %v: synthesis", rings, s)
			}
			if errName(AnalysisU(mapValue, s, grid, 1, output, variance, scratch)) != "std_dev" {
				t.Fatalf("%v %v: analysis", rings, s)
			}
			if !sameBits(mapValue, fill(12, 7)) || !sameBits(u, fill(12, 8)) ||
				output[0] != (Complex[float64]{Re: 9}) || variance[0] != (ComplexVariance[float64]{}) {
				t.Fatalf("%v %v: outputs changed", rings, s)
			}
		}
	}
}

func fill(n int, v float64) []float64 {
	out := make([]float64, n)
	for i := range out {
		out[i] = v
	}
	return out
}

// Given the minimum counts and the Gauss-Legendre family, when RingWeights runs, then the one-ring
// rules, the delegation and the length errors hold.
func TestMinimumRulesAndGaussDelegation(t *testing.T) {
	for _, rings := range []Rings{NewFejer(1), NewDriscollHealy(1)} {
		z, w := []float64{0}, []float64{0}
		if err := RingWeights(rings, z, w); err != nil {
			t.Fatal(err)
		}
		want := 1.0
		if rings.Kind == RingsFejer {
			want = math.Cos(math.Pi / 2)
		}
		if w[0] != 2 || z[0] != want {
			t.Fatalf("%v: %v %v", rings, z, w)
		}
	}
	for _, n := range []int{1, 2, 5, 16} {
		z, w := make([]float64, n), make([]float64, n)
		ez, ew := make([]float64, n), make([]float64, n)
		if err := GaussLegendreRings(ez, ew); err != nil {
			t.Fatal(err)
		}
		if err := RingWeights(NewGaussLegendre(n), z, w); err != nil {
			t.Fatal(err)
		}
		if !sameBits(z, ez) || !sameBits(w, ew) {
			t.Fatalf("n %d: delegation differs", n)
		}
	}
	for _, rings := range families(2) {
		z, w := fill(3, 7), fill(3, 8)
		if errName(RingWeights(rings, z, w)) != "cosines" || !sameBits(z, fill(3, 7)) || !sameBits(w, fill(3, 8)) {
			t.Fatalf("%v: cosines", rings)
		}
		if errName(RingWeights(rings, z[:2], w)) != "weights" || !sameBits(w, fill(3, 8)) {
			t.Fatalf("%v: weights", rings)
		}
	}
}

// Given an input that the Rust refuses, when RingWeights runs, then errors.As gives the error type
// and the input name of the Rust error.
func TestRingWeightsErrorTypesMatchRust(t *testing.T) {
	var in *InvalidInputError
	if err := RingWeights(NewClenshawCurtis(1), make([]float64, 1), make([]float64, 1)); !errors.As(err, &in) || in.Name != "rings" {
		t.Fatalf("clenshaw-curtis 1: %v", err)
	}
	var ln *LengthError
	err := RingWeights(NewFejer(4), make([]float64, 3), make([]float64, 4))
	if !errors.As(err, &ln) || ln.Name != "cosines" || ln.Expected != 4 || ln.Found != 3 {
		t.Fatalf("cosines: %v", err)
	}
	if err := RingWeights(NewFejer(4), make([]float64, 4), make([]float64, 5)); !errors.As(err, &ln) || ln.Name != "weights" {
		t.Fatalf("weights: %v", err)
	}
}
