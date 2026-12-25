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

func maskRows(t *testing.T, function string) [][]string {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", "masked.tsv"))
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

func maskList(t *testing.T, s string) []float64 {
	t.Helper()
	v, err := list(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func maskCapW(t *testing.T, radius, width float64, top int) []float64 {
	t.Helper()
	w := make([]float64, top+1)
	if err := ApodisedCapSpectrum(radius, width, top, make([]float64, ApodisedCapWorkLen(top)), w); err != nil {
		t.Fatal(err)
	}
	return w
}

func TestMaskedCapSpectrumMatchesReference(t *testing.T) {
	for _, r := range maskRows(t, "mask_w") {
		a := maskList(t, strings.ReplaceAll(r[1], ";", ","))
		top, _ := strconv.Atoi(strings.Split(r[1], ";")[2])
		got := maskCapW(t, a[0], a[1], top)
		want := maskList(t, r[3])
		if len(got) != len(want) {
			t.Fatalf("%s: length", r[1])
		}
		for i := range got {
			if math.Abs(got[i]-want[i]) > 1e-10 {
				t.Fatalf("%s: %v %v", r[1], got[i], want[i])
			}
		}
	}
}

func TestMaskedCouplingMatchesReference(t *testing.T) {
	for _, r := range maskRows(t, "mask_m") {
		parts := strings.Split(r[1], ";")
		top, _ := strconv.Atoi(parts[0])
		w := maskList(t, parts[1])
		want := maskList(t, r[3])
		got := make([]float64, len(want))
		if err := MaskCoupling(w, top, got); err != nil {
			t.Fatal(err)
		}
		for i := range got {
			if math.Abs(got[i]-want[i]) > 1e-12 {
				t.Fatalf("%s: %v %v", r[1], got[i], want[i])
			}
		}
		w32 := make([]float32, len(w))
		for i, v := range w {
			w32[i] = float32(v)
		}
		small := make([]float32, len(want))
		if err := MaskCoupling(w32, top, small); err != nil {
			t.Fatal(err)
		}
		for i := range small {
			if math.Abs(float64(small[i])-want[i]) > 1e-5 {
				t.Fatalf("float32 %v %v", small[i], want[i])
			}
		}
	}
}

func TestMaskedSolveMatchesReferenceAndUncertainty(t *testing.T) {
	for _, r := range maskRows(t, "mask_solve") {
		parts := strings.Split(r[1], ";")
		n, _ := strconv.Atoi(parts[0])
		k, c, want := maskList(t, parts[1]), maskList(t, parts[2]), maskList(t, r[3])
		work, got := make([]float64, DecoupleWorkLen(n)), make([]float64, n)
		if err := Decouple(k, n, c, work, got); err != nil {
			t.Fatal(err)
		}
		for i := range got {
			if math.Abs(got[i]-want[i]) > 1e-13 {
				t.Fatalf("%v %v", got[i], want[i])
			}
		}
		zero, x, u := make([]float64, n), make([]float64, n), make([]float64, n)
		if err := DecoupleU(k, n, c, zero, work, x, u); err != nil {
			t.Fatal(err)
		}
		for i := range u {
			if u[i] != 0 || x[i] != got[i] {
				t.Fatal("zero deviation must give zero uncertainty")
			}
		}
	}
}

func TestMaskedMaskOneGivesUnitMatrix(t *testing.T) {
	top := 12
	w := make([]float64, 2*top+1)
	w[0] = 4 * math.Pi
	for _, ww := range [][]float64{w, maskCapW(t, math.Pi, 0, 2*top)} {
		m := make([]float64, (top+1)*(top+1))
		if err := MaskCoupling(ww, top, m); err != nil {
			t.Fatal(err)
		}
		for l1 := 0; l1 <= top; l1++ {
			for l2 := 0; l2 <= top; l2++ {
				want := 0.0
				if l1 == l2 {
					want = 1
				}
				if math.Abs(m[l1*(top+1)+l2]-want) > 1e-11 {
					t.Fatalf("m[%d][%d] = %v", l1, l2, m[l1*(top+1)+l2])
				}
			}
		}
	}
}

func TestMaskedBinning(t *testing.T) {
	m := make([]float64, 16)
	for i := range m {
		m[i] = float64(i)
	}
	out := make([]float64, 1)
	if err := BinMatrix(m, 3, []int{0, 4}, out); err != nil || out[0] != 120.0/4 {
		t.Fatalf("%v %v", out, err)
	}
	b := make([]float64, 2)
	if err := BinSpectrum([]float64{1, 2, 3, 6}, []int{0, 2, 4}, b); err != nil || b[0] != 1.5 || b[1] != 4.5 {
		t.Fatalf("%v %v", b, err)
	}
	if v, err := ApodisedCap(0.0, 1.0, 0.5); err != nil || v != 1 {
		t.Fatalf("%v %v", v, err)
	}
}

func maskName(err error) string {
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

func TestMaskedInvalidInputNamesTheArgument(t *testing.T) {
	m := make([]float64, 4)
	k := make([]float64, 1)
	_, capErr := ApodisedCap(-0.1, 1.0, 0.5)
	cases := []struct {
		err  error
		want string
	}{
		{MaskCoupling([]float64{1}, 1024, m), "top"},
		{MaskCoupling([]float64{}, 1, m), "w"},
		{MaskCoupling([]float64{math.NaN()}, 1, m), "w"},
		{MaskCoupling([]float64{1}, 1, m[:3]), "out"},
		{BinMatrix(m, 1, []int{1, 1}, k), "edges"},
		{BinMatrix(m[:3], 1, []int{0, 2}, k), "m"},
		{BinSpectrum([]float64{1, 2}, []int{0, 3}, make([]float64, 1)), "edges"},
		{Decouple(k, 0, nil, nil, nil), "n"},
		{DecoupleU(k, 1, []float64{1}, []float64{-1}, make([]float64, 2), make([]float64, 1), make([]float64, 1)), "std_dev"},
		{Decouple([]float64{0}, 1, []float64{1}, make([]float64, 2), make([]float64, 1)), "k"},
		{ApodisedCapSpectrum(1.0, 0.5, 2047, nil, nil), "top"},
		{capErr, "theta"},
	}
	for i, c := range cases {
		if got := maskName(c.err); got != c.want {
			t.Errorf("case %d: %q, want %q (%v)", i, got, c.want, c.err)
		}
	}
}
