package sht

import "testing"

func gaussReplay[T Float](t *testing.T) {
	t.Helper()
	rep := replayLists(t, "gauss_legendre_rings", false,
		func(args []string) ([]T, error) {
			n, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			z, w := make([]T, n), make([]T, n)
			err = GaussLegendreRings(z, w)
			return append(z, w...), err
		},
		func(_, _ float64) float64 { return 8 * float64(epsilon[T]()) })
	t.Logf("%s gauss_legendre_rings: %v", typeName[T](), rep)
	if rep.rows != 8 {
		t.Fatalf("rows %d", rep.rows)
	}
}

func TestGaussLegendreRingsReplaysTheFixtures(t *testing.T) {
	gaussReplay[float64](t)
	gaussReplay[float32](t)
}

func TestGaussLegendreRingsWeightsOfALargeGridHaveTheSum2(t *testing.T) {
	z, w := make([]float64, 4097), make([]float64, 4097)
	if err := GaussLegendreRings(z, w); err != nil {
		t.Fatal(err)
	}
	sum, second := 0.0, 0.0
	for i := range z {
		sum += w[i]
		second += z[i] * z[i] * w[i]
	}
	if d := sum - 2; d > 1e-11 || d < -1e-11 {
		t.Fatal(sum)
	}
	if d := second - 2.0/3.0; d > 1e-11 || d < -1e-11 {
		t.Fatal(second)
	}
	for i := 1; i < len(z); i++ {
		if !(z[i-1] > z[i]) {
			t.Fatal("not decreasing at", i)
		}
	}
}

func TestGaussLegendreRingsInputRules(t *testing.T) {
	if inputName(GaussLegendreRings([]float64{}, []float64{})) != "cosines" {
		t.Fatal("empty")
	}
	if inputName(GaussLegendreRings(make([]float64, 2), make([]float64, 3))) != "weights" {
		t.Fatal("weights")
	}
	if inputName(GaussLegendreRings(make([]float64, 65536), make([]float64, 65536))) != "cosines" {
		t.Fatal("too many")
	}
}
