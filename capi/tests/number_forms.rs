//! The C number forms follow the shared index.
#[test]
fn index_forms_have_exports_or_documented_reasons() {
    let index = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_sht.h");
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if fields[column] != "-" {
                assert!(
                    header.contains(&format!("rm_sht_{}_{suffix}(", fields[1])),
                    "{} {suffix}",
                    fields[1]
                );
            }
        }
    }
}
