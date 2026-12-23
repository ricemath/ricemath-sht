package sht

// ComplexVariance holds the variances of the two parts of a complex value and their covariance
// (src/uncertainty.rs). The unit is the square of the unit of the value.
type ComplexVariance[T Float] struct {
	// Re is the variance of the real part.
	Re T
	// Im is the variance of the imaginary part.
	Im T
	// Covariance is the covariance of the real and the imaginary part.
	Covariance T
}

// Polar holds amplitude and phase with their standard uncertainties.
type Polar[T Float] struct {
	// Amplitude is the absolute value.
	Amplitude T
	// AmplitudeStdDev is the standard uncertainty of Amplitude.
	AmplitudeStdDev T
	// Phase is the angle in radians, from -pi to pi.
	Phase T
	// PhaseStdDev is the standard uncertainty of Phase in radians.
	PhaseStdDev T
}

func polarRoot[T Float](v T) T {
	if v > 0 {
		return sqrt(v)
	}
	return 0
}

// NewPolar is the Rust function polar. It turns a complex number and its variances into an
// amplitude and a phase, each with a standard uncertainty, by the first derivative.
//
// The amplitude is hypot(re, im); the phase is atan2(im, re) in radians. The variance of the
// amplitude is the variance along the value, and the standard uncertainty of the phase is the
// square root of the variance across it divided by the amplitude.
//
// It returns an InvalidInputError when value or variance is not finite, when a variance is
// negative (name "variance"), and when value is zero within its uncertainty (name "value"): its
// squared amplitude is not above the largest variance in any direction.
func NewPolar[T Float](value Complex[T], variance ComplexVariance[T]) (Polar[T], error) {
	re, im, covariance := variance.Re, variance.Im, variance.Covariance
	if !(isFinite(value.Re) && isFinite(value.Im)) {
		return Polar[T]{}, &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	if !(isFinite(re) && re >= 0 && isFinite(im) && im >= 0 && isFinite(covariance)) {
		return Polar[T]{}, &InvalidInputError{Name: "variance", Reason: "must be finite and not negative"}
	}
	half := fromF64[T](0.5)
	largest := T(T(re+im)*half) + hypot(T(T(re-im)*half), covariance)
	amplitude := hypot(value.Re, value.Im)
	if T(amplitude*amplitude) <= largest {
		return Polar[T]{}, &InvalidInputError{Name: "value", Reason: "is zero within its uncertainty"}
	}
	c, s := value.Re/amplitude, value.Im/amplitude
	cross := T(T(T(c*s)*covariance) * fromF64[T](2))
	along := T(T(T(c*c)*re)+T(T(s*s)*im)) + cross
	across := T(T(T(s*s)*re)+T(T(c*c)*im)) - cross
	return Polar[T]{
		Amplitude:       amplitude,
		AmplitudeStdDev: polarRoot(along),
		Phase:           atan2(value.Im, value.Re),
		PhaseStdDev:     polarRoot(across) / amplitude,
	}, nil
}
