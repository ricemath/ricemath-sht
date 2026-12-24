//! Checks the release files: workflows, Go licence files, Go module path and the release document.
#[cfg(test)]
fn read(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(full).unwrap()
}

const FLOWS: [&str; 3] = [
    ".github/workflows/release.yml",
    ".github/workflows/npm.yml",
    ".github/workflows/cpan.yml",
];

#[test]
fn workflows_pin_actions_and_hold_no_registry_token() {
    for file in FLOWS {
        let text = read(file);
        assert!(text.contains("\non:\n") && text.contains("jobs:"), "{file}");
        for line in text.lines().filter(|l| l.contains("uses:")) {
            let id = line
                .split('@')
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap();
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{file}: {line}"
            );
        }
        for bad in ["secrets.NPM_TOKEN", "CARGO_REGISTRY_TOKEN: ${{ secrets"] {
            assert!(!text.contains(bad), "{file}: {bad}");
        }
        assert!(!text.to_lowercase().contains("conv"), "{file}");
    }
}

#[test]
fn each_workflow_publishes_only_for_its_own_tag() {
    let release = read(FLOWS[0]);
    assert!(release.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(release.contains("LIB_CRATE_INDEX_PATH: ri/ce/ricemath-sht"));
    assert!(!release.contains("secrets."));
    let npm = read(FLOWS[1]);
    assert!(npm.contains("startsWith(github.ref_name, 'npm-v')"));
    assert!(!npm.contains("secrets."));
    let cpan = read(FLOWS[2]);
    assert!(cpan.contains("refs/tags/perl-v"));
    assert!(cpan.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("perl/Makefile.PL")
            .exists()
    );
}

#[test]
fn go_has_licence_files_equal_to_the_root_and_the_module_path() {
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert_eq!(read(name), read(&format!("go/{name}")), "{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/sht\n"));
    assert!(!read("go/INSTALL.md").is_empty() && !read("go/CHANGELOG.md").is_empty());
}

#[test]
fn release_document_names_each_registry_tag_and_check() {
    let doc = read("docs/release-first.md");
    for want in [
        "crates.io",
        "`v<version>`",
        "npm-v<version>",
        "perl-v<version>",
        "go/v<version>",
        "Check:",
    ] {
        assert!(doc.contains(want), "{want}");
    }
    assert_eq!(doc.matches("- Check:").count(), 4);
}
