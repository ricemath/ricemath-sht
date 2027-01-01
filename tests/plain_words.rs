//! Checks for the plain text on function pages.

use std::process::Command;

/// The crate package omits the website pages and repository tools.
#[cfg(test)]
fn repository_tests_enabled() -> bool {
    std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("0")
}

/// Given the function pages, the check accepts them and tests its fault cases.
#[test]
fn plain_words_checker_accepts_pages_and_rejects_fault_cases() {
    if !repository_tests_enabled() {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("check_plain_words: ok,"));
}

/// Given the three new texts, each has a distinct short paragraph and the gate runs the check.
#[test]
fn plain_words_part_one_has_three_short_distinct_texts_and_a_gate_step() {
    if !repository_tests_enabled() {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md")).unwrap();
    let mut sections = page.split("\n### ");
    assert!(
        sections
            .next()
            .unwrap()
            .starts_with("# In plain words, part 1\n")
    );
    let mut texts = Vec::new();
    for name in ["new", "decouple_work_len", "apodised_cap_work_len"] {
        let section = sections.next().unwrap();
        let (heading, paragraph) = section.split_once("\n\n**In plain words:** ").unwrap();
        assert_eq!(heading, name);
        let text = paragraph.trim();
        assert!(!text.contains("\n\n"));
        assert!((1..=45).contains(&text.split_whitespace().count()));
        assert!((2..=3).contains(&text.matches('.').count()));
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "]
                .iter()
                .any(|verb| text.starts_with(verb))
        );
        assert!(text.contains(". Use it when "));
        assert!(
            text.chars()
                .all(|c| c.is_alphabetic() || " ,.-\n".contains(c))
        );
        assert!(!text.to_lowercase().contains("compliant"));
        assert!(!texts.contains(&text));
        texts.push(text);
    }
    assert!(sections.next().is_none());
    let gate = std::fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh")).unwrap();
    assert!(
        gate.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
}
