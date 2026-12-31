//! The validation example reads fixtures without unchecked indexing or parsing.

#[cfg(test)]
#[path = "../examples/validation_report/fixtures.rs"]
mod fixtures;

#[test]
fn validation_reader_reads_the_generated_rows() -> Result<(), String> {
    let rows = fixtures::rows("gauss_legendre_rings")?;
    assert!(!rows.is_empty());
    for row in rows {
        assert!(!row.args.is_empty());
        assert!(!row.scale.contains(';'));
        if row.error.is_empty() {
            let values: Vec<f64> = fixtures::list(row.value)?;
            assert!(!values.is_empty());
        } else {
            assert!(row.value.is_empty());
        }
    }
    Ok(())
}

#[test]
fn validation_reader_reports_missing_rows_and_invalid_numbers() -> Result<(), String> {
    assert!(fixtures::rows("missing fixture function").is_err());
    assert!(fixtures::list::<f64>("not a number").is_err());
    assert!(fixtures::list::<f64>("")?.is_empty());
    Ok(())
}
