//! Checks the `NuGet` workflow and package metadata: pinned actions, no publish step, the pack script in the gate.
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
fn workflow_uploads_the_artifact_and_never_publishes() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("bash csharp/pack.sh target/csharp/native"));
    for word in [
        "nuget push",
        "NUGET_API_KEY",
        "secrets.",
        "environment:",
        "id-token",
        "curl",
    ] {
        assert!(!text.contains(word), "{word}");
    }
    assert!(text.contains("contents: read"));
}

#[test]
fn gate_runs_the_pack_script() {
    let gate = read("tools/gate.sh");
    assert!(gate.lines().any(|l| l.trim() == "bash csharp/pack.sh"));
    let pack = read("csharp/pack.sh");
    assert!(pack.contains("dotnet pack csharp/src"));
    assert!(pack.contains("--source \"$out/pkg\""));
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
        "<Authors>Kevin J. Rice</Authors>",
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
