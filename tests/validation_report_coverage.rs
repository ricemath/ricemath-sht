//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both gives an error.

/// Documented functions without reference rows of their own, with the reason.
/// A page does not call them checked against reference values.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("scratch_len", "helper: a buffer size, no reference rows"),
    (
        "coefficient_index",
        "index rule, checked by properties only",
    ),
    (
        "synthesis",
        "checked by round trip and by synthesis_at, no reference rows",
    ),
    ("analysis", "checked by round trip, no reference rows"),
    (
        "synthesis_u",
        "uncertainty variant, checked by a linear rule",
    ),
    (
        "analysis_u",
        "uncertainty variant, checked by a linear rule",
    ),
    ("rotate_u", "uncertainty variant, checked by a linear rule"),
    (
        "power_spectrum_u",
        "uncertainty variant, checked by a linear rule",
    ),
    (
        "spin_column",
        "checked against spin_value, no reference rows",
    ),
    (
        "equal_area_pixels",
        "checked by properties, no reference rows",
    ),
    (
        "spin_coefficient_index",
        "index rule, checked by properties only",
    ),
    (
        "spin_scratch_len",
        "helper: a buffer size, no reference rows",
    ),
    (
        "spin_synthesis",
        "checked by round trip, no reference rows of its own",
    ),
    ("spin_analysis", "checked by round trip, no reference rows"),
    (
        "spin_analysis_refined",
        "checked by round trip, no reference rows",
    ),
    (
        "spin_synthesis_u",
        "uncertainty variant, checked by a linear rule",
    ),
    (
        "spin_analysis_u",
        "uncertainty variant, checked by a linear rule",
    ),
    (
        "vector_work_len",
        "helper: a buffer size, no reference rows",
    ),
    (
        "vector_analysis",
        "checked by round trip, no reference rows",
    ),
    ("divergence", "checked by properties, no reference rows"),
    ("vertical_curl", "checked by properties, no reference rows"),
    (
        "inverse_laplacian",
        "checked as the inverse of laplacian, no reference rows",
    ),
    (
        "laplacian_u",
        "uncertainty variant, checked by a linear rule",
    ),
    (
        "inverse_laplacian_u",
        "uncertainty variant, checked by a linear rule",
    ),
    (
        "gaussian_smooth_u",
        "uncertainty variant, checked by a linear rule",
    ),
    (
        "wigner_3j_range",
        "returns a range of degrees, checked by properties",
    ),
    (
        "bin_matrix",
        "checked by a small exact example, no reference rows",
    ),
    (
        "bin_spectrum",
        "checked by a small exact example, no reference rows",
    ),
    (
        "decouple_u",
        "uncertainty variant, checked by a linear rule",
    ),
    ("apodised_cap", "checked by properties, no reference rows"),
    (
        "bin_spectrum_u",
        "uncertainty variant, checked by a linear rule",
    ),
];

/// Documented functions that the report holds under the name of their fixture.
const ALIASES: &[(&str, &str)] = &[
    ("synthesis_at", "synthesis_at"),
    ("wigner_3j", "w3j_exact"),
    ("wigner_3j_all", "w3j_all"),
    ("clebsch_gordan", "cg"),
    ("laplacian", "laplacian_scalar"),
    ("gaussian_smooth", "smooth_factor"),
    ("gradient_field", "vector_gradient"),
    ("vector_synthesis", "vector_curl"),
];

fn documented() -> Vec<String> {
    let page = include_str!("../docs/pages/functions.md");
    page.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .flat_map(|h| {
            h.split(',')
                .map(|n| n.trim().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

fn in_report(report: &str, name: &str) -> bool {
    let alias = ALIASES
        .iter()
        .find(|(f, _)| *f == name)
        .map_or(name, |(_, a)| *a);
    report.contains(&format!("\"name\":\"{alias}\""))
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let report = include_str!("../docs/validation-report.json");
    let names = documented();
    assert!(names.len() > 30, "the page headings were not read");
    for n in &names {
        let listed = NOT_IN_REPORT.iter().any(|(f, _)| f == n);
        assert!(
            in_report(report, n) || listed,
            "{n} is neither in the report nor listed"
        );
    }
}

#[test]
fn a_listed_function_is_not_in_the_report() {
    let report = include_str!("../docs/validation-report.json");
    let names = documented();
    for (f, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{f} has no reason");
        assert!(
            !in_report(report, f),
            "{f} is in the report and in NOT_IN_REPORT"
        );
        assert!(
            names.iter().any(|n| n == f),
            "{f} has no section on the page"
        );
    }
}
