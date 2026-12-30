//! Checks the final names and fields of the Go module and the Ada crate.
//! The files are read at run time. When a folder is absent (for example in the unpacked crate), the test prints a message and passes.

use std::path::{Path, PathBuf};

#[cfg(test)]
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(test)]
fn folder_present(name: &str) -> Option<PathBuf> {
    let dir = root().join(name);
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("skipped: folder {name}/ is not in this copy");
        None
    }
}

#[cfg(test)]
fn read_in(dir: &Path, file: &str) -> String {
    let full = dir.join(file);
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {}: {e}", full.display()))
}

#[test]
fn go_module_has_its_final_path_and_package_comment() {
    let Some(go) = folder_present("go") else {
        return;
    };
    let module = read_in(&go, "go.mod");
    assert!(
        module
            .lines()
            .any(|l| l.trim() == "module ricemath.com/sht"),
        "go/go.mod module line"
    );
    assert!(
        module.lines().any(|l| l.trim() == "go 1.24"),
        "go/go.mod go version"
    );
    assert!(
        !module.contains("require"),
        "go/go.mod must have no require line"
    );
    let doc = read_in(&go, "doc.go");
    assert!(doc.contains("\npackage sht\n"), "go/doc.go package name");
    assert!(doc.contains("// Package sht "), "go/doc.go package comment");
    assert!(doc.contains("sht.LegendreColumn("), "go/doc.go example");
    assert!(doc.contains("docs/go.md"), "go/doc.go list pointer");
    let readme = read_in(&go, "README.md");
    assert!(
        readme.contains("ricemath.com/sht") && readme.contains("package name is `sht`"),
        "go/README.md module and package"
    );
}

#[test]
fn ada_crate_has_its_final_name_and_authors() {
    let Some(ada) = folder_present("ada") else {
        return;
    };
    let alire = read_in(&ada, "alire.toml");
    let lines: Vec<&str> = alire.lines().map(str::trim).collect();
    assert!(lines.contains(&"name = \"ricemath_sht\""), "ada name");
    assert!(lines.contains(&"version = \"0.1.0\""), "ada version");
    assert!(
        lines.contains(&"licenses = \"MIT OR Apache-2.0\""),
        "ada licence"
    );
    assert!(
        lines.contains(&"authors = [\"Kevin J. Rice\"]"),
        "ada authors"
    );
    assert!(
        lines.contains(&"website = \"https://ricemath.com/sht\""),
        "ada website"
    );
}
