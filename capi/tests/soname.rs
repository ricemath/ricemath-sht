//! Given a Linux build of the C library, when its SONAME and a program linked with its full path are read,
//! then the SONAME is the short name and the program needs only the short name.

#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

const SHORT: &str = "libricemath_sht_capi.so";

/// Returns true when a missing shared library is not an error: the test runs on musl, or the
/// workflow sets `SHT_SKIP_MISSING_LIBRARY` for a system that is not the build machine (emulated jobs).
#[cfg(test)]
fn may_skip() -> bool {
    cfg!(target_env = "musl") || std::env::var_os("SHT_SKIP_MISSING_LIBRARY").is_some()
}

/// Builds the shared library with `cargo build --offline -p CRATE` and returns its path. The search
/// order is `CARGO_TARGET_DIR` (or `target/`): `debug/`, then the folders of the target triples
/// (`<triple>/debug/`), then `release/`, then `<triple>/release/`. `cargo test` alone does not build
/// a cdylib, and an old file can remain in target/ from before a change, so the test builds it first.
/// Returns `None` (after one line of output) when no library exists and `may_skip` is true.
#[cfg(test)]
fn shared_library() -> Option<PathBuf> {
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", env!("CARGO_PKG_NAME")])
        .status()
        .unwrap();
    if !status.success() {
        assert!(may_skip(), "cargo build failed");
    }
    let base = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    };
    let mut triples: Vec<PathBuf> = std::fs::read_dir(&base)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_dir()
                && !matches!(
                    p.file_name().and_then(|n| n.to_str()),
                    Some("debug" | "release")
                )
        })
        .collect();
    triples.sort();
    let mut dirs = vec![base.join("debug")];
    dirs.extend(triples.iter().map(|t| t.join("debug")));
    dirs.push(base.join("release"));
    dirs.extend(triples.iter().map(|t| t.join("release")));
    if let Some(lib) = dirs.iter().map(|d| d.join(SHORT)).find(|p| p.exists()) {
        return Some(lib);
    }
    if may_skip() {
        println!(
            "SKIP: no {SHORT} under {} on this system (musl or not the build machine)",
            base.display()
        );
        return None;
    }
    panic!("no {SHORT} under {} after the build", base.display());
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
    let Some(lib) = shared_library() else { return };
    let listing = readelf(&lib);
    let soname = listing
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1)?.split(']').next())
        .map(str::to_string);
    assert_eq!(soname.as_deref(), Some(SHORT), "{listing}");
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let Some(lib) = shared_library() else { return };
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
