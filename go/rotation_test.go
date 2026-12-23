package sht

import (
	"math"
	"testing"
)

func pairs[T Float](flat []float64) []Complex[T] {
	out := make([]Complex[T], len(flat)/2)
	for i := range out {
		out[i] = NewComplex(fromF64[T](flat[2*i]), fromF64[T](flat[2*i+1]))
	}
	return out
}

// rotateRow calls Rotate for the arguments of one fixture row and gives the flat coefficients.
func rotateRow[T Float](args []string) ([]T, error) {
	top, err := integer(args[0])
	if err != nil {
		return nil, err
	}
	angles, err := floatArgs(args[1:4])
	if err != nil {
		return nil, err
	}
	flat, err := list(args[4])
	if err != nil {
		return nil, err
	}
	a := pairs[T](flat)
	scratch := make([]T, (2*top+1)*(2*top+1)+2*(top+1))
	err = Rotate(a, top, fromF64[T](angles[0]), fromF64[T](angles[1]), fromF64[T](angles[2]), scratch)
	out := make([]T, 0, 2*len(a))
	for _, v := range a {
		out = append(out, v.Re, v.Im)
	}
	return out, err
}

func rotationFixtures[T Float](t *testing.T) {
	t.Helper()
	eps := float64(epsilon[T]())
	d := replayLists(t, "wigner_d", true,
		func(args []string) ([]T, error) {
			l, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			beta, err := number(args[1])
			if err != nil {
				return nil, err
			}
			out := make([]T, (2*l+1)*(2*l+1))
			return out, WignerD(l, fromF64[T](beta), out)
		},
		func(scale, _ float64) float64 { return 128 * eps * scale })
	rot := replayLists(t, "rotate", true, rotateRow[T],
		func(scale, _ float64) float64 { return 256 * eps * scale })
	power := replayLists(t, "power_spectrum", true,
		func(args []string) ([]T, error) {
			top, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			flat, err := list(args[1])
			if err != nil {
				return nil, err
			}
			out := make([]T, top+1)
			return out, PowerSpectrum(pairs[T](flat), top, out)
		},
		func(scale, _ float64) float64 { return 256 * eps * scale })
	t.Logf("%s wigner_d: %v", typeName[T](), d)
	t.Logf("%s rotate: %v", typeName[T](), rot)
	t.Logf("%s power_spectrum: %v", typeName[T](), power)
	if d.rows != 12 || rot.rows != 2 || power.rows != 4 {
		t.Fatalf("rows %d %d %d", d.rows, rot.rows, power.rows)
	}
}

func TestRotationFixtureReplayFloat64AndFloat32(t *testing.T) {
	rotationFixtures[float64](t)
	rotationFixtures[float32](t)
}

func samples[T Float](top int) []Complex[T] {
	out := make([]Complex[T], (top+1)*(top+2)/2)
	for i := range out {
		out[i].Re = fromF64[T](math.Sin(float64(i) + 0.3))
		if i > top {
			out[i].Im = fromF64[T](math.Cos(float64(i) * 0.7))
		}
	}
	return out
}

func mustNil(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func rotationProperties[T Float](t *testing.T) {
	t.Helper()
	limit := 512 * float64(epsilon[T]())
	for _, top := range []int{0, 2, 7, 16, 32} {
		input := samples[T](top)
		a := append([]Complex[T](nil), input...)
		work := make([]T, (2*top+1)*(2*top+1)+2*(top+1))
		before, after := make([]T, top+1), make([]T, top+1)
		mustNil(t, PowerSpectrum(a, top, before))
		alpha, beta, gamma := fromF64[T](0.37), fromF64[T](1.19), fromF64[T](-0.83)
		mustNil(t, Rotate(a, top, alpha, beta, gamma, work))
		mustNil(t, PowerSpectrum(a, top, after))
		for l := range before {
			if math.Abs(float64(before[l])-float64(after[l])) >= limit {
				t.Fatalf("power changed: top %d degree %d", top, l)
			}
		}
		mustNil(t, Rotate(a, top, -gamma, -beta, -alpha, work))
		for i, x := range a {
			if math.Abs(float64(x.Re)-float64(input[i].Re)) >= limit || math.Abs(float64(x.Im)-float64(input[i].Im)) >= limit {
				t.Fatalf("inverse differs: top %d index %d", top, i)
			}
		}
		// A degree cannot receive power from another degree.
		clear(a)
		a[top] = NewComplex[T](1, 0)
		mustNil(t, Rotate(a, top, alpha, beta, gamma, work))
		mustNil(t, PowerSpectrum(a, top, after))
		for _, x := range after[:top] {
			if x != 0 {
				t.Fatalf("power leaked below degree %d", top)
			}
		}
	}
}

func TestRotationInversePowerAndDegreeLocality(t *testing.T) {
	rotationProperties[float64](t)
	rotationProperties[float32](t)
}

func wignerHighDegree[T Float](t *testing.T) {
	t.Helper()
	const l = 1024
	const n = 2*l + 1
	d := make([]T, n*n)
	betas := []float64{0.000_001, 0.5, math.Pi / 2, 2.25, math.Pi, -0.75}
	for _, beta := range betas {
		mustNil(t, WignerD(l, fromF64[T](beta), d))
		worst := max(orthonormalError(d, n), endpointError(d, n, beta))
		t.Logf("degree=1024 %s beta=%v max_error=%e", typeName[T](), beta, worst)
		if !(worst < 8192*float64(epsilon[T]())) {
			t.Fatalf("beta=%v error=%v", beta, worst)
		}
		for _, x := range d {
			if !isFinite(x) {
				t.Fatalf("beta=%v: not finite", beta)
			}
		}
	}
}

// orthonormalError gives the largest deviation of some dot products of rows of d from 0 or 1.
func orthonormalError[T Float](d []T, n int) float64 {
	worst := 0.0
	for _, r := range []int{0, 1, 255, 511, 1024, 1536, 2047, 2048} {
		for _, u := range []int{r, (r + 1) % n, (r + 37) % n} {
			dot := 0.0
			for j := range n {
				dot += float64(d[r*n+j]) * float64(d[u*n+j])
			}
			want := 0.0
			if r == u {
				want = 1
			}
			worst = max(worst, math.Abs(dot-want))
		}
	}
	return worst
}

// endpointError gives the largest deviation of the first row from its closed binomial form,
// which is independent of the recurrence.
func endpointError[T Float](d []T, n int, beta float64) float64 {
	worst := 0.0
	s, c := math.Sincos(beta / 2)
	logChoose := 0.0
	for b := range n {
		if b > 0 {
			logChoose += math.Log(float64(n-b) / float64(b))
		}
		want := math.Exp(0.5*logChoose + float64(n-1-b)*math.Log(math.Abs(c)) + float64(b)*math.Log(math.Abs(s)))
		if s < 0 && b%2 == 1 {
			want = -want
		}
		worst = max(worst, math.Abs(float64(d[b])-want))
	}
	return worst
}

func TestRotationDegree1024Stability(t *testing.T) {
	wignerHighDegree[float64](t)
	wignerHighDegree[float32](t)
}

func sigmas[T Float](count int) []T {
	out := make([]T, 2*count)
	for i := range out {
		out[i] = fromF64[T](0.01 * (float64(i) + 1))
	}
	return out
}

func rotateUncertaintyChecks[T Float](t *testing.T) {
	t.Helper()
	const top = 3
	input := samples[T](top)
	sigma := sigmas[T](len(input))
	a := append([]Complex[T](nil), input...)
	expected := append([]Complex[T](nil), input...)
	work := make([]T, 57)
	u := make([]ComplexVariance[T], len(input))
	alpha, beta, gamma := fromF64[T](0.7), fromF64[T](1.3), fromF64[T](-0.9)
	mustNil(t, Rotate(expected, top, alpha, beta, gamma, work))
	mustNil(t, RotateU(a, sigma, top, alpha, beta, gamma, u, work))
	for i := range a {
		if a[i] != expected[i] {
			t.Fatalf("values differ at %d: %v %v", i, a[i], expected[i])
		}
	}
	direct := make([]ComplexVariance[T], len(input))
	for j, s := range sigma {
		if j%2 == 1 && j/2 <= top {
			continue
		}
		basis := make([]Complex[T], len(input))
		if j%2 == 0 {
			basis[j/2].Re = s
		} else {
			basis[j/2].Im = s
		}
		mustNil(t, Rotate(basis, top, alpha, beta, gamma, work))
		for i, b := range basis {
			direct[i].Re += T(b.Re * b.Re)
			direct[i].Im += T(b.Im * b.Im)
			direct[i].Covariance += T(b.Re * b.Im)
		}
	}
	limit := 128 * float64(epsilon[T]())
	for i, x := range u {
		y := direct[i]
		if math.Abs(float64(x.Re-y.Re)) >= limit || math.Abs(float64(x.Im-y.Im)) >= limit ||
			math.Abs(float64(x.Covariance-y.Covariance)) >= limit {
			t.Fatalf("variance %d: %v %v", i, x, y)
		}
	}
	mustNil(t, RotateU(a, []T{0}, top, alpha, beta, gamma, u, work))
	for _, v := range u {
		if v != (ComplexVariance[T]{}) {
			t.Fatal("variance is not zero", v)
		}
	}
}

func powerUncertaintyChecks[T Float](t *testing.T) {
	t.Helper()
	const top = 3
	input := samples[T](top)
	sigma := sigmas[T](len(input))
	limit := 128 * float64(epsilon[T]())
	p, std, bias, ordinary := make([]T, top+1), make([]T, top+1), make([]T, top+1), make([]T, top+1)
	mustNil(t, PowerSpectrum(input, top, ordinary))
	mustNil(t, PowerSpectrumU(input, sigma, top, p, std, bias))
	for l := range p {
		if p[l] != ordinary[l] {
			t.Fatalf("power differs at %d", l)
		}
		variance, noise := 0.0, 0.0
		for m := 0; m <= l; m++ {
			i := coefficientIndex(top, l, m)
			weight := 2.0
			if m == 0 {
				weight = 1
			}
			weight /= float64(2*l + 1)
			sr, si := float64(sigma[2*i]), 0.0
			if m != 0 {
				si = float64(sigma[2*i+1])
			}
			variance += math.Pow(2*weight*float64(input[i].Re)*sr, 2) + math.Pow(2*weight*float64(input[i].Im)*si, 2)
			noise += weight * (sr*sr + si*si)
		}
		if math.Abs(float64(std[l])-math.Sqrt(variance)) >= limit || math.Abs(float64(bias[l])-noise) >= limit {
			t.Fatalf("degree %d: %v %v", l, std[l], bias[l])
		}
	}
	mustNil(t, PowerSpectrumU(input, []T{0}, top, p, std, bias))
	for l := range std {
		if std[l] != 0 || bias[l] != 0 {
			t.Fatal("not zero")
		}
	}
}

func TestRotationUncertaintyDirectSumsBitsAndZeros(t *testing.T) {
	rotateUncertaintyChecks[float64](t)
	rotateUncertaintyChecks[float32](t)
	powerUncertaintyChecks[float64](t)
	powerUncertaintyChecks[float32](t)
}

func TestPowerSpectrumInvalidInputsNameArgumentsAndPreserveOutputs(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 0)}
	out, std, bias := []float64{17}, []float64{17}, []float64{17}
	u := make([]ComplexVariance[float64], 1)
	work := make([]float64, 3)
	var none []float64
	inf := math.Inf(1)
	cases := make([]namedError, 0, 26)
	cases = append(cases,
		namedError{WignerD(math.MaxInt, 0, out), "l"},
		namedError{WignerD(1, 0, out), "out"},
		namedError{WignerD(0, math.NaN(), out), "beta"},
		namedError{Rotate(a, math.MaxInt, 0, 0, 0, work), "top"},
		namedError{Rotate(a, 0, 0, 0, 0, none), "scratch"},
		namedError{Rotate(a, 0, inf, 0, 0, work), "alpha"},
		namedError{Rotate(a, 0, 0, math.NaN(), 0, work), "beta"},
		namedError{Rotate(a, 0, 0, 0, -inf, work), "gamma"},
		namedError{Rotate(nil, 0, 0, 0, 0, work), "coefficients"},
		namedError{RotateU(a, []float64{0}, 0, 0, 0, 0, nil, work), "uncertainty"},
		namedError{PowerSpectrum(a, 0, none), "out"},
		namedError{PowerSpectrumU(a, []float64{0}, 0, out, nil, bias), "uncertainty"},
		namedError{PowerSpectrumU(a, []float64{0}, 0, out, std, nil), "noise_bias"})
	for _, s := range [][]float64{nil, {-1}, {math.NaN()}, {inf}, make([]float64, 3)} {
		cases = append(cases,
			namedError{RotateU(a, s, 0, 0, 0, 0, u, work), "std_dev"},
			namedError{PowerSpectrumU(a, s, 0, out, std, bias), "std_dev"})
	}
	for _, bad := range []Complex[float64]{NewComplex(math.NaN(), 0), NewComplex(0, 1.0), NewComplex(1, inf)} {
		cases = append(cases, namedError{PowerSpectrum([]Complex[float64]{bad}, 0, out), "coefficients"})
	}
	for i, c := range cases {
		if got := inputName(c.err); got != c.name {
			t.Errorf("case %d: named %q, want %q (%v)", i, got, c.name, c.err)
		}
	}
	if out[0] != 17 || a[0] != NewComplex(1.0, 0) {
		t.Fatal("an input or output changed", out, a)
	}
}

func TestPowerSpectrumFixedSeedMonteCarlo(t *testing.T) {
	const top = 2
	a := samples[float64](top)
	const sigma = 0.02
	p, u, bias := make([]float64, 3), make([]float64, 3), make([]float64, 3)
	mustNil(t, PowerSpectrumU(a, []float64{sigma}, top, p, u, bias))
	seed := uint32(17)
	uniform := func() float64 {
		seed = seed*1_664_525 + 1_013_904_223
		return (float64(seed) + 0.5) / (float64(math.MaxUint32) + 1)
	}
	var sum, squares, centered [3]float64
	const trials = 50_000
	for range trials {
		noisy := append([]Complex[float64](nil), a...)
		opposite := append([]Complex[float64](nil), a...)
		for i := range noisy {
			radius := math.Sqrt(-2*math.Log(uniform())) * sigma
			s, c := math.Sincos(2 * math.Pi * uniform())
			noisy[i].Re += radius * c
			opposite[i].Re -= radius * c
			if i > top {
				noisy[i].Im += radius * s
				opposite[i].Im -= radius * s
			}
		}
		q, r := make([]float64, 3), make([]float64, 3)
		mustNil(t, PowerSpectrum(noisy, top, q))
		mustNil(t, PowerSpectrum(opposite, top, r))
		for l := 0; l <= top; l++ {
			delta := q[l] - p[l]
			sum[l] += delta
			squares[l] += delta * delta
			centered[l] += (q[l]+r[l])/2 - p[l]
		}
	}
	for l := 0; l <= top; l++ {
		mean := sum[l] / trials
		variance := squares[l]/trials - mean*mean
		if !(math.Abs(math.Sqrt(variance)-u[l]) < 6*u[l]/math.Sqrt(2*trials)) {
			t.Errorf("degree %d: std %v, want %v", l, math.Sqrt(variance), u[l])
		}
		if !(math.Abs(mean-bias[l]) < 6*u[l]/math.Sqrt(trials)) {
			t.Errorf("degree %d: mean %v, bias %v", l, mean, bias[l])
		}
		// Paired opposite noise cancels the first derivative and measures bias.
		if !(math.Abs(centered[l]/trials-bias[l]) < 0.04*bias[l]) {
			t.Errorf("degree %d: centered %v, bias %v", l, centered[l]/trials, bias[l])
		}
	}
}

func TestRotationEndpointAnglesAndBroadcastDeviations(t *testing.T) {
	const top = 2
	input := samples[float64](top)
	work := make([]float64, 31)
	for _, beta := range []float64{0, math.Pi, -math.Pi, 1e-100, 2 * math.Pi} {
		a := append([]Complex[float64](nil), input...)
		mustNil(t, Rotate(a, top, 0, beta, 0, work))
		mustNil(t, Rotate(a, top, 0, -beta, 0, work))
		for i := range a {
			if math.Abs(a[i].Re-input[i].Re) >= 1e-13 || math.Abs(a[i].Im-input[i].Im) >= 1e-13 {
				t.Fatalf("beta %v index %d", beta, i)
			}
		}
	}
	broadcast := append([]Complex[float64](nil), input...)
	repeated := append([]Complex[float64](nil), input...)
	u, v := make([]ComplexVariance[float64], len(input)), make([]ComplexVariance[float64], len(input))
	twelve := make([]float64, 12)
	for i := range twelve {
		twelve[i] = 0.2
	}
	mustNil(t, RotateU(broadcast, []float64{0.2}, top, 0.3, 0.7, 0.9, u, work))
	mustNil(t, RotateU(repeated, twelve, top, 0.3, 0.7, 0.9, v, work))
	for i := range broadcast {
		if broadcast[i] != repeated[i] || u[i] != v[i] {
			t.Fatalf("broadcast differs at %d", i)
		}
	}
	var p, s, b, q, w, c [3]float64
	mustNil(t, PowerSpectrumU(input, []float64{0.2}, top, p[:], s[:], b[:]))
	mustNil(t, PowerSpectrumU(input, twelve, top, q[:], w[:], c[:]))
	if p != q || s != w || b != c {
		t.Fatal("power broadcast differs")
	}
}

func TestPowerSpectrumZeroDeviationAtLargeFiniteCoefficient(t *testing.T) {
	p, u, bias := []float64{0}, []float64{0}, []float64{0}
	mustNil(t, PowerSpectrumU([]Complex[float64]{NewComplex(math.MaxFloat64, 0)}, []float64{0}, 0, p, u, bias))
	if u[0] != 0 || bias[0] != 0 {
		t.Fatal(u, bias)
	}
}

// namedError is an error and the input name that it must give.
type namedError struct {
	err  error
	name string
}
