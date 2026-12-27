//go:build cgo

package shtcgo

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"testing"

	sht "ricemath.com/sht"
	"ricemath.com/sht/internal/fixture"
)

// backend holds the functions of one package that the fixture rows use, for one float type.
type backend[T sht.Float] struct {
	gauss     func(cosines, weights []T) error
	column    func(m int, cosine T, out []T) error
	value     func(m, degree int, x T) (T, error)
	rings     func(rings sht.Rings, cosines, weights []T) error
	synthAt   func(c []sht.Complex[T], top int, longitude, cosine T) (T, error)
	wigner    func(l int, beta T, out []T) error
	rotate    func(c []sht.Complex[T], top int, alpha, beta, gamma T, scratch []T) error
	power     func(c []sht.Complex[T], top int, out []T) error
	spin      func(spin, m int32, degree int, theta T) (T, error)
	equalArea func(nSide int, out []T) error
	polar     func(v sht.Complex[T], variance sht.ComplexVariance[T]) (sht.Polar[T], error)
}

func pureBackend[T sht.Float]() backend[T] {
	return backend[T]{
		gauss: sht.GaussLegendreRings[T], column: sht.LegendreColumn[T], value: sht.LegendreValue[T],
		rings: sht.RingWeights[T], synthAt: sht.SynthesisAt[T], wigner: sht.WignerD[T],
		rotate: sht.Rotate[T], power: sht.PowerSpectrum[T], spin: sht.SpinValue[T],
		equalArea: sht.EqualAreaRings[T], polar: sht.NewPolar[T],
	}
}

func cgoBackend64() backend[float64] {
	return backend[float64]{
		gauss: GaussLegendreRings, column: LegendreColumn, value: LegendreValue,
		rings: RingWeights, synthAt: SynthesisAt, wigner: WignerD,
		rotate: Rotate, power: PowerSpectrum, spin: SpinValue,
		equalArea: EqualAreaRings, polar: NewPolar,
	}
}

func cgoBackend32() backend[float32] {
	return backend[float32]{
		gauss: GaussLegendreRingsF32, column: LegendreColumnF32, value: LegendreValueF32,
		rings: RingWeightsF32, synthAt: SynthesisAtF32, wigner: WignerDF32,
		rotate: RotateF32, power: PowerSpectrumF32, spin: SpinValueF32,
		equalArea: EqualAreaRingsF32, polar: NewPolarF32,
	}
}

// fixtureRow is one row of values.tsv.
type fixtureRow struct {
	function, errKind, value string
	args                     []string
	scale                    float64
}

func readRows(t testing.TB, function string) []fixtureRow {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "..", "tests", "fixtures", "values.tsv"))
	if err != nil {
		t.Fatalf("fixture: %v", err)
	}
	var found []fixtureRow
	for _, c := range table.Rows {
		if c[0] != function {
			continue
		}
		r := fixtureRow{function: function, args: strings.Split(c[1], ";"), errKind: c[2], value: c[3]}
		if c[4] != "" {
			if r.scale, err = strconv.ParseFloat(c[4], 64); err != nil {
				t.Fatalf("scale %q: %v", c[4], err)
			}
		}
		found = append(found, r)
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

func list(t testing.TB, text string) []float64 {
	t.Helper()
	var out []float64
	for _, item := range strings.Split(text, ",") {
		if item == "" {
			continue
		}
		v, ok, err := fixture.Float(item)
		if err != nil || !ok {
			t.Fatalf("list item %q", item)
		}
		out = append(out, v)
	}
	return out
}

func num(t testing.TB, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func whole(t testing.TB, s string) int {
	t.Helper()
	v, err := strconv.Atoi(s)
	if err != nil {
		t.Fatalf("integer %q: %v", s, err)
	}
	return v
}

func pairs[T sht.Float](flat []float64) []sht.Complex[T] {
	out := make([]sht.Complex[T], len(flat)/2)
	for i := range out {
		out[i] = sht.NewComplex(T(flat[2*i]), T(flat[2*i+1]))
	}
	return out
}

func ringsOf(t testing.TB, name string, n int) sht.Rings {
	t.Helper()
	switch name {
	case "clenshaw_curtis":
		return sht.NewClenshawCurtis(n)
	case "fejer":
		return sht.NewFejer(n)
	case "driscoll_healy":
		return sht.NewDriscollHealy(n)
	}
	t.Fatalf("unknown ring fixture %s", name)
	return sht.Rings{}
}

// runRow calls the function of a fixture row and gives the values as float64.
func runRow[T sht.Float](t testing.TB, b backend[T], r fixtureRow) ([]float64, error) {
	t.Helper()
	a := r.args
	switch r.function {
	case "gauss_legendre_rings":
		n := whole(t, a[0])
		both := make([]T, 2*n)
		err := b.gauss(both[:n], both[n:])
		return widen(both), err
	case "legendre_column":
		m, top := whole(t, a[0]), whole(t, a[1])
		out := make([]T, top-m+1)
		err := b.column(m, T(num(t, a[2])), out)
		return widen(out), err
	case "legendre_value":
		v, err := b.value(whole(t, a[0]), whole(t, a[1]), T(num(t, a[2])))
		return []float64{float64(v)}, err
	case "ring_weights":
		n := whole(t, a[1])
		z, w := make([]T, n), make([]T, n)
		err := b.rings(ringsOf(t, a[0], n), z, w)
		return widen(w), err
	case "synthesis_at":
		v, err := b.synthAt(pairs[T](list(t, a[3])), whole(t, a[0]), T(num(t, a[1])), T(num(t, a[2])))
		return []float64{float64(v)}, err
	}
	return runMore(t, b, r)
}

// runMore is the second half of runRow.
func runMore[T sht.Float](t testing.TB, b backend[T], r fixtureRow) ([]float64, error) {
	t.Helper()
	a := r.args
	switch r.function {
	case "wigner_d":
		l := whole(t, a[0])
		out := make([]T, (2*l+1)*(2*l+1))
		err := b.wigner(l, T(num(t, a[1])), out)
		return widen(out), err
	case "rotate":
		top := whole(t, a[0])
		c := pairs[T](list(t, a[4]))
		scratch := make([]T, (2*top+1)*(2*top+1)+2*(top+1))
		err := b.rotate(c, top, T(num(t, a[1])), T(num(t, a[2])), T(num(t, a[3])), scratch)
		flat := make([]float64, 0, 2*len(c))
		for _, v := range c {
			flat = append(flat, float64(v.Re), float64(v.Im))
		}
		return flat, err
	case "power_spectrum":
		top := whole(t, a[0])
		out := make([]T, top+1)
		err := b.power(pairs[T](list(t, a[1])), top, out)
		return widen(out), err
	case "spin_value":
		v, err := b.spin(small(t, a[0]), small(t, a[1]), whole(t, a[2]), T(num(t, a[3])))
		return []float64{float64(v)}, err
	case "equal_area_rings":
		n := whole(t, a[0])
		out := make([]T, 3*(4*n-1))
		err := b.equalArea(n, out)
		return widen(out), err
	case "polar":
		p, err := b.polar(sht.NewComplex(T(num(t, a[0])), T(num(t, a[1]))),
			sht.ComplexVariance[T]{Re: T(num(t, a[2])), Im: T(num(t, a[3])), Covariance: T(num(t, a[4]))})
		return []float64{float64(p.Amplitude), float64(p.AmplitudeStdDev), float64(p.Phase), float64(p.PhaseStdDev)}, err
	}
	t.Fatalf("no adapter for %s", r.function)
	return nil, nil
}

// small parses an int32 argument.
func small(t testing.TB, s string) int32 {
	t.Helper()
	v, err := strconv.ParseInt(s, 10, 32)
	if err != nil {
		t.Fatalf("int32 %q: %v", s, err)
	}
	return int32(v)
}

func widen[T sht.Float](s []T) []float64 {
	out := make([]float64, len(s))
	for i, v := range s {
		out[i] = float64(v)
	}
	return out
}

// limit is the allowed error of the replay helper of package sht for each function.
func limit[T sht.Float](function string, scale, expected float64) float64 {
	e := math.Ldexp(1, -52)
	if T(16777217) == T(16777216) {
		e = math.Ldexp(1, -23)
	}
	switch function {
	case "gauss_legendre_rings":
		return 8 * e
	case "legendre_column", "legendre_value":
		// A value below the smallest normal float32 may be 0 in float32.
		floor := 0.0
		if e > 1e-10 && function == "legendre_value" {
			floor = math.SmallestNonzeroFloat32 * (1 << 23)
		}
		return max(32768*e*scale, floor)
	case "ring_weights":
		return 64 * e * scale
	case "wigner_d", "spin_value", "equal_area_rings":
		return 128 * e * scale
	case "polar":
		if e < 1e-10 {
			return 1e-14 * (1 + math.Abs(expected))
		}
		return 256 * e * (1 + math.Abs(expected))
	}
	return 256 * e * scale
}

// kindName gives the error kind of err in the words of package sht.
func kindName(err error) string {
	switch {
	case err == nil:
		return "none"
	case errors.Is(err, sht.ErrInvalidInput):
		return "invalid"
	case errors.Is(err, sht.ErrLength):
		return "length"
	case errors.Is(err, sht.ErrOverflow):
		return "overflow"
	}
	return "other"
}

// argumentName gives the input name of an error of package sht.
func argumentName(err error) string {
	var in *sht.InvalidInputError
	var ln *sht.LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	return ""
}

var fixtureFunctions = []string{
	"gauss_legendre_rings", "legendre_column", "legendre_value", "ring_weights", "synthesis_at",
	"wigner_d", "rotate", "power_spectrum", "spin_value", "equal_area_rings", "polar",
}

// agree runs every row of every fixture function in both packages for one float type.
func agree[T sht.Float](t *testing.T, name string, c backend[T]) {
	t.Helper()
	p := pureBackend[T]()
	total, equal := 0, 0
	for _, fn := range fixtureFunctions {
		rows := readRows(t, fn)
		fnEqual := 0
		for i, r := range rows {
			gotC, errC := runRow(t, c, r)
			gotP, errP := runRow(t, p, r)
			where := fmt.Sprintf("%s %s row %d (%s)", name, fn, i, strings.Join(r.args, ";"))
			if kindName(errC) != kindName(errP) || argumentName(errC) != argumentName(errP) {
				t.Errorf("%s: cgo error %v, pure Go error %v", where, errC, errP)
				continue
			}
			if r.errKind != "" {
				if errC == nil {
					t.Errorf("%s: no error, want %s", where, r.errKind)
				}
				continue
			}
			if errC != nil {
				t.Errorf("%s: error %v", where, errC)
				continue
			}
			want := list(t, r.value)
			if len(gotC) != len(want) || len(gotP) != len(want) {
				t.Errorf("%s: %d and %d values, want %d", where, len(gotC), len(gotP), len(want))
				continue
			}
			for k, w := range want {
				lim := limit[T](fn, r.scale, w)
				total++
				if math.Float64bits(gotC[k]) == math.Float64bits(gotP[k]) {
					equal++
					fnEqual++
				}
				if !(math.Abs(gotC[k]-w) <= lim) || !(math.Abs(gotP[k]-w) <= lim) || !(math.Abs(gotC[k]-gotP[k]) <= 2*lim) {
					t.Errorf("%s item %d: cgo %v, pure Go %v, want %v, limit %g", where, k, gotC[k], gotP[k], w, lim)
				}
			}
		}
		t.Logf("%s %s: %d rows", name, fn, len(rows))
	}
	t.Logf("%s: %d of %d values have equal bits", name, equal, total)
}

// Given each function and the rows of values.tsv, when the agreement test runs, then cgo and pure
// Go agree within twice the replay limit on every row.
func TestCgoAndPureGoAgreeOnEveryFixtureRow(t *testing.T) {
	agree(t, "float64", cgoBackend64())
	agree(t, "float32", cgoBackend32())
}

// callPair calls the same invalid input in both packages.
type callPair struct {
	name string
	cgo  func() error
	pure func() error
}

func invalidCalls() []callPair {
	z3, w3, w2 := make([]float64, 3), make([]float64, 3), make([]float64, 2)
	grid := sht.Grid{Rings: sht.NewGaussLegendre(4), Longitudes: 8}
	return []callPair{
		{
			"rings count 0", func() error { return RingWeights(sht.NewFejer(0), nil, nil) },
			func() error { return sht.RingWeights(sht.NewFejer(0), nil, []float64(nil)) },
		},
		{
			"cosines length", func() error { return RingWeights(sht.NewFejer(3), w2, w3) },
			func() error { return sht.RingWeights(sht.NewFejer(3), w2, w3) },
		},
		{
			"weights length", func() error { return RingWeights(sht.NewFejer(3), z3, w2) },
			func() error { return sht.RingWeights(sht.NewFejer(3), z3, w2) },
		},
		{
			"column cosine", func() error { return LegendreColumn(0, 2, z3) },
			func() error { return sht.LegendreColumn(0, 2.0, z3) },
		},
		{
			"column cosine NaN", func() error { return LegendreColumn(0, math.NaN(), z3) },
			func() error { return sht.LegendreColumn(0, math.NaN(), z3) },
		},
		{
			"wigner length", func() error { return WignerD(1, 0.5, z3) },
			func() error { return sht.WignerD(1, 0.5, z3) },
		},
		{
			"power length", func() error { return PowerSpectrum(make([]sht.Complex[float64], 2), 1, z3) },
			func() error { return sht.PowerSpectrum(make([]sht.Complex[float64], 2), 1, z3) },
		},
		{
			"synthesis top", func() error { return Synthesis(nil, -1, grid, nil, nil) },
			func() error { return sht.Synthesis[float64](nil, -1, grid, nil, nil) },
		},
		{
			"spin column", func() error { return SpinColumn(1, 0, math.NaN(), z3) },
			func() error { return sht.SpinColumn(1, 0, math.NaN(), z3) },
		},
		{
			"equal area length", func() error { return EqualAreaRings(2, z3) },
			func() error { return sht.EqualAreaRings(2, z3) },
		},
	}
}

// Given an invalid input, when each package is called, then the error has the same type and
// the same input name.
func TestInvalidInputGivesTheSameErrorTypeAndName(t *testing.T) {
	for _, c := range invalidCalls() {
		errC, errP := c.cgo(), c.pure()
		if errP == nil {
			t.Errorf("%s: the pure Go call gave no error", c.name)
			continue
		}
		if fmt.Sprintf("%T", errC) != fmt.Sprintf("%T", errP) || argumentName(errC) != argumentName(errP) {
			t.Errorf("%s: cgo error %T %v, pure Go error %T %v", c.name, errC, errC, errP, errP)
		}
	}
	_, err := NewPolar(sht.NewComplex(0.0, 0.0), sht.ComplexVariance[float64]{Re: 1, Im: 1})
	var in *sht.InvalidInputError
	if !errors.As(err, &in) || in.Name != "value" {
		t.Errorf("polar of zero: %v", err)
	}
}

// Given the index and length functions, when both packages run, then they agree.
func TestIndexAndLengthFunctionsAgree(t *testing.T) {
	for top := 0; top < 20; top++ {
		for l := 0; l <= top; l++ {
			for m := 0; m <= l; m++ {
				a, errA := CoefficientIndex(top, l, m)
				b, errB := sht.CoefficientIndex(top, l, m)
				if errA != nil || errB != nil || a != b {
					t.Fatalf("index %d %d %d: %d %v, %d %v", top, l, m, a, errA, b, errB)
				}
			}
		}
		if got, want := SpinScratchLen(top), sht.SpinScratchLen(top); got != want {
			t.Fatalf("spin scratch %d: %d, %d", top, got, want)
		}
	}
	for n := 1; n < 6; n++ {
		a, errA := EqualAreaPixels(n)
		b, errB := sht.EqualAreaPixels(n)
		if errA != nil || errB != nil || a != b {
			t.Fatalf("pixels %d: %d %v, %d %v", n, a, errA, b, errB)
		}
	}
	a, errA := SpinCoefficientIndex(4, 3, -2)
	b, errB := sht.SpinCoefficientIndex(4, 3, -2)
	if errA != nil || errB != nil || a != b {
		t.Fatalf("spin index: %d %v, %d %v", a, errA, b, errB)
	}
	grid := sht.Grid{Rings: sht.NewGaussLegendre(5), Longitudes: 11}
	c, errC := GridScratchLen(grid, 4)
	d, errD := grid.ScratchLen(4)
	if errC != nil || errD != nil || c != d {
		t.Fatalf("grid scratch: %d %v, %d %v", c, errC, d, errD)
	}
}

// Given a map and coefficients, when the transforms run in both packages, then they agree.
func TestTransformsAgree(t *testing.T) {
	const top = 5
	count := (top + 1) * (top + 2) / 2
	coefficients := make([]sht.Complex[float64], count)
	for i := range coefficients {
		coefficients[i] = sht.NewComplex(math.Sin(float64(i)+1), math.Cos(float64(i)*0.7))
	}
	for l := 0; l <= top; l++ {
		idx, _ := sht.CoefficientIndex(top, l, 0)
		coefficients[idx].Im = 0
	}
	grid := sht.Grid{Rings: sht.NewGaussLegendre(top + 1), Longitudes: 2*top + 2}
	scratchLen, err := grid.ScratchLen(top)
	if err != nil {
		t.Fatal(err)
	}
	size := grid.Rings.Count * grid.Longitudes
	mapC, mapP := make([]float64, size), make([]float64, size)
	if err := Synthesis(coefficients, top, grid, mapC, make([]float64, scratchLen)); err != nil {
		t.Fatal(err)
	}
	if err := sht.Synthesis(coefficients, top, grid, mapP, make([]float64, scratchLen)); err != nil {
		t.Fatal(err)
	}
	near(t, "synthesis", mapC, mapP, 1e-12)
	backC, backP := make([]sht.Complex[float64], count), make([]sht.Complex[float64], count)
	if err := Analysis(mapC, grid, top, backC, make([]float64, scratchLen)); err != nil {
		t.Fatal(err)
	}
	if err := sht.Analysis(mapP, grid, top, backP, make([]float64, scratchLen)); err != nil {
		t.Fatal(err)
	}
	near(t, "analysis", flat(backC), flat(backP), 1e-12)
	near(t, "round trip", flat(backC), flat(coefficients), 1e-10)
}

// Given spin coefficients, when the spin transforms run in both packages, then they agree.
func TestSpinTransformsAgree(t *testing.T) {
	const spinTop, nSide = 3, 2
	spinCoefficients := make([]sht.Complex[float64], (spinTop+1)*(spinTop+1))
	for i := range spinCoefficients {
		spinCoefficients[i] = sht.NewComplex(math.Cos(float64(i)), 0.5*math.Sin(float64(i)))
	}
	pixels := 12 * nSide * nSide
	sc := make([]float64, sht.SpinScratchLen(spinTop))
	sm1, sm2 := make([]sht.Complex[float64], pixels), make([]sht.Complex[float64], pixels)
	if err := SpinSynthesis(2, spinCoefficients, spinTop, nSide, sm1, sc); err != nil {
		t.Fatal(err)
	}
	if err := sht.SpinSynthesis(2, spinCoefficients, spinTop, nSide, sm2, sc); err != nil {
		t.Fatal(err)
	}
	near(t, "spin synthesis", flat(sm1), flat(sm2), 1e-12)
	sa1, sa2 := make([]sht.Complex[float64], len(spinCoefficients)), make([]sht.Complex[float64], len(spinCoefficients))
	if err := SpinAnalysis(2, sm1, nSide, spinTop, sa1, sc); err != nil {
		t.Fatal(err)
	}
	if err := sht.SpinAnalysis(2, sm2, nSide, spinTop, sa2, sc); err != nil {
		t.Fatal(err)
	}
	near(t, "spin analysis", flat(sa1), flat(sa2), 1e-12)
}

func flat(c []sht.Complex[float64]) []float64 {
	out := make([]float64, 0, 2*len(c))
	for _, v := range c {
		out = append(out, v.Re, v.Im)
	}
	return out
}

func near(t *testing.T, name string, a, b []float64, tol float64) {
	t.Helper()
	if len(a) != len(b) {
		t.Fatalf("%s: lengths %d and %d", name, len(a), len(b))
	}
	for i := range a {
		if !(math.Abs(a[i]-b[i]) <= tol) {
			t.Fatalf("%s item %d: %v and %v", name, i, a[i], b[i])
		}
	}
}

// Given 8 goroutines with different invalid and valid inputs, when they call the cgo functions at
// once, then each gets the error or value of its own call.
func TestConcurrentCallsKeepTheirOwnResults(t *testing.T) {
	const workers, rounds = 8, 300
	var wg sync.WaitGroup
	failures := make(chan string, workers)
	for w := range workers {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for round := range rounds {
				if msg := oneCall(w, round); msg != "" {
					failures <- msg
					return
				}
			}
		}()
	}
	wg.Wait()
	close(failures)
	for msg := range failures {
		t.Error(msg)
	}
}

// oneCall makes a call that depends on the worker. Even workers make valid calls, odd workers
// make invalid calls, and each checks the exact result of its own call.
func oneCall(w, round int) string {
	if w%2 == 0 {
		m, degree, x := w, w+3+round%4, 0.1*float64(w+1)
		got, err := LegendreValue(m, degree, x)
		want, wantErr := sht.LegendreValue(m, degree, x)
		if err != nil || wantErr != nil || math.Abs(got-want) > 1e-13 {
			return fmt.Sprintf("worker %d: value %v %v, want %v %v", w, got, err, want, wantErr)
		}
		return ""
	}
	n := 2 + w%3
	var err error
	var name string
	switch w % 3 {
	case 0:
		err, name = RingWeights(sht.NewFejer(n), make([]float64, n+1), make([]float64, n)), "cosines"
	case 1:
		err, name = RingWeights(sht.NewFejer(0), nil, nil), "rings"
	default:
		err, name = LegendreColumn(0, 3+float64(w), make([]float64, 2)), "cosine"
	}
	if err == nil || argumentName(err) != name {
		return fmt.Sprintf("worker %d: error %v, want an error that names %s", w, err, name)
	}
	if (name == "cosines") != errors.Is(err, sht.ErrLength) {
		return fmt.Sprintf("worker %d: error kind of %v", w, err)
	}
	return ""
}

// firstGood gives the arguments of the first row of a function that is not an error row.
func firstGood(b *testing.B, function string) fixtureRow {
	b.Helper()
	for _, r := range readRows(b, function) {
		if r.errKind == "" {
			return r
		}
	}
	b.Fatalf("no good row for %s", function)
	return fixtureRow{}
}

func benchRingWeights(b *testing.B, call func(sht.Rings, []float64, []float64) error) {
	r := firstGood(b, "ring_weights")
	n := whole(b, r.args[1])
	rings := ringsOf(b, r.args[0], n)
	z, w := make([]float64, n), make([]float64, n)
	b.ResetTimer()
	for range b.N {
		if err := call(rings, z, w); err != nil {
			b.Fatal(err)
		}
	}
}

func benchLegendreColumn(b *testing.B, call func(int, float64, []float64) error) {
	r := firstGood(b, "legendre_column")
	m, top, x := whole(b, r.args[0]), whole(b, r.args[1]), num(b, r.args[2])
	out := make([]float64, top-m+1)
	b.ResetTimer()
	for range b.N {
		if err := call(m, x, out); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkRingWeightsGo(b *testing.B) { benchRingWeights(b, sht.RingWeights[float64]) }

func BenchmarkRingWeightsCgo(b *testing.B) { benchRingWeights(b, RingWeights) }

func BenchmarkLegendreColumnGo(b *testing.B) { benchLegendreColumn(b, sht.LegendreColumn[float64]) }

func BenchmarkLegendreColumnCgo(b *testing.B) { benchLegendreColumn(b, LegendreColumn) }

// TestWorkLenMatchesPureGo checks that the C library gives the work lengths of package sht.
func TestWorkLenMatchesPureGo(t *testing.T) {
	if got, want := VectorWorkLen(3, 2), sht.VectorWorkLen(3, 2); got != want {
		t.Fatalf("VectorWorkLen = %d, want %d", got, want)
	}
	if got, want := DecoupleWorkLen(5), sht.DecoupleWorkLen(5); got != want {
		t.Fatalf("DecoupleWorkLen = %d, want %d", got, want)
	}
	if got, want := ApodisedCapWorkLen(10), sht.ApodisedCapWorkLen(10); got != want {
		t.Fatalf("ApodisedCapWorkLen = %d, want %d", got, want)
	}
	if VectorWorkLenF32(3, 2) != VectorWorkLen(3, 2) || DecoupleWorkLenF32(5) != 50 || ApodisedCapWorkLenF32(10) != ApodisedCapWorkLen(10) {
		t.Fatal("float32 forms differ")
	}
}
