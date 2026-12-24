package sht

import "testing"

func TestComplexArithmetic(t *testing.T) {
	a, b := NewComplex(1.5, -2.0), NewComplex(0.5, 4.0)
	if got := a.Add(b); got != NewComplex(2.0, 2.0) {
		t.Fatal(got)
	}
	if got := a.Sub(b); got != NewComplex(1.0, -6.0) {
		t.Fatal(got)
	}
	// (1.5 - 2i)(0.5 + 4i) = 0.75 + 8 + (6 - 1) i
	if got := a.Mul(b); got != NewComplex(8.75, 5.0) {
		t.Fatal(got)
	}
	if got := (Complex[float32]{}); got.Re != 0 || got.Im != 0 {
		t.Fatal(got)
	}
}

func TestFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() {
		t.Fatal("is32")
	}
	if epsilon[float64]() != 2.220446049250313e-16 || epsilon[float32]() != 1.1920929e-07 {
		t.Fatal("epsilon")
	}
	if round(2.5) != 3 || round(-2.5) != -3 || sqrt(float32(4)) != 2 || ln(exp(1.0)) != 1 {
		t.Fatal("round, sqrt, ln or exp")
	}
	if s, c := sinCos(0.0); s != 0 || c != 1 || cos(0.0) != 1 {
		t.Fatal("sinCos")
	}
	if atan2(1.0, 0) <= 1.57 || hypot(3.0, 4.0) != 5 || isFinite(float32(1)/zero32()) {
		t.Fatal("atan2, hypot or isFinite")
	}
}

func zero32() float32 { return 0 }
