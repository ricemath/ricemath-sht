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
        ("masked/mod", &["apodised_cap", "apodised_cap_spectrum", "bin_matrix", "bin_spectrum", "mask_coupling"][..]),
        ("rotation", &["wigner_d"][..]),
        ("spin", &["spin_analysis_refined", "spin_column"][..]),
        ("vector/mod", &["divergence", "gradient_field", "vector_analysis", "vector_synthesis", "vertical_curl"][..]),
    ] {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .unwrap_or_else(|e| panic!("{module}: {e}"));
        let header: Vec<_> = text.lines().next().unwrap().split('\t').collect();
        let reason = header.iter().position(|column| *column == "reason").unwrap();
        for name in names {
            let row = text.lines().skip(1).find(|line| line.split('\t').next() == Some(name))
                .unwrap_or_else(|| panic!("{module}::{name}: missing row"));
            let reason = row.split('\t').nth(reason).unwrap();
            assert!(!reason.to_lowercase().contains("to do"), "{module}::{name}: {reason}");
        }
    }
}
