//! Run the complete Rust and Python examples in the task guides.

#[test]
fn guides_and_results_are_checked() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        eprintln!("docs/guide is absent from the crate file; guide checks skipped");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/document_examples.py", "--self-test"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("GUIDES OK:"));
    assert!(report.contains("Wrong numbers rejected for Rust and Python"));
}
