//! Checks the opening paragraph of the functions page, which the website reads for the library description.
//! The first sentence must end within 160 characters, and the section must keep its two key facts.

#[cfg(test)]
fn read_page() -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md");
    std::fs::read_to_string(full).unwrap()
}

#[cfg(test)]
fn plain_words_paragraph(page: &str) -> String {
    let after = page.split("## In plain words").nth(1).unwrap();
    after
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap()
        .to_string()
}

#[cfg(test)]
fn first_sentence(paragraph: &str) -> &str {
    let end = paragraph.find(". ").map(|i| i + 1).unwrap_or(paragraph.len());
    &paragraph[..end]
}

#[test]
fn first_sentence_ends_before_character_160() {
    let paragraph = plain_words_paragraph(&read_page());
    let sentence = first_sentence(&paragraph);
    assert!(
        sentence.len() < 160,
        "first sentence has {} characters, it must end before character 160: {sentence}",
        sentence.len()
    );
}

#[test]
fn section_keeps_wave_pattern_round_trip() {
    let paragraph = plain_words_paragraph(&read_page());
    assert!(paragraph.contains("wave patterns"));
    assert!(paragraph.contains("back into a map"));
}
