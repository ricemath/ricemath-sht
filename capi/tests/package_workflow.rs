//! Given the reusable platform workflow, when its three jobs are read, then each one tests the
//! unpacked crate package, and the native and Alpine jobs check for exactly one `.crate` file.

#[cfg(test)]
fn job(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../.github/workflows/platform-tests.yml");
    let text = std::fs::read_to_string(path).unwrap();
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    let rest = &text[start + 1..];
    let end = rest[1..].find("\n  ").map_or(rest.len(), |_| {
        rest.match_indices("\n  ")
            .map(|(i, _)| i)
            .find(|&i| !rest[i + 3..].starts_with(' '))
            .unwrap_or(rest.len())
    });
    rest[..end].to_string()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    for name in ["native", "musl", "emulated"] {
        let body = job(name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("target/package-test"), "{name}");
    }
}

#[test]
fn native_and_alpine_check_for_one_crate_file() {
    for name in ["native", "musl"] {
        assert!(
            job(name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    assert!(job("native").contains("cygpath -u"));
}

#[test]
fn emulated_job_uses_the_cross_config() {
    assert!(job("emulated").contains("CROSS_CONFIG"));
    let cfg = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml"),
    )
    .unwrap();
    assert!(cfg.contains("[target.s390x-unknown-linux-gnu]\nrunner = \"native\""));
}
