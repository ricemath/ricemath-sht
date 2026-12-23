//! The fixture results program: row count, line format, exceptions and repeatability.

#[cfg(test)]
#[path = "../examples/fixture_results.rs"]
mod program;

#[cfg(test)]
fn output() -> String {
    let mut bytes = Vec::new();
    let count = program::render(&mut bytes).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.ends_with(&format!("END\t{count}\n")));
    text
}

#[test]
fn every_fixture_row_has_one_line_or_a_listed_exception() {
    let text = output();
    let rows = program::FIXTURES.lines().skip(2).count();
    let lines = text.lines().filter(|l| l.starts_with("R\t")).count();
    assert_eq!(lines + program::EXCEPTIONS.len(), rows);
    assert!(program::EXCEPTIONS.is_empty());
    assert_eq!(text.lines().last(), Some(format!("END\t{lines}").as_str()));
}

#[test]
fn each_line_has_eight_fields() {
    for line in output().lines().filter(|l| l.starts_with("R\t")) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 8, "{line}");
        assert!(matches!(fields[1], "f64" | "f32" | "text"));
        assert!(fields[3].contains(':'));
        assert_eq!(fields[6], "0");
        assert_eq!(fields[7], "-");
    }
}

#[test]
fn two_runs_give_equal_text() {
    assert_eq!(output(), output());
}

#[test]
fn the_main_function_succeeds() {
    assert_eq!(program::main(), std::process::ExitCode::SUCCESS);
}
