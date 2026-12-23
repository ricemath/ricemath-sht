//! Coverage of the public Rust function list.
#[test]
fn every_public_function_has_both_exports_and_a_c_call() {
    let sources = [
        include_str!("../../src/quadrature.rs"),
        include_str!("../../src/legendre.rs"),
        include_str!("../../src/rings.rs"),
        include_str!("../../src/transform.rs"),
        include_str!("../../src/rotation.rs"),
        include_str!("../../src/spin.rs"),
        include_str!("../../src/uncertainty.rs"),
    ];
    let header = include_str!("../include/ricemath_sht.h");
    let smoke = include_str!("smoke.c");
    let mut count = 0;
    for source in sources {
        for line in source.lines() {
            if let Some(tail) = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "))
            {
                let name = tail.split(['<', '(']).next().unwrap();
                for (exports, suffix) in [
                    (include_str!("../src/f64_api.rs"), ""),
                    (include_str!("../src/f32_api.rs"), "_f32"),
                ] {
                    let symbol = format!("rm_sht_{name}{suffix}(");
                    assert!(
                        exports.contains(symbol.trim_end_matches('(')),
                        "missing export: {symbol}"
                    );
                    let template = include_str!("../src/bindings.rs");
                    assert!(template.contains(&format!("fn $rm_sht_{name}(")));
                    assert!(header.contains(&symbol), "missing header: {symbol}");
                    assert!(smoke.contains(&symbol), "missing C call: {symbol}");
                }
                count += 1;
            }
        }
    }
    assert!(count >= 27);
    assert!(header.contains("rm_sht_grid_scratch_len("));
}
