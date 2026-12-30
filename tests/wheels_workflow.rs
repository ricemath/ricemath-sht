//! Checks the wheels workflow and the 0.1.0 release state of the root crate.
#[cfg(test)]
fn read(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(full).unwrap()
}

/// The text of a joined file: `tools/parts.py` joins it from its folder, also in a fresh clone.
#[cfg(test)]
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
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
    assert!(joined("CHANGELOG.md").contains("## 0.1.0 - 2026-12-24"));
}

#[test]
fn every_uses_line_is_local_or_pinned_to_a_commit() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            let t = line.trim_start().trim_start_matches("- ");
            let Some(target) = t.strip_prefix("uses:") else {
                continue;
            };
            let target = target.split_whitespace().next().unwrap_or("");
            checked += 1;
            assert!(!target.starts_with("ricemath/"), "{path:?}: {line}");
            if target.starts_with("./") {
                continue;
            }
            let id = target.rsplit('@').next().unwrap_or("");
            assert!(
                target.contains('@') && id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{path:?}: {line}"
            );
        }
    }
    assert!(checked > 0);
}
