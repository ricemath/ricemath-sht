// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_sht.h.

import CRiceMathSht

func toC(_ values: [Complex<Double>]) -> [rm_sht_complex] {
    values.map { rm_sht_complex(re: $0.re, im: $0.im) }
}

func fromC(_ values: [rm_sht_complex]) -> [Complex<Double>] {
    values.map { Complex<Double>(re: $0.re, im: $0.im) }
}

func toC(_ values: [ComplexVariance<Double>]) -> [rm_sht_complexvariance] {
    values.map { rm_sht_complexvariance(re: $0.re, im: $0.im, covariance: $0.covariance) }
}

func fromC(_ values: [rm_sht_complexvariance]) -> [ComplexVariance<Double>] {
    values.map { ComplexVariance<Double>(re: $0.re, im: $0.im, covariance: $0.covariance) }
}

func toC(_ values: [PolarResult<Double>]) -> [rm_sht_polar_result] {
    values.map { rm_sht_polar_result(amplitude: $0.amplitude, amplitude_std_dev: $0.amplitudeStdDev, phase: $0.phase, phase_std_dev: $0.phaseStdDev) }
}

func fromC(_ values: [rm_sht_polar_result]) -> [PolarResult<Double>] {
    values.map { PolarResult<Double>(amplitude: $0.amplitude, amplitudeStdDev: $0.amplitude_std_dev, phase: $0.phase, phaseStdDev: $0.phase_std_dev) }
}

func toC(_ values: [Complex<Float>]) -> [rm_sht_complex_f32] {
    values.map { rm_sht_complex_f32(re: $0.re, im: $0.im) }
}

func fromC(_ values: [rm_sht_complex_f32]) -> [Complex<Float>] {
    values.map { Complex<Float>(re: $0.re, im: $0.im) }
}

func toC(_ values: [ComplexVariance<Float>]) -> [rm_sht_complexvariance_f32] {
    values.map { rm_sht_complexvariance_f32(re: $0.re, im: $0.im, covariance: $0.covariance) }
}

func fromC(_ values: [rm_sht_complexvariance_f32]) -> [ComplexVariance<Float>] {
    values.map { ComplexVariance<Float>(re: $0.re, im: $0.im, covariance: $0.covariance) }
}

func toC(_ values: [PolarResult<Float>]) -> [rm_sht_polar_result_f32] {
    values.map { rm_sht_polar_result_f32(amplitude: $0.amplitude, amplitude_std_dev: $0.amplitudeStdDev, phase: $0.phase, phase_std_dev: $0.phaseStdDev) }
}

func fromC(_ values: [rm_sht_polar_result_f32]) -> [PolarResult<Float>] {
    values.map { PolarResult<Float>(amplitude: $0.amplitude, amplitudeStdDev: $0.amplitude_std_dev, phase: $0.phase, phaseStdDev: $0.phase_std_dev) }
}
