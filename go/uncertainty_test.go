package sht

import (
	"math"
	"testing"
)

func TestNewPolarReplaysTheFixtures(t *testing.T) {
	rep := replayLists(t, "polar", false,
		func(args []string) ([]float64, error) {
			v, err := floatArgs(args)
			if err != nil {
				return nil, err
			}
			p, err := NewPolar(NewComplex(v[0], v[1]), ComplexVariance[float64]{Re: v[2], Im: v[3], Covariance: v[4]})
			return []float64{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}, err
		},
		func(_, expected float64) float64 { return 1e-14 * (1 + math.Abs(expected)) })
	t.Logf("polar: %v", rep)
	if rep.rows != 12 {
		t.Fatalf("rows %d", rep.rows)
	}
}

func TestNewPolarValueZeroWithinItsUncertaintyIsAnError(t *testing.T) {
	one := ComplexVariance[float64]{Re: 1, Im: 1}
	bad := one
	bad.Re = -1
	cases := []struct {
		value    Complex[float64]
		variance ComplexVariance[float64]
		name     string
	}{
		{NewComplex(0.5, 0.5), one, "value"},
		{Complex[float64]{}, ComplexVariance[float64]{}, "value"},
		{NewComplex(math.NaN(), 0), one, "value"},
		{NewComplex(5.0, 0), bad, "variance"},
	}
	for i, c := range cases {
		if _, err := NewPolar(c.value, c.variance); inputName(err) != c.name {
			t.Errorf("case %d: %v", i, err)
		}
	}
}

func TestComplexVarianceAndPolarTypes(t *testing.T) {
	p, err := NewPolar(NewComplex(3.0, 4.0), ComplexVariance[float64]{Re: 0.01, Im: 0.01})
	if err != nil || p.Amplitude != 5 || p.AmplitudeStdDev != 0.1 {
		t.Fatal(p, err)
	}
	q, err := NewPolar(NewComplex[float32](3, 4), ComplexVariance[float32]{Re: 0.01, Im: 0.01})
	if err != nil || q.Amplitude != 5 {
		t.Fatal(q, err)
	}
}
