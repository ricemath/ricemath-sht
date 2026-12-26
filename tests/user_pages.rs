//! Tests of the user pages: the quick start of README.md and the page check.
use ricemath_sht::gauss_legendre_rings;
use std::process::Command;

/// The program of the quick start in README.md prints the lines that the page shows.
#[test]
fn quick_start_output_matches_readme() {
    let (mut z, mut w) = ([0.0_f64; 2], [0.0_f64; 2]);
    gauss_legendre_rings(&mut z, &mut w).unwrap();
    let mut lines = Vec::new();
    for i in 0..2 {
        lines.push(format!("ring {i}: z = {:.6}, weight = {:.6}", z[i], w[i]));
    }
    let readme = std::fs::read_to_string("README.md").unwrap();
    assert!(readme.contains("## Quick start"));
    assert!(
        readme.contains(&lines.join("\n")),
        "README.md output differs: {lines:?}"
    );
}

/// The page check passes the repository.
#[test]
fn check_passes_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// The self-test of the check shows that a page without the footer fails and is named.
#[test]
fn check_fails_for_a_page_without_the_footer() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
