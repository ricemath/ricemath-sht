package sht_test

import (
	"errors"
	"fmt"

	sht "ricemath.com/sht"
)

// ExampleLegendreColumn writes the Legendre functions of order 0 at cosine 0.
func ExampleLegendreColumn() {
	// docs:start
	out := make([]float64, 5)
	if err := sht.LegendreColumn(0, 0.0, out); err != nil {
		fmt.Println("error:", err)
		return
	}
	for i := 0; i < len(out); i += 2 {
		fmt.Printf("degree %d: %.10g\n", i, out[i])
	}
	// docs:end

	// Output:
	// degree 0: 0.2820947918
	// degree 2: -0.3153915653
	// degree 4: 0.3173566407
}

// ExampleSpinColumn writes the spin -2 functions of order -2 at theta 0.75.
func ExampleSpinColumn() {
	out := make([]float64, 3)
	if err := sht.SpinColumn(-2, -2, 0.75, out); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("degree 2: %.10g\n", out[0])
	// Output:
	// degree 2: 0.0113526555
}

// ExampleRingWeights gives the Clenshaw-Curtis rings for a count of 3.
func ExampleRingWeights() {
	cosines := make([]float64, 3)
	weights := make([]float64, 3)
	if err := sht.RingWeights(sht.NewClenshawCurtis(3), cosines, weights); err != nil {
		fmt.Println("error:", err)
		return
	}
	for j := range weights {
		fmt.Printf("ring %d: weight %.10g\n", j, weights[j])
	}
	// Output:
	// ring 0: weight 0.3333333333
	// ring 1: weight 1.333333333
	// ring 2: weight 0.3333333333
}

// Example_errors shows a refused input.
func Example_errors() {
	// docs:start
	out := make([]float64, 4)
	err := sht.LegendreColumn(0, 2.0, out)
	fmt.Println("invalid input:", errors.Is(err, sht.ErrInvalidInput))
	var bad *sht.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println("argument:", bad.Name)
		fmt.Println("text:", err)
	}
	// docs:end

	// Output:
	// invalid input: true
	// argument: cosine
	// text: cosine: must be finite and in [-1, 1]
}

// ExampleWigner3j gives one 3j symbol and one Gaunt coefficient.
func ExampleWigner3j() {
	s, err := sht.Wigner3j[float64](1, 1, 0, 0, 0, 0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	g, _ := sht.Gaunt[float64](0, 0, 0, 0, 0, 0)
	fmt.Printf("3j: %.10g\n", s)
	fmt.Printf("gaunt: %.10g\n", g)
	// Output:
	// 3j: -0.5773502692
	// gaunt: 0.2820947918
}

// ExampleApodisedCap gives a cap mask value and the binned mean of a spectrum.
func ExampleApodisedCap() {
	inside, _ := sht.ApodisedCap(0.2, 1.0, 0.5)
	outside, _ := sht.ApodisedCap(1.2, 1.0, 0.5)
	bins := make([]float64, 2)
	if err := sht.BinSpectrum([]float64{1, 2, 3, 6}, []int{0, 2, 4}, bins); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Println("inside:", inside, "outside:", outside)
	fmt.Println("bins:", bins)
	// Output:
	// inside: 1 outside: 0
	// bins: [1.5 4.5]
}

// ExampleGaussianSmooth smooths the coefficient of degree 2 and order 0.
func ExampleGaussianSmooth() {
	a := make([]sht.Complex[float64], 6)
	i, _ := sht.CoefficientIndex(2, 2, 0)
	a[i] = sht.NewComplex(1.0, 0.0)
	if err := sht.GaussianSmooth(a, 2, 1.0, 0.5); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("factor: %.10g\n", a[i].Re)
	// Output:
	// factor: 0.4723665527
}
