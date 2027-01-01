//! The package check selects the current Rust archive among binding and old archives.
#![cfg(test)]

#[test]
fn current_archive_is_required_even_when_other_archives_exist() {
    use std::process::Command;

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = root.join("tools/gate.sh");
    if !gate.is_file() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "tools/gate.sh is required for repository tests"
        );
        eprintln!("package archive check is absent from the unpacked package");
        return;
    }
    let gate = std::fs::read_to_string(gate).unwrap();
    let selection = gate
        .split("cargo package --no-verify --allow-dirty --offline $J")
        .nth(1)
        .unwrap()
        .split_once('\n')
        .unwrap()
        .1
        .split("python3 -I -c 'import sys, tarfile;")
        .next()
        .unwrap();
    let work = root
        .join("target")
        .join(format!("package-archive-test-{}", std::process::id()));
    let archives = work.join("target/package");
    std::fs::create_dir_all(&archives).unwrap();
    std::fs::copy(root.join("Cargo.toml"), work.join("Cargo.toml")).unwrap();
    let name = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");
    for other in [
        format!("{name}-capi-{version}.crate"),
        format!("{name}-wasm-{version}.crate"),
        format!("{name}-0.0.0.crate"),
    ] {
        std::fs::write(archives.join(other), []).unwrap();
    }
    let missing = Command::new("bash")
        .args(["-euc", selection])
        .current_dir(&work)
        .output()
        .unwrap();
    let exact = format!("{name}-{version}.crate");
    std::fs::write(archives.join(&exact), []).unwrap();
    let script = format!("{selection}\nprintf '%s' \"$pkg_crate\"\n");
    let present = Command::new("bash")
        .args(["-euc", &script])
        .current_dir(&work)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&work).unwrap();
    assert!(
        !missing.status.success(),
        "missing current archive was accepted"
    );
    assert!(
        String::from_utf8_lossy(&missing.stdout).contains(&exact),
        "the error must name the missing archive"
    );
    assert!(
        present.status.success(),
        "{}",
        String::from_utf8_lossy(&present.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&present.stdout),
        format!("target/package/{exact}")
    );
}
