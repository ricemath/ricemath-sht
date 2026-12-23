//! Rotation and angular power checks.
#[cfg(test)]
mod common;
use ricemath_sht::{Complex, Float, power_spectrum, rotate, wigner_d};

#[cfg(test)]
fn fixtures<T: Float>() {
    for row in common::rows("wigner_d") {
        let l: usize = row.args[0].parse().unwrap();
        let beta = T::from_f64(row.args[1].parse().unwrap());
        let mut out = vec![T::ZERO; (2 * l + 1).pow(2)];
        wigner_d(l, beta, &mut out).unwrap();
        for (v, expected) in out.iter().zip(common::list::<f64>(row.value)) {
            assert!((v.to_f64() - expected).abs() < 128.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap());
        }
    }
    for name in ["rotate", "power_spectrum"] {
        for row in common::rows(name) {
            let top: usize = row.args[0].parse().unwrap();
            let arg = if name == "rotate" { 4 } else { 1 };
            let flat = common::list::<f64>(row.args[arg]);
            let mut a: Vec<_> = flat.chunks_exact(2).map(|v| Complex::new(T::from_f64(v[0]), T::from_f64(v[1]))).collect();
            let actual = if name == "rotate" {
                let mut scratch = vec![T::ZERO; (2 * top + 1).pow(2) + 2 * (top + 1)];
                rotate(&mut a, top, T::from_f64(row.args[1].parse().unwrap()), T::from_f64(row.args[2].parse().unwrap()), T::from_f64(row.args[3].parse().unwrap()), &mut scratch).unwrap();
                a.iter().flat_map(|v| [v.re.to_f64(), v.im.to_f64()]).collect::<Vec<_>>()
            } else {
                let mut out = vec![T::ZERO; top + 1];
                power_spectrum(&a, top, &mut out).unwrap();
                out.iter().map(|v| v.to_f64()).collect()
            };
            for (v, expected) in actual.iter().zip(common::list::<f64>(row.value)) {
                assert!((v - expected).abs() < 256.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap(), "{name}: {v} vs {expected}");
            }
        }
    }
}

#[test]
fn fixture_rows_f64_and_f32() { fixtures::<f64>(); fixtures::<f32>(); }
