//! Tests of `tools/lint.sh` in a temporary git repository with a false linter on its own PATH.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(dir: &Path, program: &str, args: &[&str], path: &str) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run")
}

fn setup(name: &str, verdict: &str) -> Option<(PathBuf, String)> {
    let script = root().join("tools/lint.sh");
    if !script.is_file() {
        println!("tools/lint.sh is not here (unpacked crate): test passes");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("lint_script_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("tools")).expect("tools");
    std::fs::create_dir_all(dir.join("bin")).expect("bin");
    std::fs::create_dir_all(dir.join("capi")).expect("capi");
    std::fs::create_dir_all(dir.join("fortran/src")).expect("fortran");
    std::fs::copy(&script, dir.join("tools/lint.sh")).expect("copy");
    std::fs::write(dir.join("capi/a.c"), "int a;\n").expect("c");
    std::fs::write(dir.join("fortran/src/a.f90"), "program a\nend program a\n").expect("f");
    // A false linter: every tool answers with the verdict, and nothing else is needed.
    for tool in ["cc", "c++", "gfortran"] {
        let file = dir.join("bin").join(tool);
        std::fs::write(&file, format!("#!/bin/sh\nexit {verdict}\n")).expect("tool");
        run(
            &dir,
            "chmod",
            &["+x", file.to_str().expect("utf8")],
            "/usr/bin:/bin",
        );
    }
    let path = format!("{}:/usr/bin:/bin", dir.join("bin").display());
    for args in [
        vec!["init", "-q"],
        vec!["add", "-A"],
        vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "x",
        ],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        assert!(run(&dir, "git", &args, &path).status.success());
    }
    Some((dir, path))
}

fn text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn clean_branch_names_no_language() {
    let Some((dir, path)) = setup("clean", "0") else {
        return;
    };
    let o = run(&dir, "sh", &["tools/lint.sh"], &path);
    assert!(o.status.success());
    assert!(!text(&o).contains("lint:"), "{}", text(&o));
}

#[test]
fn new_file_lints_only_its_language() {
    let Some((dir, path)) = setup("new", "0") else {
        return;
    };
    std::fs::write(dir.join("capi/b.c"), "int b;\n").expect("new");
    let o = run(&dir, "sh", &["tools/lint.sh"], &path);
    assert!(o.status.success());
    let out = text(&o);
    assert!(out.contains("lint: capi is done"), "{out}");
    assert!(!out.contains("fortran"), "{out}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    let Some((dir, path)) = setup("red", "1") else {
        return;
    };
    std::fs::write(dir.join("capi/b.c"), "int b;\n").expect("new");
    let o = run(&dir, "sh", &["tools/lint.sh"], &path);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o).contains("lint: capi has findings"), "{}", text(&o));
}
