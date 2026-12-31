//! The gate stops when a tool is missing (`require_tools` in `tools/gate_tools.sh`).
#![cfg(not(miri))]

use std::process::Command;

fn run(path: &str, tools: &str) -> (i32, String) {
    let script = format!(
        ". {}/tools/gate_tools.sh; require_tools {tools}",
        env!("CARGO_MANIFEST_DIR")
    );
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .output();
    match out {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        ),
        Err(_) => (-1, String::new()),
    }
}

#[test]
fn names_every_missing_tool_and_fails() {
    let (code, text) = run("/nonexistent-dir", "no-such-tool-a no-such-tool-b");
    assert_eq!(code, 1);
    assert!(text.contains("MISSING TOOL: no-such-tool-a"));
    assert!(text.contains("MISSING TOOL: no-such-tool-b"));
}

#[test]
fn passes_when_all_tools_exist() {
    let (code, text) = run("/usr/bin:/bin", "ls");
    assert_eq!(code, 0);
    assert_eq!(text, "");
}
