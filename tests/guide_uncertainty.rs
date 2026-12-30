//! The examples of docs/guide/numbers-with-an-uncertainty.md give the output on the page.
use std::path::{Path, PathBuf};
use std::process::Command;

/// The guide folder is absent from the unpacked crate file: then the test prints a message and passes.
fn guide() -> Option<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        eprintln!("docs/guide is not here (crate file): test skipped");
        return None;
    }
    let page =
        std::fs::read_to_string(root.join("docs/guide/numbers-with-an-uncertainty.md")).unwrap();
    Some((root.to_path_buf(), page))
}

#[test]
fn guide_example_output_is_on_the_page() {
    let Some((root, page)) = guide() else { return };
    let out = Command::new(env!("CARGO"))
        .args(["run", "--offline", "-q", "--example", "guide_uncertainty"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 3);
    for line in text.lines() {
        assert!(page.contains(line), "missing on page: {line}");
    }
}

#[test]
fn guide_is_linked_and_explains_std_dev() {
    let Some((root, page)) = guide() else { return };
    let second = page.find("## Without uncertainty nothing changes").unwrap();
    assert!(page.find("plain call").unwrap() < second);
    assert!(page.contains("`std_dev` is the standard deviation"));
    assert!(page.contains("A `std_dev` of 0 means the number is exact"));
    for file in [
        "README.md",
        "docs/pages/functions.md",
        "docs/guide/index.md",
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        assert!(text.contains("numbers-with-an-uncertainty"), "{file}");
    }
}
