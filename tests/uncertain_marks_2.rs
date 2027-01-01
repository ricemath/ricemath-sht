//! Uncertainty coverage for the remaining column, mask, spin and vector functions.
#![cfg(test)]

#[test]
fn named_functions_have_no_open_uncertainty_marks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("number-form lists are absent from the unpacked package");
        return;
    }
    for (module, names) in [
        ("legendre", &["legendre_column"][..]),
        (
            "masked/mod",
            &[
                "apodised_cap",
                "apodised_cap_spectrum",
                "bin_matrix",
                "bin_spectrum",
                "mask_coupling",
            ][..],
        ),
        ("rotation", &["wigner_d"][..]),
        ("spin", &["spin_analysis_refined", "spin_column"][..]),
        (
            "vector/mod",
            &[
                "divergence",
                "gradient_field",
                "vector_analysis",
                "vector_synthesis",
                "vertical_curl",
            ][..],
        ),
    ] {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .unwrap_or_else(|e| panic!("{module}: {e}"));
        let header: Vec<_> = text.lines().next().unwrap().split('\t').collect();
        let reason = header
            .iter()
            .position(|column| *column == "reason")
            .unwrap();
        for name in names {
            let row = text
                .lines()
                .skip(1)
                .find(|line| line.split('\t').next() == Some(name))
                .unwrap_or_else(|| panic!("{module}::{name}: missing row"));
            let reason = row.split('\t').nth(reason).unwrap();
            assert!(
                !reason.to_lowercase().contains("to do"),
                "{module}::{name}: {reason}"
            );
        }
    }
}

#[test]
fn binned_uncertainty_matches_the_mean_derivative_and_plain_bits() {
    use num_core::measured::{Measured, Uncertain};
    use ricemath_sht::{bin_spectrum, bin_spectrum_u};

    let values = [9.0, 1.0e16, -1.0e16, 3.0, 5.0, 7.0];
    let deviations = [0.0, 3.0, 4.0, 0.0, 12.0, 5.0];
    let measured: Vec<_> = values
        .iter()
        .zip(deviations)
        .map(|(value, deviation)| Measured::new(*value, deviation).unwrap())
        .collect();
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning: None,
    }; 3];
    let mut plain = [0.0_f64; 3];
    let edges = [1, 3, 4, 6];
    bin_spectrum(&values, &edges, &mut plain).unwrap();
    bin_spectrum_u(&measured, &edges, &mut out).unwrap();
    for ((result, value), expected) in out.iter().zip(plain).zip([2.5, 0.0, 6.5]) {
        assert_eq!(result.value.to_bits(), value.to_bits());
        assert!((result.std_dev - expected).abs() <= 1e-6 * expected.max(1.0));
        assert_eq!(result.warning, None);
    }
}

#[test]
fn binned_uncertainty_validates_lengths_and_edges_without_writes() {
    use num_core::measured::{Measured, Uncertain};
    use ricemath_sht::bin_spectrum_u;

    let measured = [Measured::new(1.0_f64, 0.0).unwrap(); 3];
    let sentinel = Uncertain {
        value: 42.0,
        std_dev: 7.0,
        warning: None,
    };
    let mut out = [sentinel];
    for edges in [
        &[][..],
        &[0][..],
        &[0, 0][..],
        &[2, 1][..],
        &[0, 4][..],
        &[0, 1, 3][..],
    ] {
        assert!(
            bin_spectrum_u(&measured, edges, &mut out).is_err(),
            "{edges:?}"
        );
        assert_eq!(out, [sentinel]);
    }
    bin_spectrum_u(&measured, &[0, 3], &mut out).unwrap();
    assert_eq!(out[0].std_dev.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn binned_uncertainty_handles_large_deviations_and_nonfinite_values() {
    use num_core::measured::{Measured, Uncertain};
    use ricemath_sht::bin_spectrum_u;

    let sentinel = Uncertain {
        value: 42.0,
        std_dev: 7.0,
        warning: None,
    };
    let mut out = [sentinel];
    let measured = [Measured::new(0.0_f64, f64::MAX).unwrap(); 4];
    bin_spectrum_u(&measured, &[0, 4], &mut out).unwrap();
    assert!((out[0].std_dev / (f64::MAX / 2.0) - 1.0).abs() < 1e-6);
    let smallest = f64::from_bits(1);
    let measured = [Measured::new(0.0_f64, 2.0 * smallest).unwrap(); 4];
    bin_spectrum_u(&measured, &[0, 4], &mut out).unwrap();
    assert_eq!(out[0].std_dev.to_bits(), smallest.to_bits());
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        out = [sentinel];
        assert!(bin_spectrum_u(&[Measured::exact(value)], &[0, 1], &mut out).is_err());
        assert_eq!(out, [sentinel]);
    }
}
