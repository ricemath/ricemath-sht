//! The gate stops when a tool is missing (`require_tools` in `tools/gate_tools.sh`).
#![cfg(not(miri))]

use std::process::Command;

#[cfg(test)]
fn run(path: &str, tools: &str) -> Option<(i32, String)> {
    let helper = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_tools.sh");
    if !helper.is_file() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "tools/gate_tools.sh is required for repository tests"
        );
        return None;
    }
    let script = format!(". \"$1\"; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script, "gate-tools-test"])
        .arg(helper)
        .env("PATH", path)
        .output();
    match out {
        Ok(o) => Some((
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )),
        Err(_) => Some((-1, String::new())),
    }
}

#[test]
fn names_every_missing_tool_and_fails() {
    let Some((code, text)) = run("/nonexistent-dir", "no-such-tool-a no-such-tool-b") else {
        return;
    };
    assert_eq!(code, 1);
    assert!(text.contains("MISSING TOOL: no-such-tool-a"));
    assert!(text.contains("MISSING TOOL: no-such-tool-b"));
}

#[test]
fn passes_when_all_tools_exist() {
    let Some((code, text)) = run("/usr/bin:/bin", "ls") else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(text, "");
}
