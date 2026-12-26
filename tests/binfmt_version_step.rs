//! Runs the emulator version step of the platform workflow against a stand-in `docker`.
//! The real `binfmt --version` writes its text to standard error, so the step must read both streams.
#![cfg(test)]

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const WORKFLOW: &str = ".github/workflows/platform-tests.yml";
const STEP_START: &str = "tonistiigi/binfmt --version";
const STEP_END: &str = "Emulator version";

// The shell lines of the version check, from the `docker run` line to the success echo.
fn step_text() -> Result<String, Box<dyn Error>> {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKFLOW);
    let text = std::fs::read_to_string(full)?;
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.contains(STEP_START))
        .ok_or("the binfmt --version line is missing")?;
    let end = lines
        .iter()
        .position(|line| line.contains(STEP_END))
        .ok_or("the success line is missing")?;
    if end < start {
        return Err("the success line comes before the version line".into());
    }
    Ok(format!("{}\n", lines[start..=end].join("\n")))
}

// Runs the step with a `docker` stand-in whose body is `body`; returns success and the output text.
#[cfg(unix)]
fn run_step(name: &str, body: &str) -> Result<(bool, String), Box<dyn Error>> {
    use std::os::unix::fs::PermissionsExt;

    let dir: PathBuf =
        std::env::temp_dir().join(format!("binfmt-step-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let docker = dir.join("docker");
    std::fs::write(&docker, format!("#!/bin/sh\n{body}\n"))?;
    std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755))?;
    let script = dir.join("step.sh");
    std::fs::write(&script, step_text()?)?;

    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = Command::new("bash")
        .arg(&script)
        .env("PATH", path)
        .output()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    std::fs::remove_dir_all(&dir)?;
    Ok((output.status.success(), text))
}

#[cfg(unix)]
#[test]
fn version_on_standard_error_is_read() -> TestResult {
    let (ok, text) = run_step("stderr", r#"echo "tonistiigi/binfmt version 9.0.1" >&2"#)?;
    assert!(ok, "the step failed: {text}");
    assert!(text.contains("Emulator version 9.0.1 registered"), "{text}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn silent_emulator_fails_the_step() -> TestResult {
    let (ok, text) = run_step("silent", "true")?;
    assert!(!ok, "a silent emulator must fail the step: {text}");
    assert!(text.contains("FAILED: no emulator version found"), "{text}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn version_below_eight_fails_the_step() -> TestResult {
    let (ok, text) = run_step("old", r#"echo "tonistiigi/binfmt version 7.1.0" >&2"#)?;
    assert!(!ok, "a major version below 8 must fail the step: {text}");
    assert!(text.contains("below 8"), "{text}");
    Ok(())
}
