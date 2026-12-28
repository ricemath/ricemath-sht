import RiceMathSht

let index = try coefficientIndex(top: 2, l: 2, m: 1)
print("index=\(index)")
var power = [0.0]
try powerSpectrum(coefficients: [Complex(re: 1.0625, im: 0.0)], top: 0, out: &power)
print("power=\(power[0])")
