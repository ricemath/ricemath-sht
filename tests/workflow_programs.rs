//! Checks that each workflow defines what it uses: `$LIB_` names, `cpanm`, `pytest` and Java.
#[cfg(test)]
fn workflows() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut out = Vec::new();
    // The packaged crate has no workflow folder: nothing to check there.
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, std::fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    out
}

/// Splits a workflow text into (job name, job text).
#[cfg(test)]
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = false;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':')
        {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
            continue;
        }
        if in_jobs {
            if let Some(last) = out.last_mut() {
                last.1.push_str(line);
                last.1.push('\n');
            }
        }
    }
    out
}

#[cfg(test)]
fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let start = i + p;
        let mut end = start + 4;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        if before_ok && end > start + 4 {
            names.push(text[start..end].to_string());
        }
        i = end;
    }
    names
}

#[test]
fn each_lib_name_is_defined() {
    for (file, text) in workflows() {
        for name in lib_names(&text) {
            let def = format!("{name}:");
            assert!(
                text.lines().any(|l| l.trim_start().starts_with(&def)),
                "{file}: {name} is used but not defined"
            );
        }
    }
}

#[test]
fn cpanm_is_installed_before_use() {
    for (file, text) in workflows() {
        for (job, body) in jobs(&text) {
            let Some(first) = body.find("cpanm --notest") else {
                continue;
            };
            let head = &body[..first];
            let install = head.find("apt-get install -y cpanminus");
            assert!(install.is_some(), "{file}/{job}: cpanm is not installed");
            assert!(
                head.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                "{file}/{job}: no PERL5LIB"
            );
            assert!(
                head.contains("$HOME/perl5/bin\" >> \"$GITHUB_PATH\""),
                "{file}/{job}: no PATH"
            );
        }
    }
}

#[test]
fn pytest_is_installed_before_use() {
    for (file, text) in workflows() {
        for (job, body) in jobs(&text) {
            let Some(first) = body.find("pytest") else {
                continue;
            };
            let line = body[first..].lines().next().unwrap_or("");
            let before = &body[..first];
            let line_start = before.rfind('\n').map_or(0, |n| n + 1);
            let full = format!("{}{}", &before[line_start..], line);
            assert!(
                full.contains("install"),
                "{file}/{job}: pytest is used before it is installed"
            );
        }
    }
}

#[test]
fn java_jobs_have_setup_java() {
    for (file, text) in workflows() {
        for (job, body) in jobs(&text) {
            let uses_java = body.lines().any(|l| {
                let l = l.trim_start();
                !l.starts_with('#')
                    && (l.contains("javac ") || l.contains("java --") || l.contains("mvn "))
            });
            if !uses_java {
                continue;
            }
            let setup = body.find("actions/setup-java@");
            let first = body
                .find("javac ")
                .or_else(|| body.find("mvn "))
                .or_else(|| body.find("java --"))
                .unwrap();
            assert!(
                setup.is_some_and(|s| s < first),
                "{file}/{job}: no setup-java before Java"
            );
            assert!(
                !body.contains("JAVA_HOME_"),
                "{file}/{job}: a runner Java name is used"
            );
        }
    }
}
