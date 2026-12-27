//! Given a Linux build of the C library, when its SONAME and a program linked with its full path are read,
//! then the SONAME is the short name and the program needs only the short name.

#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

const SHORT: &str = "libricemath_sht_capi.so";

/// Builds the shared library with `cargo build --offline -p CRATE` and returns its path in the
/// target folder (`CARGO_TARGET_DIR` when it is set). `cargo test` alone does not build a cdylib,
/// and an old file can remain in target/ from before a change, so the test builds it itself.
#[cfg(test)]
fn shared_library() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", env!("CARGO_PKG_NAME")])
        .status()
        .unwrap();
    assert!(status.success(), "cargo build failed");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("target")
        });
    let lib = target.join("debug").join(SHORT);
    assert!(lib.exists(), "no {} after the build", lib.display());
    lib
}

/// Runs `readelf -d` on a file and returns its standard output.
#[cfg(test)]
fn readelf(path: &std::path::Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .unwrap();
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8(out.stdout).unwrap()
}

/// Returns the names in the `NEEDED` lines of a `readelf -d` listing.
#[cfg(test)]
fn needed(listing: &str) -> Vec<String> {
    listing
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_string))
        .collect()
}

#[test]
fn soname_is_the_short_name() {
    let listing = readelf(&shared_library());
    let soname = listing
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1)?.split(']').next())
        .map(str::to_string);
    assert_eq!(soname.as_deref(), Some(SHORT), "{listing}");
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-check");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").unwrap();
    let prog = dir.join("prog");
    let status = Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&prog)
        .status()
        .unwrap();
    assert!(status.success(), "link failed");
    let names = needed(&readelf(&prog));
    assert!(names.iter().any(|n| n == SHORT), "{names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "a NEEDED entry names a folder: {names:?}"
    );
}
