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

// w3jTol is the tolerance of tests/wigner3j.rs: 1e-14, or 4 epsilon for float32.
func w3jTol[T Float]() float64 { return math.Max(1e-14, 4*float64(epsilon[T]())) }

func w3jRows(t *testing.T, function string) [][]string {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", "wigner.tsv"))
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

func w3jInts(t *testing.T, row []string) []int {
	t.Helper()
	parts := strings.Split(row[1], ";")
	out := make([]int, 0, len(parts))
	for _, a := range parts {
		v, err := strconv.Atoi(a)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func w3jExact(text string) float64 {
	sign := 1.0
	if strings.HasPrefix(text, "-") {
		sign = -1
	}
	n, d, _ := strings.Cut(text[1:], "/")
	a, _ := strconv.ParseFloat(n, 64)
	b, _ := strconv.ParseFloat(d, 64)
	return sign * math.Sqrt(a/b)
}

func w3jRowsMatch[T Float](t *testing.T) {
	tol := w3jTol[T]()
	for _, r := range w3jRows(t, "w3j_exact") {
		a := w3jInts(t, r)
		got, err := Wigner3j[T](a[0], a[1], a[2], a[3], a[4], a[5])
		if err != nil || math.Abs(float64(got)-w3jExact(r[3])) > tol {
			t.Fatalf("w3j_exact %v: %v %v", a, got, err)
		}
	}
	for _, r := range w3jRows(t, "w3j_big") {
		a := w3jInts(t, r)
		want, _ := strconv.ParseFloat(r[3], 64)
		got, err := Wigner3j[T](a[0], a[1], a[2], a[3], a[4], a[5])
		if err != nil || math.Abs(float64(got)-want) > tol {
			t.Fatalf("w3j_big %v: %v %v", a, got, err)
		}
	}
	for _, r := range w3jRows(t, "cg") {
		a := w3jInts(t, r)
		want, _ := strconv.ParseFloat(r[3], 64)
		got, err := ClebschGordan[T](a[0], a[1], a[2], a[3], a[4], a[5])
		if err != nil || math.Abs(float64(got)-want) > tol {
			t.Fatalf("cg %v: %v %v", a, got, err)
		}
	}
	for _, r := range w3jRows(t, "gaunt") {
		a := w3jInts(t, r)
		want, _ := strconv.ParseFloat(r[3], 64)
		got, err := Gaunt[T](a[0], a[1], a[2], a[3], a[4], a[5])
		if err != nil || math.Abs(float64(got)-want) > tol {
			t.Fatalf("gaunt %v: %v %v", a, got, err)
		}
	}
}

func TestWigner3jReferenceRowsFloat64(t *testing.T) { w3jRowsMatch[float64](t) }
func TestWigner3jReferenceRowsFloat32(t *testing.T) { w3jRowsMatch[float32](t) }

func TestWigner3jAllMatchesReference(t *testing.T) {
	for _, r := range w3jRows(t, "w3j_all") {
		a := w3jInts(t, r)
		want, err := list(r[3])
		if err != nil {
			t.Fatal(err)
		}
		jmin, count, err := Wigner3jRange(a[0], a[1], a[2], a[3])
		if err != nil || count != len(want) {
			t.Fatalf("%v: count %d want %d (%v)", a, count, len(want), err)
		}
		out := make([]float64, count)
		first, err := Wigner3jAll(a[0], a[1], a[2], a[3], out)
		if err != nil || first != jmin {
			t.Fatalf("%v: %d %v", a, first, err)
		}
		for i, w := range want {
			if math.Abs(out[i]-w) > 1e-14 {
				t.Fatalf("%v item %d: %v want %v", a, i, out[i], w)
			}
		}
	}
}

func TestWigner3jForbiddenIsZero(t *testing.T) {
	v, err := Wigner3j[float64](3, 3, 3, 1, 1, 1)
	if v != 0 || err != nil {
		t.Fatalf("%v %v", v, err)
	}
	g, err := Gaunt[float64](1, 1, 1, 0, 0, 0)
	if g != 0 || err != nil {
		t.Fatalf("%v %v", g, err)
	}
	if j, n, err := Wigner3jRange(1, 1, 1, 1); j != 2 || n != 1 || err != nil {
		t.Fatalf("%d %d %v", j, n, err)
	}
}

func w3jName(err error) string {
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

func TestWigner3jInvalidInputNamesTheArgument(t *testing.T) {
	_, e1 := Wigner3j[float64](1024, 1, 1, 0, 0, 0)
	_, e2 := Wigner3j[float64](1, 1, 2047, 0, 0, 0)
	_, e3 := Wigner3j[float64](1, 1, 1, 0, 0, 2)
	_, _, e4 := Wigner3jRange(1, 1, 2, 0)
	_, e5 := Wigner3jAll(1, 1, 0, 0, make([]float64, 2))
	_, e6 := ClebschGordan[float64](1, 0, 1, 0, 2047, 0)
	_, e7 := Gaunt[float64](1, 1024, 1, 0, 0, 0)
	got := strings.Join([]string{w3jName(e1), w3jName(e2), w3jName(e3), w3jName(e4), w3jName(e5), w3jName(e6), w3jName(e7)}, " ")
	if got != "j1 j3 m3 m1 out j l2" {
		t.Fatalf("names: %s", got)
	}
	if !errors.Is(e5, ErrLength) || !errors.Is(e1, ErrInvalidInput) {
		t.Fatal("error kinds")
	}
}
