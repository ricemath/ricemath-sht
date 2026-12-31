//! The assigned number forms keep the plain results and reject invalid exact inputs.

use ricemath_sht::{
    Complex, apodised_cap, apodised_cap_ratio, gaussian_smooth, gaussian_smooth_ratio,
    inverse_laplacian, inverse_laplacian_ratio, laplacian, laplacian_ratio, legendre_value,
    legendre_value_ratio, spin_value, spin_value_ratio, synthesis_at, synthesis_at_ratio,
};

#[test]
fn assigned_lists_have_no_unknown_cells_and_explain_missing_forms() {
    // Given the assigned lists, when each row is read, then every missing form has a reason.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        return;
    }
    for module in [
        "legendre",
        "masked/mod",
        "quadrature",
        "rings",
        "rotation",
        "spin",
        "transform",
        "uncertainty",
        "vector/mod",
        "wigner3j/mod",
    ] {
        let path = root.join(format!("docs/number-forms/{module}.tsv"));
        let text = std::fs::read_to_string(path).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: {line}");
            }
            if cells[4] != "-" {
                assert!(!cells[7].is_empty(), "{module}: {line}");
            }
        }
    }
}

#[test]
fn scalar_ratios_and_32_and_64_bit_integers_keep_plain_bits() {
    // Given exact inputs, when scalar forms run, then their bits match the plain functions.
    assert_eq!(
        legendre_value_ratio(1, 2, (1_i64, 3)).unwrap().to_bits(),
        legendre_value::<f64>(1, 2, 1.0 / 3.0).unwrap().to_bits()
    );
    assert_eq!(
        legendre_value_ratio(0, 2, 0_i32).unwrap().to_bits(),
        legendre_value::<f64>(0, 2, 0.0).unwrap().to_bits()
    );
    assert_eq!(
        spin_value_ratio(1, 1, 2, 1_i64).unwrap().to_bits(),
        spin_value::<f64>(1, 1, 2, 1.0).unwrap().to_bits()
    );
    assert_eq!(
        spin_value_ratio(-1, 1, 2, (1_i64, 3)).unwrap().to_bits(),
        spin_value::<f64>(-1, 1, 2, 1.0 / 3.0).unwrap().to_bits()
    );
    assert_eq!(
        apodised_cap_ratio((3_i64, 4), 1_i32, (1_i64, 2))
            .unwrap()
            .to_bits(),
        apodised_cap::<f64>(0.75, 1.0, 0.5).unwrap().to_bits()
    );
    let coefficients = [Complex::new(1.0, 0.0); 3];
    assert_eq!(
        synthesis_at_ratio(&coefficients, 1, (1_i64, 3), (1_i64, 2))
            .unwrap()
            .to_bits(),
        synthesis_at(&coefficients, 1, 1.0 / 3.0, 0.5)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn diagonal_ratios_keep_each_output_bit() {
    // Given nonzero coefficients, when exact radii are used, then every output bit is unchanged.
    for operation in 0..3 {
        let mut exact = [Complex::new(1.0, 0.0); 6];
        let mut plain = exact;
        match operation {
            0 => {
                laplacian_ratio(&mut exact, 2, (3_i64, 2)).unwrap();
                laplacian(&mut plain, 2, 1.5).unwrap();
            }
            1 => {
                inverse_laplacian_ratio(&mut exact, 2, (3_i64, 2)).unwrap();
                inverse_laplacian(&mut plain, 2, 1.5).unwrap();
            }
            _ => {
                gaussian_smooth_ratio(&mut exact, 2, (3_i64, 2), (1_i64, 3)).unwrap();
                gaussian_smooth(&mut plain, 2, 1.5, 1.0 / 3.0).unwrap();
            }
        }
        for (a, b) in exact.iter().zip(plain) {
            assert_eq!(
                (a.re.to_bits(), a.im.to_bits()),
                (b.re.to_bits(), b.im.to_bits())
            );
        }
    }
}

#[test]
fn invalid_exact_inputs_fail_before_mutating_coefficients() {
    // Given invalid exact inputs, when a ratio form runs, then it fails and preserves the output.
    assert!(legendre_value_ratio(0, 0, (1_i64, 0)).is_err());
    assert!(spin_value_ratio(0, 0, 0, (1_i64, 0)).is_err());
    assert!(apodised_cap_ratio((1_i64, 0), 1_i32, 0_i32).is_err());
    let seed = [Complex::new(1.0, 0.0); 3];
    let mut out = seed;
    assert!(laplacian_ratio(&mut out, 1, (1_i64, 0)).is_err());
    assert_eq!(out, seed);
    assert!(inverse_laplacian_ratio(&mut out, 1, 9_007_199_254_740_993_i64).is_err());
    assert_eq!(out, seed);
    assert!(gaussian_smooth_ratio(&mut out, 1, 1_i32, (1_i64, 0)).is_err());
    assert_eq!(out, seed);
}
