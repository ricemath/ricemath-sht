package sht

import (
	"errors"
	"math"
	"testing"
)

// The tests of src/spin.rs: the replay of values.tsv and the ports of tests/spin.rs.

// replaySpinValue replays the rows of spin_value. The limit is 128 epsilon scale, strict.
func replaySpinValue[T Float](t *testing.T) replayReport {
	t.Helper()
	return replayLists(t, "spin_value", true,
		func(args []string) ([]T, error) {
			spin, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			m, err := integer(args[1])
			if err != nil {
				return nil, err
			}
			degree, err := integer(args[2])
			if err != nil {
				return nil, err
			}
			theta, err := number(args[3])
			if err != nil {
				return nil, err
			}
			v, err := SpinValue(int32(spin), int32(m), degree, T(theta))
			return []T{v}, err
		},
		func(scale, _ float64) float64 { return 128 * float64(epsilon[T]()) * scale })
}

// replayEqualAreaRings replays the rows of equal_area_rings with the same limit.
func replayEqualAreaRings[T Float](t *testing.T) replayReport {
	t.Helper()
	return replayLists(t, "equal_area_rings", true,
		func(args []string) ([]T, error) {
			n, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			out := make([]T, 3*(4*n-1))
			return out, EqualAreaRings(n, out)
		},
		func(scale, _ float64) float64 { return 128 * float64(epsilon[T]()) * scale })
}

func TestSpinFixtureRowsF64AndF32(t *testing.T) {
	total := 0
	for _, rep := range []replayReport{
		replaySpinValue[float64](t), replayEqualAreaRings[float64](t),
		replaySpinValue[float32](t), replayEqualAreaRings[float32](t),
	} {
		t.Logf("spin replay: %v", rep)
		total += rep.rows
	}
	if total != 2*183 {
		t.Fatalf("rows %d", total)
	}
}

// random is a fixed pseudo-random sequence in (-1, 1).
func random(seed *uint64) float64 {
	*seed = *seed*6364136223846793005 + 1442695040888963407
	return float64(uint32(*seed>>40))/8388608.0 - 1.0
}

func spinCoefficients(top int, seed *uint64) []Complex[float64] {
	out := make([]Complex[float64], (top+1)*(top+1))
	for i := range out {
		re := random(seed)
		out[i] = NewComplex(re, random(seed))
	}
	return out
}

type pixel struct{ z, phi float64 }

func spinPixels(t *testing.T, n int) []pixel {
	t.Helper()
	rings := make([]float64, 3*(4*n-1))
	if err := EqualAreaRings(n, rings); err != nil {
		t.Fatal(err)
	}
	var out []pixel
	for k := range 4*n - 1 {
		r := rings[3*k : 3*k+3]
		for j := range int(r[1]) {
			out = append(out, pixel{r[0], r[2] + 2*math.Pi*float64(j)/r[1]})
		}
	}
	return out
}

func mustIndex(t *testing.T, top, l int, m int32) int {
	t.Helper()
	k, err := SpinCoefficientIndex(top, l, m)
	if err != nil {
		t.Fatal(err)
	}
	return k
}

func TestEqualAreaRingsHaveEqualAreaPixels(t *testing.T) {
	for _, n := range []int{1, 2, 3, 5, 8, 16} {
		rings := make([]float64, 3*(4*n-1))
		if err := EqualAreaRings(n, rings); err != nil {
			t.Fatal(err)
		}
		total, mean := 0.0, 0.0
		for k := range 4*n - 1 {
			total += rings[3*k+1]
			mean += rings[3*k] * rings[3*k+1]
		}
		pixels, err := EqualAreaPixels(n)
		if err != nil || total != float64(pixels) {
			t.Fatal(total, pixels, err)
		}
		// The band of ring i has the z extent 2 count / pixels; in the north the centre is its middle.
		cumulative, upper := 0.0, 1.0
		for k := range 2*n - 1 {
			cumulative += rings[3*k+1]
			lower := 1.0 - 2.0*cumulative/total
			if math.Abs(rings[3*k]-(upper+lower)/2) > 1e-13 {
				t.Fatalf("n %d ring %d", n, k)
			}
			upper = lower
		}
		if math.Abs(mean/total) > 1e-13 {
			t.Fatalf("n %d mean %g", n, mean/total)
		}
	}
	if n, _ := EqualAreaPixels(2); n != 48 {
		t.Fatal(n)
	}
	if SpinScratchLen(1) != 8 {
		t.Fatal(SpinScratchLen(1))
	}
}

func TestSpinZeroMatchesScalarTransform(t *testing.T) {
	n, top := 3, 5
	seed := uint64(7)
	full := spinCoefficients(top, &seed)
	// A real map: order zero is real and order -m is the conjugate with the sign (-1)^m.
	for m := 0; m <= top; m++ {
		sign := 1.0
		if m%2 == 1 {
			sign = -1.0
		}
		for l := m; l <= top; l++ {
			k := mustIndex(t, top, l, int32(m))
			c := full[k]
			if m == 0 {
				c.Im = 0
			}
			full[k] = c
			full[mustIndex(t, top, l, -int32(m))] = NewComplex(sign*c.Re, -sign*c.Im)
		}
	}
	mapValue := make([]Complex[float64], 12*n*n)
	work := make([]float64, SpinScratchLen(top))
	if err := SpinSynthesis(0, full, top, n, mapValue, work); err != nil {
		t.Fatal(err)
	}
	for p, px := range spinPixels(t, n) {
		want := 0.0
		for m := 0; m <= top; m++ {
			col := make([]float64, top-m+1)
			if err := LegendreColumn(m, px.z, col); err != nil {
				t.Fatal(err)
			}
			for i, y := range col {
				c := full[mustIndex(t, top, m+i, int32(m))]
				factor := 2.0
				if m == 0 {
					factor = 1
				}
				want += factor * y * (c.Re*math.Cos(float64(m)*px.phi) - c.Im*math.Sin(float64(m)*px.phi))
			}
		}
		if math.Abs(mapValue[p].Re-want) > 1e-11 || math.Abs(mapValue[p].Im) > 1e-11 {
			t.Fatalf("pixel %d: %v vs %g", p, mapValue[p], want)
		}
	}
	column, scalar := make([]float64, 3), make([]float64, 3)
	if err := SpinColumn(0, 2, 0.8, column); err != nil {
		t.Fatal(err)
	}
	if err := LegendreColumn(2, math.Cos(0.8), scalar); err != nil {
		t.Fatal(err)
	}
	for i := range column {
		if math.Abs(column[i]-scalar[i]) > 1e-13 {
			t.Fatalf("item %d: %g vs %g", i, column[i], scalar[i])
		}
	}
}

func TestSpinColumnAgreesWithValueAndLargeOrderIsFinite(t *testing.T) {
	for spin := int32(-2); spin <= 2; spin++ {
		for _, m := range []int32{-9, 0, 4, 300} {
			col := make([]float64, 5)
			if err := SpinColumn(spin, m, 1.3, col); err != nil {
				t.Fatal(err)
			}
			l0 := firstDegree(spin, m)
			for i, c := range col {
				v, err := SpinValue(spin, m, l0+i, 1.3)
				if err != nil || !isFinite(c) || v != c {
					t.Fatalf("spin %d m %d item %d: %g vs %g (%v)", spin, m, i, c, v, err)
				}
			}
		}
	}
	col := make([]float64, 3)
	if err := SpinColumn(2, 3000, math.Pi/2, col); err != nil {
		t.Fatal(err)
	}
	for _, v := range col {
		if !isFinite(v) || math.Abs(v) >= 30 {
			t.Fatal(col)
		}
	}
}

func TestSpinColumnErrorTypeAndName(t *testing.T) {
	out := make([]float64, 2)
	var in *InvalidInputError
	if err := SpinColumn(3, 0, 1.0, out); !errors.As(err, &in) || in.Name != "spin" ||
		!errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	var ln *LengthError
	if err := SpinColumn(0, 0, 1.0, nil); !errors.As(err, &ln) || ln.Name != "out" ||
		ln.Expected != 1 || ln.Found != 0 {
		t.Fatal(err)
	}
	if out[0] != 0 || out[1] != 0 {
		t.Fatal("out changed", out)
	}
}

func TestSpinInputErrorsNameTheArgument(t *testing.T) {
	out := make([]float64, 2)
	value := func(spin int32, m int32, degree int, theta float64) error {
		_, err := SpinValue(spin, m, degree, theta)
		return err
	}
	n, top := 1, 1
	a := make([]Complex[float64], 4)
	for i := range a {
		a[i] = NewComplex(1, 0)
	}
	mapValue := make([]Complex[float64], 12)
	work := make([]float64, SpinScratchLen(top))
	bad := append([]Complex[float64](nil), a...)
	bad[0] = NewComplex(math.Inf(1), 0)
	c := append([]Complex[float64](nil), a...)
	cases := []struct {
		err  error
		name string
	}{
		{SpinColumn(3, 0, 1.0, out), "spin"},
		{SpinColumn(0, 0, math.NaN(), out), "theta"},
		{SpinColumn(0, 0, 1.0, nil), "out"},
		{SpinColumn(0, 4096, 1.0, out), "out"},
		{SpinColumn(0, 5000, 1.0, out), "m"},
		{value(2, 0, 1, 1.0), "degree"},
		{EqualAreaRings(0, out), "n_side"},
		{EqualAreaRings(1, out), "out"},
		{SpinSynthesis(0, a[:3], top, n, mapValue, work), "coefficients"},
		{SpinSynthesis(0, a, top, n, mapValue[:5], work), "map"},
		{SpinSynthesis(0, a, top, n, mapValue, work[:2]), "scratch"},
		{SpinSynthesis(-3, a, top, n, mapValue, work), "spin"},
		{SpinSynthesis(0, a, top, 0, mapValue, work), "n_side"},
		{SpinSynthesis(0, bad, top, n, mapValue, work), "coefficients"},
		{SpinAnalysis(0, mapValue[:4], n, top, c, work), "map"},
	}
	_, e1 := EqualAreaPixels(0)
	_, e2 := SpinCoefficientIndex(5000, 0, 0)
	_, e3 := SpinCoefficientIndex(1, 2, 0)
	_, e4 := SpinCoefficientIndex(1, 0, 1)
	cases = append(cases, struct {
		err  error
		name string
	}{e1, "n_side"}, struct {
		err  error
		name string
	}{e2, "top"}, struct {
		err  error
		name string
	}{e3, "l"}, struct {
		err  error
		name string
	}{e4, "m"})
	for i, k := range cases {
		if got := inputName(k.err); got != k.name {
			t.Errorf("case %d: named %q, want %q (%v)", i, got, k.name, k.err)
		}
	}
	nan, inf := math.NaN(), math.Inf(1)
	for _, s := range [][]float64{{-1}, {nan}, {inf}, {1, 1, 1}} {
		v := make([]ComplexVariance[float64], 12)
		if got := inputName(SpinSynthesisU(0, a, s, top, n, mapValue, v, work)); got != "std_dev" {
			t.Errorf("synthesis_u %v: %q", s, got)
		}
		vc := make([]ComplexVariance[float64], 4)
		if got := inputName(SpinAnalysisU(0, mapValue, s, n, top, c, vc, work)); got != "std_dev" {
			t.Errorf("analysis_u %v: %q", s, got)
		}
	}
}

func TestSpinSynthesisUMatchesDirectSumAndBits(t *testing.T) {
	n, top := 2, 3
	seed := uint64(11)
	for _, spin := range []int32{-2, 0, 1, 2} {
		a := spinCoefficients(top, &seed)
		sd := make([]float64, 2*len(a))
		for i := range sd {
			sd[i] = math.Abs(random(&seed))
		}
		mapValue, plain := make([]Complex[float64], 48), make([]Complex[float64], 48)
		variance := make([]ComplexVariance[float64], 48)
		work := make([]float64, SpinScratchLen(top))
		if err := SpinSynthesis(spin, a, top, n, plain, work); err != nil {
			t.Fatal(err)
		}
		if err := SpinSynthesisU(spin, a, sd, top, n, mapValue, variance, work); err != nil {
			t.Fatal(err)
		}
		for i := range plain {
			if mapValue[i] != plain[i] {
				t.Fatalf("spin %d pixel %d: bits differ", spin, i)
			}
		}
		for p, px := range spinPixels(t, n) {
			checkSynthesisVariance(t, spin, top, a, sd, px, variance[p])
		}
		zero := make([]ComplexVariance[float64], 48)
		if err := SpinSynthesisU(spin, a, []float64{0}, top, n, mapValue, zero, work); err != nil {
			t.Fatal(err)
		}
		for _, v := range zero {
			if v != (ComplexVariance[float64]{}) {
				t.Fatal("variance not zero", v)
			}
		}
	}
}

func checkSynthesisVariance(t *testing.T, spin int32, top int, a, sd []float64, px pixel, v ComplexVariance[float64]) {
	t.Helper()
	var s0, s1, s2 float64
	for l := absInt32(spin); l <= top; l++ {
		for m := -int32(l); m <= int32(l); m++ {
			y, err := SpinValue(spin, m, l, math.Acos(px.z))
			if err != nil {
				t.Fatal(err)
			}
			c, s := math.Cos(float64(m)*px.phi)*y, math.Sin(float64(m)*px.phi)*y
			k := mustIndex(t, top, l, m)
			vr, vi := sd[2*k]*sd[2*k], sd[2*k+1]*sd[2*k+1]
			s0 += c*c*vr + s*s*vi
			s1 += s*s*vr + c*c*vi
			s2 += c * s * (vr - vi)
		}
	}
	if math.Abs(v.Re-s0) > 1e-11 || math.Abs(v.Im-s1) > 1e-11 || math.Abs(v.Covariance-s2) > 1e-11 {
		t.Fatalf("spin %d: %v vs %g %g %g", spin, v, s0, s1, s2)
	}
	_ = a
}

func TestSpinAnalysisUMatchesDirectSumAndBits(t *testing.T) {
	n, top := 2, 3
	seed := uint64(5)
	w := math.Pi / (3.0 * 4.0)
	for _, spin := range []int32{-1, 0, 2} {
		mapValue := make([]Complex[float64], 48)
		for i := range mapValue {
			re := random(&seed)
			mapValue[i] = NewComplex(re, random(&seed))
		}
		sd := make([]float64, 96)
		for i := range sd {
			sd[i] = math.Abs(random(&seed))
		}
		a := make([]Complex[float64], (top+1)*(top+1))
		plain := make([]Complex[float64], len(a))
		variance := make([]ComplexVariance[float64], len(a))
		work := make([]float64, SpinScratchLen(top))
		if err := SpinAnalysis(spin, mapValue, n, top, plain, work); err != nil {
			t.Fatal(err)
		}
		if err := SpinAnalysisU(spin, mapValue, sd, n, top, a, variance, work); err != nil {
			t.Fatal(err)
		}
		for i := range a {
			if a[i] != plain[i] {
				t.Fatalf("spin %d coefficient %d: bits differ", spin, i)
			}
		}
		grid := spinPixels(t, n)
		for l := absInt32(spin); l <= top; l++ {
			for m := -int32(l); m <= int32(l); m++ {
				var s0, s1, s2 float64
				for p, px := range grid {
					y0, err := SpinValue(spin, m, l, math.Acos(px.z))
					if err != nil {
						t.Fatal(err)
					}
					y := w * y0
					c, s := math.Cos(float64(m)*px.phi), math.Sin(float64(m)*px.phi)
					vr, vi := sd[2*p]*sd[2*p], sd[2*p+1]*sd[2*p+1]
					s0 += y * y * (c*c*vr + s*s*vi)
					s1 += y * y * (c*c*vi + s*s*vr)
					s2 += y * y * s * c * (vi - vr)
				}
				v := variance[mustIndex(t, top, l, m)]
				if math.Abs(v.Re-s0) > 1e-12 || math.Abs(v.Im-s1) > 1e-12 || math.Abs(v.Covariance-s2) > 1e-12 {
					t.Fatalf("spin %d l %d m %d: %v vs %g %g %g", spin, l, m, v, s0, s1, s2)
				}
			}
		}
	}
}

func TestSpinMonteCarloAgreesWithVariance(t *testing.T) {
	// The transforms are linear, so the variance is exact: a fixed-seed run agrees within the
	// sampling error.
	n, top, runs := 1, 1, 4000
	seed := uint64(99)
	mapValue := make([]Complex[float64], 12)
	for i := range mapValue {
		mapValue[i] = NewComplex(float64(i), 1)
	}
	sd := make([]float64, 24)
	for i := range sd {
		sd[i] = 0.1 + 0.05*float64(i%3)
	}
	work := make([]float64, SpinScratchLen(top))
	a := make([]Complex[float64], 4)
	variance := make([]ComplexVariance[float64], 4)
	if err := SpinAnalysisU(2, mapValue, sd, n, top, a, variance, work); err != nil {
		t.Fatal(err)
	}
	sums := make([][2]float64, 4)
	gauss := func() float64 {
		// The sum of 12 uniforms minus 6 is close to a unit normal.
		g := -6.0
		for range 12 {
			g += 0.5*random(&seed) + 0.5
		}
		return g
	}
	for range runs {
		noisy := make([]Complex[float64], 12)
		for i, v := range mapValue {
			re := v.Re + sd[2*i]*gauss()
			noisy[i] = NewComplex(re, v.Im+sd[2*i+1]*gauss())
		}
		b := make([]Complex[float64], 4)
		if err := SpinAnalysis(2, noisy, n, top, b, work); err != nil {
			t.Fatal(err)
		}
		for i := range sums {
			sums[i][0] += math.Pow(b[i].Re-a[i].Re, 2) / float64(runs)
			sums[i][1] += math.Pow(b[i].Im-a[i].Im, 2) / float64(runs)
		}
	}
	for i, v := range variance {
		// The relative sampling error of a variance is about 0.022; allow more than 5 sigma.
		if v.Re > 0 && (math.Abs(sums[i][0]/v.Re-1) >= 0.12 || math.Abs(sums[i][1]/v.Im-1) >= 0.12) {
			t.Fatalf("item %d: %v vs %v", i, sums[i], v)
		}
	}
}

func maxError(a, b []Complex[float64]) float64 {
	size, worst := 0.0, 0.0
	for i, y := range a {
		size = max(size, math.Hypot(y.Re, y.Im))
		worst = max(worst, math.Hypot(b[i].Re-y.Re, b[i].Im-y.Im))
	}
	return worst / size
}

func TestSpinAnalysisErrorIsMeasuredAndRefinementReducesIt(t *testing.T) {
	n, top := 8, 15
	for _, spin := range []int32{0, 2} {
		seed := uint64(3)
		a := spinCoefficients(top, &seed)
		for l := range absInt32(spin) {
			for m := -int32(l); m <= int32(l); m++ {
				a[mustIndex(t, top, l, m)] = Complex[float64]{}
			}
		}
		mapValue := make([]Complex[float64], 12*n*n)
		work := make([]float64, SpinScratchLen(top))
		if err := SpinSynthesis(spin, a, top, n, mapValue, work); err != nil {
			t.Fatal(err)
		}
		b := make([]Complex[float64], len(a))
		if err := SpinAnalysis(spin, mapValue, n, top, b, work); err != nil {
			t.Fatal(err)
		}
		plain := maxError(a, b)
		buffers := RefineBuffers[float64]{
			Residual: append([]Complex[float64](nil), mapValue...),
			Delta:    append([]Complex[float64](nil), b...),
			Scratch:  work,
		}
		if err := SpinAnalysisRefined(spin, mapValue, n, top, 3, b, buffers); err != nil {
			t.Fatal(err)
		}
		refined := maxError(a, b)
		t.Logf("spin %d: plain %e, refined %e", spin, plain, refined)
		if !(refined < plain) {
			t.Fatalf("spin %d: refined %g, plain %g", spin, refined, plain)
		}
	}
}

func TestSpinAnalysisRefinedChecksBufferLengths(t *testing.T) {
	mapValue := make([]Complex[float64], 12)
	a := make([]Complex[float64], 4)
	work := make([]float64, SpinScratchLen(1))
	bufs := RefineBuffers[float64]{Residual: make([]Complex[float64], 11), Delta: make([]Complex[float64], 4), Scratch: work}
	if got := inputName(SpinAnalysisRefined(0, mapValue, 1, 1, 1, a, bufs)); got != "residual" {
		t.Fatal(got)
	}
	bufs.Residual, bufs.Delta = make([]Complex[float64], 12), make([]Complex[float64], 3)
	if got := inputName(SpinAnalysisRefined(0, mapValue, 1, 1, 1, a, bufs)); got != "delta" {
		t.Fatal(got)
	}
	// The constant map of the Rust example.
	for i := range mapValue {
		mapValue[i] = NewComplex(1, 0)
	}
	bufs.Delta = make([]Complex[float64], 4)
	if err := SpinAnalysisRefined(0, mapValue, 1, 1, 2, a, bufs); err != nil {
		t.Fatal(err)
	}
	if math.Abs(a[1].Re-2*math.Sqrt(math.Pi)) > 1e-3 {
		t.Fatal(a[1])
	}
}

func TestSpinFloat32TransformRuns(t *testing.T) {
	a := make([]Complex[float32], 4)
	a[1] = NewComplex(float32(2*math.Sqrt(math.Pi)), 0)
	mapValue := make([]Complex[float32], 12)
	work := make([]float32, SpinScratchLen(1))
	if err := SpinSynthesis(0, a, 1, 1, mapValue, work); err != nil {
		t.Fatal(err)
	}
	if math.Abs(float64(mapValue[0].Re)-1) > 1e-5 {
		t.Fatal(mapValue[0])
	}
}
