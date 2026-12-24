package sht_test

import (
	"errors"
	"fmt"

	sht "github.com/ricemath/ricemath-sht/go"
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
