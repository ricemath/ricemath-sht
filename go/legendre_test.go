package sht

import (
	"errors"
	"math"
	"testing"
)

// legendreLimit gives the error limit of a fixture row: a multiple of epsilon times the scale.
func legendreErrorLimit[T Float](scale float64) float64 {
	return 32768 * float64(epsilon[T]()) * scale
}

func legendreReplay[T Float](t *testing.T) {
	t.Helper()
	column := replayLists(t, "legendre_column", false,
		func(args []string) ([]T, error) {
			m, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			top, err := integer(args[1])
			if err != nil {
				return nil, err
			}
			x, err := number(args[2])
			if err != nil {
				return nil, err
			}
			out := make([]T, top-m+1)
			return out, LegendreColumn(m, fromF64[T](x), out)
		},
		func(scale, _ float64) float64 { return legendreErrorLimit[T](scale) })
	t.Logf("%s legendre_column: %v", typeName[T](), column)
	// A value below the smallest normal float32 may be 0 in float32.
	floor := 0.0
	if is32[T]() {
		floor = float64(math.SmallestNonzeroFloat32 * (1 << 23))
	}
	value := replayLists(t, "legendre_value", false,
		func(args []string) ([]T, error) {
			m, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			degree, err := integer(args[1])
			if err != nil {
				return nil, err
			}
			x, err := number(args[2])
			if err != nil {
				return nil, err
			}
			v, err := LegendreValue(m, degree, fromF64[T](x))
			return []T{v}, err
		},
		func(scale, _ float64) float64 { return max(legendreErrorLimit[T](scale), floor) })
	t.Logf("%s legendre_value: %v", typeName[T](), value)
	if column.rows != 20 || value.rows != 22 {
		t.Fatalf("rows %d %d", column.rows, value.rows)
	}
}

func TestLegendreReplaysTheFixtures(t *testing.T) {
	legendreReplay[float64](t)
	legendreReplay[float32](t)
}

func TestLegendreValueIsTheLastItemOfAColumn(t *testing.T) {
	for _, c := range []struct {
		m, degree int
		x         float64
	}{{3, 50, 0.3}, {0, 700, -0.9}, {200, 900, 0.1}} {
		out := make([]float64, c.degree-c.m+1)
		if err := LegendreColumn(c.m, c.x, out); err != nil {
			t.Fatal(err)
		}
		v, err := LegendreValue(c.m, c.degree, c.x)
		if err != nil || out[len(out)-1] != v {
			t.Fatalf("%v: %v %v %v", c, out[len(out)-1], v, err)
		}
	}
}

func TestLegendreSquaresSumToTheAdditionTheorem(t *testing.T) {
	fourPi := 4 * math.Pi
	for _, l := range []int{0, 1, 7, 64, 300, 1000, 2500} {
		for _, x := range []float64{0, 0.3, -0.77, 0.999, -1, 1} {
			v, _ := LegendreValue(0, l, x)
			sum := v * v
			for m := 1; m <= l; m++ {
				v, _ = LegendreValue(m, l, x)
				sum += 2 * v * v
			}
			want := float64(2*l+1) / fourPi
			if math.Abs(sum-want) > 1e-11*want {
				t.Fatalf("%d %v %v %v", l, x, sum, want)
			}
		}
	}
}

func TestLegendreValueBelowTheRangeIsZero(t *testing.T) {
	v, err := LegendreValue(4000, 4096, 0.0)
	if err != nil || !isFinite(v) {
		t.Fatal(v, err)
	}
	if v, _ := LegendreValue(4000, 4000, 0.99); v != 0 {
		t.Fatal(v)
	}
	if v, _ := LegendreValue(3, 3, 1.0); v != 0 {
		t.Fatal(v)
	}
}

func inputName(err error) string {
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	return "none"
}

func TestLegendreInputRules(t *testing.T) {
	out := make([]float64, 4)
	value := func(m, degree int, x float64) error {
		_, err := LegendreValue(m, degree, x)
		return err
	}
	cases := []struct {
		err  error
		name string
	}{
		{LegendreColumn(0, 1.5, out), "cosine"},
		{LegendreColumn(0, math.NaN(), out), "cosine"},
		{LegendreColumn(0, math.Inf(1), out), "cosine"},
		{LegendreColumn(0, 0.5, nil), "out"},
		{LegendreColumn(math.MaxInt, 0.5, out), "m"},
		{LegendreColumn(16383, 0.5, out), "out"},
		{value(3, 2, 0.5), "degree"},
		{value(0, math.MaxInt, 0.5), "degree"},
		{value(0, 4, math.NaN()), "x"},
		{value(0, 4, -1.0001), "x"},
	}
	for i, c := range cases {
		if got := inputName(c.err); got != c.name {
			t.Errorf("case %d: named %q, want %q", i, got, c.name)
		}
	}
	for _, v := range out {
		if v != 0 {
			t.Fatal("out changed", out)
		}
	}
}
