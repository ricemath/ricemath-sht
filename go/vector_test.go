package sht

import (
	"errors"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/sht/internal/fixture"
)

func vecRows(t *testing.T, function string) [][]string {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", "vector.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	var out [][]string
	for _, r := range table.Rows {
		if r[0] == function {
			out = append(out, r)
		}
	}
	if len(out) == 0 {
		t.Fatalf("no rows for %s", function)
	}
	return out
}

func vecUnit[T Float](t *testing.T, top, l, m int) []Complex[T] {
	t.Helper()
	a := make([]Complex[T], vecScalarLen(top))
	i, err := CoefficientIndex(top, l, m)
	if err != nil {
		t.Fatal(err)
	}
	a[i] = Complex[T]{Re: 1}
	return a
}

func vecArgs(t *testing.T, row []string) (l, m, n int, radius float64) {
	t.Helper()
	p := strings.Split(row[1], ";")
	l, _ = strconv.Atoi(p[0])
	m, _ = strconv.Atoi(p[1])
	n, _ = strconv.Atoi(p[2])
	radius, _ = strconv.ParseFloat(p[3], 64)
	return
}

func vecFixtures[T Float](t *testing.T) {
	tol := 4096 * float64(epsilon[T]())
	grads, curls := vecRows(t, "vector_gradient"), vecRows(t, "vector_curl")
	for i, g := range grads {
		l, m, n, radius := vecArgs(t, g)
		pixels := 12 * n * n
		north, east := make([]T, pixels), make([]T, pixels)
		b := VectorBuffers[T]{Work: make([]Complex[T], VectorWorkLen(l, n)), Scratch: make([]T, SpinScratchLen(l))}
		a := vecUnit[T](t, l, l, m)
		if err := GradientField(a, l, T(radius), n, north, east, b); err != nil {
			t.Fatal(err)
		}
		want := maskList(t, g[3])
		for k, v := range append(append([]T{}, north...), east...) {
			if math.Abs(float64(v)-want[k]) >= tol {
				t.Fatalf("grad %d %d %d", l, m, k)
			}
		}
		if err := VectorSynthesis(make([]Complex[T], len(a)), a, l, T(radius), n, north, east, b); err != nil {
			t.Fatal(err)
		}
		want = maskList(t, curls[i][3])
		for k, v := range append(append([]T{}, north...), east...) {
			if math.Abs(float64(v)-want[k]) >= tol {
				t.Fatalf("curl %d %d %d", l, m, k)
			}
		}
	}
	for _, r := range vecRows(t, "smooth_factor") {
		p := strings.Split(r[1], ";")
		l, _ := strconv.Atoi(p[0])
		radius, _ := strconv.ParseFloat(p[1], 64)
		sigma, _ := strconv.ParseFloat(p[2], 64)
		a := vecUnit[T](t, l, l, 0)
		if err := GaussianSmooth(a, l, T(radius), T(sigma)); err != nil {
			t.Fatal(err)
		}
		want, _ := strconv.ParseFloat(r[3], 64)
		i, _ := CoefficientIndex(l, l, 0)
		if math.Abs(float64(a[i].Re)-want) >= tol {
			t.Fatalf("smooth %v", r[1])
		}
	}
}

func TestVectorFixturesFloat64(t *testing.T) { vecFixtures[float64](t) }
func TestVectorFixturesFloat32(t *testing.T) { vecFixtures[float32](t) }

func TestVectorLaplacianEigenvalueAndInverse(t *testing.T) {
	for _, r := range vecRows(t, "laplacian_scalar") {
		l, m, _, radius := vecArgs(t, r)
		a := vecUnit[float64](t, l, l, m)
		if err := Laplacian(a, l, radius); err != nil {
			t.Fatal(err)
		}
		i, _ := CoefficientIndex(l, l, m)
		want := -float64(l*(l+1)) / (radius * radius)
		if math.Abs(a[i].Re-want) > 1e-14 {
			t.Fatalf("%v %v", a[i].Re, want)
		}
		if l > 0 {
			if err := InverseLaplacian(a, l, radius); err != nil || math.Abs(a[i].Re-1) > 1e-14 {
				t.Fatalf("inverse %v %v", a[i].Re, err)
			}
		}
	}
}

func TestVectorAnalysisReturnsGradientAndCurl(t *testing.T) {
	top, n := 3, 8
	g, c := vecUnit[float64](t, top, 2, 1), vecUnit[float64](t, top, 3, 2)
	pixels := 12 * n * n
	north, east := make([]float64, pixels), make([]float64, pixels)
	b := VectorBuffers[float64]{Work: make([]Complex[float64], VectorWorkLen(top, n)), Scratch: make([]float64, SpinScratchLen(top))}
	if err := VectorSynthesis(g, c, top, 1.5, n, north, east, b); err != nil {
		t.Fatal(err)
	}
	g2, c2 := make([]Complex[float64], len(g)), make([]Complex[float64], len(g))
	if err := VectorAnalysis(Wind[float64]{North: north, East: east}, n, top, 1.5, 8, g2, c2, b); err != nil {
		t.Fatal(err)
	}
	for i := range g {
		if math.Abs(g2[i].Re-g[i].Re) > 1e-4 || math.Abs(c2[i].Re-c[i].Re) > 1e-4 {
			t.Fatalf("coefficient %d: %v %v", i, g2[i], c2[i])
		}
	}
	div, vc := make([]Complex[float64], len(g)), make([]Complex[float64], len(g))
	if err := Divergence(Wind[float64]{North: north, East: east}, n, top, 1.5, 8, div, b); err != nil {
		t.Fatal(err)
	}
	if err := VerticalCurl(Wind[float64]{North: north, East: east}, n, top, 1.5, 8, vc, b); err != nil {
		t.Fatal(err)
	}
}

func TestVectorUncertaintyScalesTheDeviation(t *testing.T) {
	top := 2
	a := vecUnit[float64](t, top, 2, 1)
	v := make([]ComplexVariance[float64], len(a))
	if err := LaplacianU(a, []float64{0.5}, top, 2, v); err != nil {
		t.Fatal(err)
	}
	i, _ := CoefficientIndex(top, 2, 1)
	f := -6.0 / 4
	if math.Abs(float64(v[i].Re)-0.25*f*f) > 1e-14 {
		t.Fatalf("%v", v[i])
	}
}

func vecName(err error) string {
	var in *InvalidInputError
	var le *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &le):
		return le.Name
	}
	return "ok"
}

func TestVectorInvalidInputNamesTheArgument(t *testing.T) {
	a := make([]Complex[float64], 3)
	north, east := make([]float64, 12), make([]float64, 12)
	b := VectorBuffers[float64]{Work: make([]Complex[float64], VectorWorkLen(1, 1)), Scratch: make([]float64, SpinScratchLen(1))}
	call := func(top int, radius float64, n int) error { return GradientField(a, top, radius, n, north, east, b) }
	if err := call(1, 1, 1); err != nil {
		t.Fatal(err)
	}
	cases := []struct {
		err  error
		want string
	}{
		{call(5000, 1, 1), "top"},
		{call(1, 0, 1), "radius"},
		{call(1, math.NaN(), 1), "radius"},
		{call(1, 1, 0), "n_side"},
		{call(2, 1, 1), "gradient"},
		{GaussianSmooth(a, 1, 1.0, -1.0), "sigma"},
		{LaplacianU(a, []float64{1, 2}, 1, 1.0, make([]ComplexVariance[float64], 3)), "std_dev"},
	}
	for i, c := range cases {
		if got := vecName(c.err); got != c.want {
			t.Errorf("case %d: %q, want %q (%v)", i, got, c.want, c.err)
		}
	}
}

func TestVectorDiagonalRejectsNonFiniteResultsWithoutWriting(t *testing.T) {
	coefficients := []Complex[float64]{{}, {Re: 1}, {}}
	if err := Laplacian(coefficients, 1, math.SmallestNonzeroFloat64); !errors.Is(err, ErrOverflow) {
		t.Fatalf("Laplacian error = %v, want overflow", err)
	}
	if coefficients[1].Re != 1 {
		t.Fatalf("Laplacian changed coefficients on error: %v", coefficients)
	}

	coefficients = []Complex[float64]{{}, {Re: 1}, {}}
	if err := InverseLaplacian(coefficients, 1, math.MaxFloat64); !errors.Is(err, ErrOverflow) {
		t.Fatalf("InverseLaplacian error = %v, want overflow", err)
	}
	coefficients = []Complex[float64]{{}, {Re: 1}, {}}
	if err := GaussianSmooth(coefficients, 1, math.SmallestNonzeroFloat64, 0); !errors.Is(err, ErrOverflow) {
		t.Fatalf("GaussianSmooth error = %v, want overflow", err)
	}

	coefficients = []Complex[float64]{{}, {Re: 1}, {}}
	uncertainty := []ComplexVariance[float64]{{}, {Re: 17}, {}}
	if err := LaplacianU(coefficients, []float64{1}, 1, math.SmallestNonzeroFloat64, uncertainty); !errors.Is(err, ErrOverflow) {
		t.Fatalf("LaplacianU error = %v, want overflow", err)
	}
	if coefficients[1].Re != 1 || uncertainty[1].Re != 17 {
		t.Fatalf("LaplacianU wrote on error: coefficients=%v uncertainty=%v", coefficients, uncertainty)
	}

	coefficients = []Complex[float64]{{}, {Re: 1}, {}}
	uncertainty = []ComplexVariance[float64]{{}, {Re: 19}, {}}
	if err := InverseLaplacianU(coefficients, []float64{1}, 1, math.MaxFloat64, uncertainty); !errors.Is(err, ErrOverflow) {
		t.Fatalf("InverseLaplacianU error = %v, want overflow", err)
	}
	if coefficients[1].Re != 1 || uncertainty[1].Re != 19 {
		t.Fatalf("InverseLaplacianU wrote on error: coefficients=%v uncertainty=%v", coefficients, uncertainty)
	}

	coefficients = []Complex[float64]{{}, {Re: 1}, {}}
	if err := GaussianSmoothU(coefficients, []float64{math.MaxFloat64}, 1, 1, 0, make([]ComplexVariance[float64], 3)); !errors.Is(err, ErrOverflow) {
		t.Fatalf("GaussianSmoothU error = %v, want overflow", err)
	}
}

func TestVectorAnalysisRejectsNonFiniteResult(t *testing.T) {
	top, nSide := 1, 1
	wind := Wind[float64]{North: make([]float64, 12), East: make([]float64, 12)}
	for i := range wind.North {
		wind.North[i] = 1
	}
	buffers := VectorBuffers[float64]{Work: make([]Complex[float64], VectorWorkLen(top, nSide)), Scratch: make([]float64, SpinScratchLen(top))}
	for _, function := range []struct {
		name string
		call func([]Complex[float64]) error
	}{
		{"VectorAnalysis", func(out []Complex[float64]) error {
			return VectorAnalysis(wind, nSide, top, math.MaxFloat64, 1, out, make([]Complex[float64], vecScalarLen(top)), buffers)
		}},
		{"Divergence", func(out []Complex[float64]) error {
			return Divergence(wind, nSide, top, math.SmallestNonzeroFloat64, 1, out, buffers)
		}},
		{"VerticalCurl", func(out []Complex[float64]) error {
			return VerticalCurl(wind, nSide, top, math.SmallestNonzeroFloat64, 1, out, buffers)
		}},
	} {
		out := []Complex[float64]{{Re: 7}, {Re: 8}, {Re: 9}}
		before := append([]Complex[float64](nil), out...)
		if err := function.call(out); !errors.Is(err, ErrOverflow) {
			t.Errorf("%s error = %v, want overflow", function.name, err)
		}
		for i := range out {
			if out[i] != before[i] {
				t.Errorf("%s changed output on error: got %v want %v", function.name, out, before)
				break
			}
		}
	}
}
