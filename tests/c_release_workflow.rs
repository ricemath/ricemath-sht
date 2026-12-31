//! Checks the C archive workflow: pinned actions, current runners, names and tag-only publishing.
#[cfg(test)]
fn read(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(full).unwrap()
}

const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

#[test]
fn each_action_has_a_full_commit_id() {
    let text = read(".github/workflows/c-release.yml");
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap().trim();
        let id = spec
            .split('@')
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
        assert!(!spec.starts_with("ricemath/"), "{line}");
        count += 1;
    }
    assert!(count >= 4);
}

#[test]
fn no_retired_runner() {
    let text = read(".github/workflows/c-release.yml");
    assert!(!text.contains("macos-13") && !text.contains("macos-14"));
    assert!(text.contains("windows-11-arm"));
}

#[test]
fn names_match_cargo_toml() {
    let text = read(".github/workflows/c-release.yml");
    let root = read("Cargo.toml");
    let capi = read("capi/Cargo.toml");
    assert!(root.contains("name = \"ricemath-sht\""));
    assert!(capi.contains("name = \"ricemath-sht-capi\""));
    assert!(capi.contains("name = \"ricemath_sht_capi\""));
    for want in [
        "LIB_CAPI_PACKAGE: ricemath-sht-capi",
        "LIB_CAPI_FILE: ricemath_sht_capi",
        "LIB_HEADER: ricemath_sht.h",
    ] {
        assert!(text.contains(want), "{want}");
    }
    assert!(!text.contains("roots"));
}

#[test]
fn six_targets_in_matrix_and_publish_list() {
    let text = read(".github/workflows/c-release.yml");
    let publish = text.lines().find(|l| l.contains("for target in")).unwrap();
    for t in TARGETS {
        assert!(text.contains(&format!("- target: {t}")), "{t}");
        assert!(publish.contains(t), "{t}");
    }
    assert!(text.contains("-eq 10"));
}

#[test]
fn levels_and_windows_arm_are_in_the_matrix() {
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert_eq!(text.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(
            text.matches(&format!("level: {level}\n")).count(),
            2,
            "{level}"
        );
        let flags = format!("rustflags: -C target-cpu={level} -C target-feature=-fma");
        assert_eq!(text.matches(&flags).count(), 2, "{level}");
    }
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("package=\"${LIB_CAPI_PACKAGE}-${version}-${TARGET}${suffix}\""));
    let publish = text.lines().find(|l| l.contains("for target in")).unwrap();
    for t in ["linux-gnu", "windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            assert!(publish.contains(&format!("{t}-{level}")), "{t} {level}");
        }
    }
}

#[test]
fn c_api_doc_lists_the_levels() {
    let doc = read("docs/c-api.md");
    for level in ["baseline", "x86-64-v3", "x86-64-v4"] {
        assert!(doc.contains(level), "{level}");
    }
}

#[test]
fn one_sha256sums_file_and_tag_only_publish() {
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("dist/SHA256SUMS dist/ricemath-sht-capi.cdx.json --clobber"));
    assert!(!text.contains("SHA256SUMS.txt"));
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("github.event_name == 'push'"));
    assert!(text.contains("refs/tags/v") && text.contains("refs/tags/c-v"));
}

#[test]
fn c_api_doc_has_download_steps_and_platforms() {
    let doc = read("docs/c-api.md");
    assert!(doc.contains("SHA256SUMS"));
    for t in TARGETS {
        assert!(doc.contains(t), "{t}");
    }
}
