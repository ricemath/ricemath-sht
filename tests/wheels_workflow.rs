//! Checks the wheels workflow and the 0.1.0 release state of the root crate.
#[cfg(test)]
fn read(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(full).unwrap()
}

#[test]
fn only_a_py_tag_publishes_wheels() {
    let text = read(".github/workflows/wheels.yml");
    assert!(text.contains("tags: ['py-v*']"));
    assert!(!text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    let publish = text.split("\n  publish:").nth(1).unwrap();
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(publish.contains("environment: pypi"));
    assert!(publish.contains("id-token: write"));
}

#[test]
fn root_crate_is_0_1_0_and_publishable() {
    let toml = read("Cargo.toml");
    assert!(toml.contains("version = \"0.1.0\""));
    assert!(!toml.contains("publish = false"));
    assert!(toml.contains("include = [\"/src/**\""));
    assert!(read("python/pyproject.toml").contains("version = \"0.1.0\""));
    assert!(read("CHANGELOG.md").contains("## 0.1.0 - 2026-12-24"));
}
