//! Checks that the documents give the power degree limit the code uses.
use ricemath_sht::MAX_DEGREE;

#[cfg(test)]
fn read_doc(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(full).unwrap()
}

#[test]
fn readme_power_limit_matches_max_degree() {
    let readme = read_doc("README.md");
    let want = format!("Power uses the transform degree limit of {MAX_DEGREE}.");
    assert!(readme.contains(&want), "README.md must say: {want}");
}

#[test]
fn readme_no_stale_four_thousand_limit() {
    let readme = read_doc("README.md");
    assert!(
        !readme.contains("The largest degree is 4096 in f64"),
        "README.md must not give 4096 as the largest degree"
    );
}

#[test]
fn python_readme_max_degree_matches_exported_constant() {
    let page = read_doc("python/README.md");
    let module = read_doc("python/pyrmathsht/__init__.py");
    assert!(
        module.contains("MAX_DEGREE = 4096"),
        "python package exports MAX_DEGREE = 4096"
    );
    assert!(
        page.contains("`MAX_DEGREE` is 4096."),
        "python/README.md must say: `MAX_DEGREE` is 4096."
    );
}

#[test]
fn functions_page_max_degree_matches_constant() {
    let page = read_doc("docs/pages/functions.md");
    let want = format!("`MAX_DEGREE`: {MAX_DEGREE}.");
    assert!(
        page.contains(&want),
        "docs/pages/functions.md must say: {want}"
    );
}
