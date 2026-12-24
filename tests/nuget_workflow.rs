//! Checks the `NuGet` workflow and package metadata: pinned actions, tag-only publishing, no foreign workflow.
#[cfg(test)]
fn read(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(full).unwrap()
}

#[test]
fn each_action_has_a_full_commit_id() {
    let text = read(".github/workflows/nuget.yml");
    let mut count = 0;
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap().trim();
        let id = spec
            .split('@')
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        assert_eq!(id.len(), 40, "{line}");
        assert!(id.bytes().all(|b| b.is_ascii_hexdigit()), "{line}");
        assert!(!spec.starts_with("ricemath/"), "{line}");
        count += 1;
    }
    assert!(count >= 5);
}

#[test]
fn only_a_version_tag_publishes() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: nuget"));
    let publish = text.split("  publish:").nth(1).unwrap();
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("is not set"));
    assert!(publish.contains("already on NuGet"));
    assert_eq!(text.matches("nuget push").count(), 1);
}

#[test]
fn package_metadata_has_licence_readme_and_repository() {
    let text = read("csharp/src/RiceMath.Sht.csproj");
    for field in [
        "<PackageId>RiceMath.Sht</PackageId>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<RepositoryUrl>https://github.com/ricemath/ricemath-sht</RepositoryUrl>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
    ] {
        assert!(text.contains(field), "{field}");
    }
    assert!(!text.contains("PackageReference"));
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .unwrap()
        .trim_end_matches('"');
    assert!(text.contains(&format!("<Version>{version}</Version>")));
}
