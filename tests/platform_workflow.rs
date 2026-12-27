//! Checks the platform workflow: the Alpine job finds the one .crate file with star expansion on,
//! and the emulated job registers an emulator of version 8 or later before the cross tests.
#![cfg(test)]

use core::error::Error;
use std::path::Path;
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const WORKFLOW: &str = ".github/workflows/platform-tests.yml";
const CRATE_NAME: &str = "ricemath-sht";
const FIND_LINE: &str = r#"set -- target/package/"$CRATE_NAME"-*.crate"#;
const REASON: &str = "expected exactly one .crate file";

fn workflow_text() -> Result<String, Box<dyn Error>> {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKFLOW);
    Ok(std::fs::read_to_string(full)?)
}

// The shell lines from `set +f` before the .crate search down to the reason line of the check.
fn alpine_find_block(text: &str) -> Result<String, Box<dyn Error>> {
    let lines: Vec<&str> = text.lines().collect();
    let find = lines
        .iter()
        .position(|line| line.trim() == FIND_LINE)
        .ok_or("the Alpine .crate search line is missing")?;
    let start = find.checked_sub(1).ok_or("no line before the search")?;
    let before = lines.get(start).map_or("", |line| line.trim());
    if before != "set +f" {
        return Err("the Alpine .crate search is not preceded by set +f".into());
    }
    let end = lines
        .iter()
        .enumerate()
        .skip(find)
        .find(|(_, line)| line.contains(REASON))
        .map(|(index, _)| index)
        .ok_or("the Alpine reason line is missing")?;
    let block = lines
        .get(start..=end)
        .ok_or("the Alpine block has no lines")?;
    Ok(block.join("\n"))
}

// Runs the block with sh in a new folder that holds `files` .crate files; returns the exit status.
fn run_block(block: &str, files: usize) -> Result<i32, Box<dyn Error>> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "platform-workflow-{}-{nanos}-{files}",
        std::process::id()
    ));
    let package = dir.join("target").join("package");
    std::fs::create_dir_all(&package)?;
    for index in 0..files {
        let name = format!("{CRATE_NAME}-0.1.{index}.crate");
        std::fs::write(package.join(name), b"")?;
    }
    let status = Command::new("sh")
        .args(["-eu", "-c", block])
        .current_dir(&dir)
        .env("CRATE_NAME", CRATE_NAME)
        .status()?;
    std::fs::remove_dir_all(&dir)?;
    Ok(status.code().ok_or("sh was ended by a signal")?)
}

#[test]
fn alpine_finds_one_crate_file_with_star_expansion() -> TestResult {
    let block = alpine_find_block(&workflow_text()?)?;
    assert_eq!(run_block(&block, 1)?, 0, "one .crate file must pass");
    assert_eq!(run_block(&block, 0)?, 1, "no .crate file must fail");
    assert_eq!(run_block(&block, 2)?, 1, "two .crate files must fail");
    Ok(())
}

#[test]
fn emulator_is_registered_and_checked_before_the_cross_tests() -> TestResult {
    let text = workflow_text()?;
    let job = text
        .split("\n  emulated:")
        .nth(1)
        .ok_or("the emulated job is missing")?;
    let register = job
        .find("tonistiigi/binfmt --install all")
        .ok_or("the binfmt install step is missing")?;
    let version = job
        .find("tonistiigi/binfmt --version")
        .ok_or("the binfmt version step is missing")?;
    let cross = job
        .find("cross test")
        .ok_or("the cross test step is missing")?;
    assert!(
        register < version,
        "install must come before the version check"
    );
    assert!(
        version < cross,
        "the version check must come before the tests"
    );
    assert!(
        job.contains("-lt 8"),
        "the version check must reject a major number below 8"
    );
    Ok(())
}

#[test]
fn every_c_test_target_runs_in_each_platform_job() -> TestResult {
    let text = workflow_text()?;
    let test_files = std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/tests"))?
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "rs")
        })
        .count();
    assert!(
        test_files > 0,
        "the C package must have integration test targets"
    );

    for name in ["native", "musl"] {
        let body = text
            .split(&format!("\n  {name}:"))
            .nth(1)
            .ok_or_else(|| format!("the {name} job is missing"))?;
        assert!(
            body.contains("cargo test --release --locked -j 2 -p \"$C_LIBRARY_PACKAGE\""),
            "{name} must run every C package test target in one Cargo command"
        );
        assert!(
            !body.contains("--test \"$t\""),
            "{name} must not select only a workflow-maintained subset"
        );
    }

    let emulated = text
        .split("\n  emulated:")
        .nth(1)
        .ok_or("the emulated job is missing")?;
    assert!(
        emulated.contains(
            "cross test --release --locked -j 2 --target \"$TARGET\" -p \"$C_LIBRARY_PACKAGE\""
        ),
        "emulated must run every C package test target under cross"
    );
    assert!(
        emulated.contains("CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/capi-test\""),
        "the emulated C test command must use an explicit target folder"
    );
    Ok(())
}
