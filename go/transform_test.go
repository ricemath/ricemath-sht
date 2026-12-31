package sht

// Ports of tests/transform.rs, the synthesis_at replay and the coverage test of the Rust
// functions.

import (
	"io/fs"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func gaussGrid(rings, longitudes int) Grid {
	return Grid{Rings: NewGaussLegendre(rings), Longitudes: longitudes}
}

func scratchFor[T Float](t *testing.T, grid Grid, top int) []T {
	t.Helper()
	size, err := grid.ScratchLen(top)
	if err != nil {
		t.Fatal(err)
	}
	return make([]T, size)
}

// Given a constant coefficient, when it is synthesized and analyzed on one ring, then the map
// equals SynthesisAt and the coefficient returns.
func TestConstantRoundTrip(t *testing.T) {
	grid := gaussGrid(1, 1)
	mapValue := make([]float64, 1)
	scratch := make([]float64, 128)
	input := []Complex[float64]{NewComplex(2.0, 0)}
	if err := Synthesis(input, 0, grid, mapValue, scratch); err != nil {
		t.Fatal(err)
	}
	at, err := SynthesisAt(input, 0, 0.0, 0.0)
	if err != nil || mapValue[0] != at {
		t.Fatalf("map %v, synthesis_at %v, %v", mapValue[0], at, err)
	}
	output := make([]Complex[float64], 1)
	if err := Analysis(mapValue, grid, 0, output, scratch); err != nil {
		t.Fatal(err)
	}
	if !(math.Abs(output[0].Re-2) < 1e-14) {
		t.Fatalf("output %v", output[0])
	}
}

func replaySynthesisAt[T Float](t *testing.T) {
	t.Helper()
	rep := replayLists[T](t, "synthesis_at", true,
		func(args []string) ([]T, error) {
			top, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			phi, err := number(args[1])
			if err != nil {
				return nil, err
			}
			x, err := number(args[2])
			if err != nil {
				return nil, err
			}
			parts, err := list(args[3])
			if err != nil {
				return nil, err
			}
			a := make([]Complex[T], len(parts)/2)
			for i := range a {
				a[i] = NewComplex(fromF64[T](parts[2*i]), fromF64[T](parts[2*i+1]))
			}
			v, err := SynthesisAt(a, top, fromF64[T](phi), fromF64[T](x))
			return []T{v}, err
		},
		func(scale, _ float64) float64 { return 256 * eps[T]() * scale })
	if rep.rows != 36 {
		t.Fatalf("rows %d, want 36", rep.rows)
	}
	t.Logf("synthesis_at %s: %s", typeName[T](), rep)
}

// Given the synthesis_at rows, when each is replayed in both types, then every value is within
// 256 epsilon times the scale.
func TestSynthesisAtReplaysEveryFixtureInBothTypes(t *testing.T) {
	replaySynthesisAt[float64](t)
	replaySynthesisAt[float32](t)
}

func lcgCoefficients[T Float](top int) []Complex[T] {
	seed := uint32(12345)
	next := func() T {
		seed = seed*1664525 + 1013904223
		return fromF64[T](float64(seed)/float64(math.MaxUint32) - 0.5)
	}
	out := make([]Complex[T], (top+1)*(top+2)/2)
	for i := range out {
		re := next()
		im := T(0)
		if i > top {
			im = next()
		}
		out[i] = NewComplex(re, im)
	}
	return out
}

func gaussRoundTrip[T Float](t *testing.T, top, n int) {
	t.Helper()
	grid := gaussGrid(top+1, n)
	input := lcgCoefficients[T](top)
	mapValue := make([]T, (top+1)*n)
	scratch := scratchFor[T](t, grid, top)
	output := make([]Complex[T], len(input))
	if err := Synthesis(input, top, grid, mapValue, scratch); err != nil {
		t.Fatal(err)
	}
	if err := Analysis(mapValue, grid, top, output, scratch); err != nil {
		t.Fatal(err)
	}
	limit := 8192 * eps[T]()
	for i, a := range input {
		if !(math.Abs(float64(a.Re-output[i].Re)) < limit) || !(math.Abs(float64(a.Im-output[i].Im)) < limit) {
			t.Fatalf("top=%d, n=%d: %v %v", top, n, a, output[i])
		}
	}
	if top <= 7 {
		z, w := make([]T, top+1), make([]T, top+1)
		if err := GaussLegendreRings(z, w); err != nil {
			t.Fatal(err)
		}
		for r, x := range z {
			for j := range n {
				phi := fromF64[T](2 * math.Pi * float64(j) / float64(n))
				direct, err := SynthesisAt(input, top, phi, x)
				if err != nil || !(math.Abs(float64(mapValue[r*n+j]-direct)) < limit) {
					t.Fatalf("ring %d, longitude %d: %v != %v (%v)", r, j, mapValue[r*n+j], direct, err)
				}
			}
		}
	}
}

func gaussRoundTrips[T Float](t *testing.T) {
	t.Helper()
	for _, top := range []int{0, 1, 7, 64, 255} {
		for _, n := range []int{2*top + 1, nextPowerOfTwo(2*top + 1)} {
			gaussRoundTrip[T](t, top, n)
		}
	}
}

// Given random coefficients, when Gauss-Legendre synthesis and analysis run, then the coefficients
// return and the map equals SynthesisAt at each node.
func TestAnalysisOfSynthesisReturnsCoefficients(t *testing.T) {
	gaussRoundTrips[float64](t)
	gaussRoundTrips[float32](t)
}

func closeAbs(t *testing.T, a, b float64) {
	t.Helper()
	if !(math.Abs(a-b) < 1e-11*(1+math.Abs(b))) {
		t.Fatalf("%v != %v", a, b)
	}
}

func rangeDeviations(n int) []float64 {
	out := make([]float64, n)
	for j := range out {
		out[j] = float64(j) / 10
	}
	return out
}

// Given Gauss-Legendre grids, when SynthesisU runs, then the values have the bits of Synthesis and
// the squares match the direct sums.
func TestSynthesisUncertaintiesMatchDirectSquaresAndBits(t *testing.T) {
	top := 2
	for _, n := range []int{5, 6, 8, 9} {
		grid := gaussGrid(4, n)
		a := lcgCoefficients[float64](top)
		work := scratchFor[float64](t, grid, top)
		mapValue, u, values := make([]float64, 4*n), make([]float64, 4*n), make([]float64, 4*n)
		if err := Synthesis(a, top, grid, values, work); err != nil {
			t.Fatal(err)
		}
		for _, std := range [][]float64{{0}, {0.3}, rangeDeviations(2 * len(a))} {
			if err := SynthesisU(a, std, top, grid, mapValue, u, work); err != nil {
				t.Fatal(err)
			}
			if !sameBits(mapValue, values) {
				t.Fatalf("n=%d: values differ in bits", n)
			}
			variance := make([]float64, len(mapValue))
			for k := 0; k < 2*len(a); k++ {
				if k < 2*(top+1) && k%2 == 1 {
					continue
				}
				basis := make([]Complex[float64], len(a))
				if k%2 == 0 {
					basis[k/2].Re = 1
				} else {
					basis[k/2].Im = 1
				}
				kernel := make([]float64, len(mapValue))
				if err := Synthesis(basis, top, grid, kernel, work); err != nil {
					t.Fatal(err)
				}
				s := deviationOf(std, k)
				for i, h := range kernel {
					variance[i] += (h * s) * (h * s)
				}
			}
			for i, v := range u {
				closeAbs(t, v*v, variance[i])
			}
		}
	}
}

// Given Gauss-Legendre grids, when AnalysisU runs, then the coefficients have the bits of Analysis
// and the variances match the direct sums.
func TestAnalysisUncertaintiesMatchDirectSquaresAndBits(t *testing.T) {
	top := 2
	for _, n := range []int{5, 6, 8, 9} {
		grid := gaussGrid(4, n)
		a := lcgCoefficients[float64](top)
		work := scratchFor[float64](t, grid, top)
		mapValue := make([]float64, 4*n)
		if err := Synthesis(a, top, grid, mapValue, work); err != nil {
			t.Fatal(err)
		}
		output, plain := make([]Complex[float64], len(a)), make([]Complex[float64], len(a))
		variances := make([]ComplexVariance[float64], len(a))
		if err := Analysis(mapValue, grid, top, plain, work); err != nil {
			t.Fatal(err)
		}
		for _, std := range [][]float64{{0}, {0.4}, rangeDeviations(len(mapValue))} {
			if err := AnalysisU(mapValue, std, grid, top, output, variances, work); err != nil {
				t.Fatal(err)
			}
			for i := range plain {
				if output[i] != plain[i] {
					t.Fatalf("n=%d: coefficient %d differs in bits", n, i)
				}
			}
			direct := make([]ComplexVariance[float64], len(a))
			for j := range mapValue {
				basis := make([]float64, len(mapValue))
				basis[j] = 1
				kernel := make([]Complex[float64], len(a))
				if err := Analysis(basis, grid, top, kernel, work); err != nil {
					t.Fatal(err)
				}
				s := deviationOf(std, j)
				for i, h := range kernel {
					direct[i].Re += (s * h.Re) * (s * h.Re)
					direct[i].Im += (s * h.Im) * (s * h.Im)
					direct[i].Covariance += s * s * h.Re * h.Im
				}
			}
			for i, got := range variances {
				closeAbs(t, got.Re, direct[i].Re)
				closeAbs(t, got.Im, direct[i].Im)
				closeAbs(t, got.Covariance, direct[i].Covariance)
			}
		}
	}
}

// Given invalid inputs, when the functions run, then each error names its argument and nothing
// panics.
func TestInvalidInputsNameArgumentsWithoutPanics(t *testing.T) {
	grid := gaussGrid(2, 3)
	a := lcgCoefficients[float64](1)
	mapValue := make([]float64, 6)
	work := scratchFor[float64](t, grid, 1)
	output := make([]Complex[float64], 3)
	_, e1 := CoefficientIndex(math.MaxInt, 0, 0)
	_, e2 := CoefficientIndex(1, 2, 0)
	_, e3 := CoefficientIndex(1, 0, 1)
	_, e4 := SynthesisAt(a, 1, math.NaN(), 0)
	_, e5 := SynthesisAt(a, 1, 0, 2)
	_, e6 := SynthesisAt(nil, 1, 0.0, 0)
	for i, c := range []struct {
		err  error
		want string
	}{{e1, "top"}, {e2, "l"}, {e3, "m"}, {e4, "longitude"}, {e5, "cosine"}, {e6, "coefficients"}} {
		if errName(c.err) != c.want {
			t.Fatalf("case %d: %v, want %s", i, c.err, c.want)
		}
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		badA := slices.Clone(a)
		badA[0].Re = bad
		if errName(Synthesis(badA, 1, grid, mapValue, work)) != "coefficients" {
			t.Fatalf("coefficients %v", bad)
		}
		badMap := slices.Clone(mapValue)
		badMap[0] = bad
		if errName(Analysis(badMap, grid, 1, output, work)) != "map" {
			t.Fatalf("map %v", bad)
		}
	}
	badA := slices.Clone(a)
	badA[0].Im = 1
	if errName(Synthesis(badA, 1, grid, mapValue, work)) != "coefficients" {
		t.Fatal("imaginary order zero")
	}
}

// Given a bad grid or a short buffer, when ScratchLen, Synthesis and Analysis run, then the error
// names grid, map, scratch or coefficients.
func TestGridAndBufferErrorsNameArguments(t *testing.T) {
	grid := gaussGrid(2, 3)
	a := lcgCoefficients[float64](1)
	mapValue := make([]float64, 6)
	work := scratchFor[float64](t, grid, 1)
	for _, rings := range []Rings{
		NewGaussLegendre(0), NewGaussLegendre(1), NewGaussLegendre(math.MaxInt),
		NewClenshawCurtis(2), NewFejer(2), NewDriscollHealy(2),
	} {
		if _, err := (Grid{Rings: rings, Longitudes: 3}).ScratchLen(1); errName(err) != "grid" {
			t.Fatalf("%v: %v", rings, err)
		}
	}
	for _, longitudes := range []int{0, 2, math.MaxInt} {
		g := grid
		g.Longitudes = longitudes
		if _, err := g.ScratchLen(1); errName(err) != "grid" {
			t.Fatalf("longitudes %d: %v", longitudes, err)
		}
	}
	if errName(Synthesis(a, 1, grid, nil, work)) != "map" ||
		errName(Synthesis(a, 1, grid, mapValue, nil)) != "scratch" ||
		errName(Analysis(mapValue, grid, 1, nil, work)) != "coefficients" {
		t.Fatal("buffer errors")
	}
	if got, err := gaussGrid(1, 1).ScratchLen(0); err != nil || got != 26 {
		t.Fatalf("ScratchLen %d, %v; want 26", got, err)
	}
}

// Given invalid deviations, when the uncertainty forms run, then they name std_dev, uncertainty or
// variance and keep the map.
func TestInvalidDeviationsNameStdDevAndPreserveOutputs(t *testing.T) {
	grid := gaussGrid(2, 3)
	a := lcgCoefficients[float64](1)
	mapValue := make([]float64, 6)
	work := scratchFor[float64](t, grid, 1)
	output := make([]Complex[float64], 3)
	u := make([]float64, 6)
	variance := make([]ComplexVariance[float64], 3)
	for _, s := range [][]float64{{}, {1, 2}, {-1}, {math.NaN()}, {math.Inf(1)}} {
		if errName(SynthesisU(a, s, 1, grid, mapValue, u, work)) != "std_dev" {
			t.Fatalf("synthesis %v", s)
		}
		if errName(AnalysisU(mapValue, s, grid, 1, output, variance, work)) != "std_dev" {
			t.Fatalf("analysis %v", s)
		}
	}
	if errName(SynthesisU(a, []float64{0}, 1, grid, mapValue, nil, work)) != "uncertainty" {
		t.Fatal("uncertainty length")
	}
	if errName(AnalysisU(mapValue, []float64{0}, grid, 1, output, nil, work)) != "variance" {
		t.Fatal("variance length")
	}
	if !allZero(mapValue) {
		t.Fatal("map changed")
	}
}

// Given float32 data, when the uncertainty forms run, then the values keep the bits of the plain
// transforms and zero errors stay zero.
func TestFloat32UncertaintyValuesMatchBitsAndZeroErrorsStayZero(t *testing.T) {
	top := 7
	grid := gaussGrid(9, 17)
	a := lcgCoefficients[float32](top)
	mapValue, plain, u := make([]float32, 153), make([]float32, 153), make([]float32, 153)
	scratch := scratchFor[float32](t, grid, top)
	if err := Synthesis(a, top, grid, plain, scratch); err != nil {
		t.Fatal(err)
	}
	out, expected := make([]Complex[float32], len(a)), make([]Complex[float32], len(a))
	variance := make([]ComplexVariance[float32], len(a))
	for _, deviation := range []float32{0, 0.25} {
		if err := SynthesisU(a, []float32{deviation}, top, grid, mapValue, u, scratch); err != nil {
			t.Fatal(err)
		}
		if !sameBits(mapValue, plain) {
			t.Fatal("values differ in bits")
		}
		if err := Analysis(mapValue, grid, top, expected, scratch); err != nil {
			t.Fatal(err)
		}
		if err := AnalysisU(mapValue, []float32{deviation}, grid, top, out, variance, scratch); err != nil {
			t.Fatal(err)
		}
		for i := range out {
			if out[i] != expected[i] {
				t.Fatalf("coefficient %d differs in bits", i)
			}
			v := variance[i]
			if deviation == 0 && v != (ComplexVariance[float32]{}) {
				t.Fatalf("zero deviation gave %v", v)
			}
			if !isFinite(v.Re) || !isFinite(v.Im) || !isFinite(v.Covariance) {
				t.Fatalf("variance %v", v)
			}
		}
		if deviation == 0 && !allZero(u) {
			t.Fatal("zero deviation gave a nonzero uncertainty")
		}
	}
}

// Given finite extreme longitudes and endpoint cosines, when SynthesisAt runs, then the value is
// finite.
func TestFiniteExtremeLongitudesAndEndpointCosinesDoNotOverflowAngles(t *testing.T) {
	a := lcgCoefficients[float64](7)
	for _, phi := range []float64{math.MaxFloat64, -math.MaxFloat64, 0} {
		for _, x := range []float64{-1, 0, 1} {
			if v, err := SynthesisAt(a, 7, phi, x); err != nil || !isFinite(v) {
				t.Fatalf("phi %v x %v: %v %v", phi, x, v, err)
			}
		}
	}
	b := lcgCoefficients[float32](7)
	if v, err := SynthesisAt(b, 7, math.MaxFloat32, 0.5); err != nil || !isFinite(v) {
		t.Fatalf("float32: %v %v", v, err)
	}
}

// Given a map with one noisy sample, when AnalysisU runs in float32, then the variances are
// nonnegative and the covariance stays within its bound.
func TestConcentratedSampleUncertaintyHasNonnegativeFloat32Variances(t *testing.T) {
	for _, n := range []int{5, 6, 7, 8, 9, 17, 31} {
		grid := gaussGrid(3, n)
		mapValue, std := make([]float32, 3*n), make([]float32, 3*n)
		std[0] = 1
		a, v := make([]Complex[float32], 6), make([]ComplexVariance[float32], 6)
		scratch := scratchFor[float32](t, grid, 2)
		if err := AnalysisU(mapValue, std, grid, 2, a, v, scratch); err != nil {
			t.Fatal(err)
		}
		for _, x := range v {
			bound := float32(math.Sqrt(float64(x.Re))) * float32(math.Sqrt(float64(x.Im)))
			if x.Re < 0 || x.Im < 0 || !(x.Im < 1e-6) || float32(math.Abs(float64(x.Covariance))) > bound {
				t.Fatalf("n=%d: %v", n, x)
			}
		}
	}
}

// Given the coefficient layout, when CoefficientIndex runs, then it gives the order-first index.
func TestCoefficientIndexLayout(t *testing.T) {
	if got, err := CoefficientIndex(2, 2, 1); err != nil || got != 4 {
		t.Fatalf("got %d, %v", got, err)
	}
	next := 0
	for m := 0; m <= 5; m++ {
		for l := m; l <= 5; l++ {
			if got, err := CoefficientIndex(5, l, m); err != nil || got != next {
				t.Fatalf("l=%d m=%d: %d, %v; want %d", l, m, got, err, next)
			}
			next++
		}
	}
}

func generatedRustFunctions(t *testing.T) map[string]bool {
	t.Helper()
	// Generated forms follow their plain function in separate binding tasks.
	generated := map[string]bool{}
	sourceFS := os.DirFS("../src")
	if err := fs.WalkDir(sourceFS, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() || filepath.Ext(path) != ".rs" || !strings.Contains("/"+path, "/generated/") {
			return nil
		}
		text, err := fs.ReadFile(sourceFS, path)
		if err != nil {
			return err
		}
		for _, function := range regexp.MustCompile(`pub fn\s+(\w+)`).FindAllStringSubmatch(string(text), -1) {
			generated[function[1]] = true
		}
		return nil
	}); err != nil {
		t.Fatal(err)
	}
	return generated
}

// Given src/lib.rs, when the public functions are listed, then each has its Go function.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	goFunctions := map[string]any{
		"legendre_column":        LegendreColumn[float64],
		"legendre_value":         LegendreValue[float64],
		"gauss_legendre_rings":   GaussLegendreRings[float64],
		"ring_weights":           RingWeights[float64],
		"polar":                  NewPolar[float64],
		"coefficient_index":      CoefficientIndex,
		"synthesis":              Synthesis[float64],
		"analysis":               Analysis[float64],
		"synthesis_at":           SynthesisAt[float64],
		"synthesis_u":            SynthesisU[float64],
		"analysis_u":             AnalysisU[float64],
		"wigner_d":               WignerD[float64],
		"rotate":                 Rotate[float64],
		"rotate_u":               RotateU[float64],
		"power_spectrum":         PowerSpectrum[float64],
		"power_spectrum_u":       PowerSpectrumU[float64],
		"spin_column":            SpinColumn[float64],
		"spin_value":             SpinValue[float64],
		"equal_area_rings":       EqualAreaRings[float64],
		"equal_area_pixels":      EqualAreaPixels,
		"spin_scratch_len":       SpinScratchLen,
		"spin_coefficient_index": SpinCoefficientIndex,
		"spin_synthesis":         SpinSynthesis[float64],
		"spin_analysis":          SpinAnalysis[float64],
		"spin_analysis_refined":  SpinAnalysisRefined[float64],
		"spin_synthesis_u":       SpinSynthesisU[float64],
		"spin_analysis_u":        SpinAnalysisU[float64],
	}
	source, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	generated := generatedRustFunctions(t)
	var names []string
	for _, use := range regexp.MustCompile(`pub use\s+\w+::(\{[^}]*\}|\w+)\s*;`).FindAllStringSubmatch(string(source), -1) {
		for _, item := range strings.FieldsFunc(use[1], func(r rune) bool { return r == '{' || r == '}' || r == ',' || r == ' ' || r == '\n' }) {
			if item[0] >= 'a' && item[0] <= 'z' && !generated[item] {
				names = append(names, item)
			}
		}
	}
	document, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	rustNames := map[string]bool{}
	for _, name := range names {
		rustNames[name] = true
	}
	plainFunctions := map[string]any{}
	for name, function := range goFunctions {
		plainFunctions[name] = function
	}
	// The masked module has separate coverage checks.
	plainFunctions["apodised_cap"] = ApodisedCap[float64]
	deferred, err := uncertaintyDeferrals(string(document), rustNames, plainFunctions)
	if err != nil {
		t.Fatal(err)
	}
	names = slices.DeleteFunc(names, func(name string) bool { return deferred[name] })
	slices.Sort(names)
	have := make([]string, 0, len(goFunctions))
	for name := range goFunctions {
		have = append(have, name)
	}
	slices.Sort(have)
	if len(names) != 27 || !slices.Equal(names, have) {
		t.Fatalf("Rust functions %v\nGo functions %v", names, have)
	}
}
