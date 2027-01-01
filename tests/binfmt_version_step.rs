//! Runs the emulator version step of the platform workflow against a stand-in `docker`.
//! The real `binfmt --version` writes its text to standard error, so the step must read both streams.
#![cfg(test)]

use core::error::Error;
use std::path::Path;
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const WORKFLOW: &str = ".github/workflows/platform-tests.yml";
const STEP_START: &str = "tonistiigi/binfmt --version";
const STEP_END: &str = "Emulator version";

// The shell lines of the version check, from the `docker run` line to the success echo.
#[cfg(test)]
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

// Runs the step with a shell function stand-in; returns success and the output text.
#[cfg(test)]
#[cfg(unix)]
fn run_step(body: &str) -> Result<(bool, String), Box<dyn Error>> {
    // Read the stand-in as shell text. A temporary executable can fail with ETXTBSY.
    let script = format!("docker() {{\n{body}\n}}\n{}", step_text()?);
    let output = Command::new("bash").arg("-c").arg(script).output()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok((output.status.success(), text))
}

#[cfg(unix)]
#[test]
fn version_on_standard_error_is_read() -> TestResult {
    let (ok, text) = run_step(r#"echo "tonistiigi/binfmt version 9.0.1" >&2"#)?;
    assert!(ok, "the step failed: {text}");
    assert!(text.contains("Emulator version 9.0.1 registered"), "{text}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn silent_emulator_fails_the_step() -> TestResult {
    let (ok, text) = run_step("true")?;
    assert!(!ok, "a silent emulator must fail the step: {text}");
    assert!(text.contains("FAILED: no emulator version found"), "{text}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn version_below_eight_fails_the_step() -> TestResult {
    let (ok, text) = run_step(r#"echo "tonistiigi/binfmt version 7.1.0" >&2"#)?;
    assert!(!ok, "a major version below 8 must fail the step: {text}");
    assert!(text.contains("below 8"), "{text}");
    Ok(())
}
