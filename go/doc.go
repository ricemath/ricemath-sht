// Package sht does spherical harmonic transforms. It turns a map on a sphere,
// such as a map of the sky or of the Earth, into a short list of smooth wave
// patterns (spherical harmonics), and turns the patterns back into a map.
// It also gives Legendre functions, quadrature rings, Wigner rotations, power
// spectra, spin-weighted functions and uncertainties. It uses the Go standard
// library only.
//
// Example: write the Legendre functions of order 0 at cosine 0.
//
//	out := make([]float64, 5)
//	if err := sht.LegendreColumn(0, 0.0, out); err != nil {
//		fmt.Println("error:", err)
//	}
//
// The list of all functions, with their rules and limits, is in
// docs/go.md in the repository.
package sht
