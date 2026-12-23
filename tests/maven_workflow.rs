//! Checks the Maven workflow: pinned actions, tag-only publishing and no foreign workflow.
#[cfg(test)]
fn read(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(full).unwrap()
}

#[test]
fn each_action_has_a_full_commit_id() {
    let text = read(".github/workflows/maven.yml");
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
    let text = read(".github/workflows/maven.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: maven-central"));
    let publish = text.split("\n  publish:").nth(1).unwrap();
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("is not set"));
    assert!(publish.contains("already on Maven Central"));
    let before = text.split("\n  publish:").next().unwrap();
    assert!(!before.contains("mvn"));
}

#[test]
fn pom_has_the_cargo_version() {
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .unwrap()
        .trim_end_matches('"');
    let pom = read("java/pom.xml");
    assert!(pom.contains(&format!("<version>{version}</version>")));
    for field in [
        "<groupId>com.ricemath</groupId>",
        "<artifactId>ricemath-sht</artifactId>",
        "<url>https://ricemath.com</url>",
        "<scm>",
        "<developer>",
        "maven-source-plugin",
        "maven-javadoc-plugin",
    ] {
        assert!(pom.contains(field), "{field}");
    }
    assert_eq!(pom.matches("<license>").count(), 2);
    assert!(!pom.contains("<dependencies>"));
}
