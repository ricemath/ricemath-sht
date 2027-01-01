//! The reader of the fixtures.

use core::fmt::Debug;
use core::str::FromStr;

/// One row of `tests/fixtures/values.tsv`.
#[derive(Debug)]
pub(crate) struct Row {
    /// The arguments.
    pub(crate) args: Vec<&'static str>,
    /// Empty, or the kind of the error.
    pub(crate) error: &'static str,
    /// The expected value.
    pub(crate) value: &'static str,
    /// The size for an error limit, or empty.
    pub(crate) scale: &'static str,
}

/// The rows of one function.
pub(crate) fn rows(function: &str) -> Result<Vec<Row>, String> {
    let files = [
        include_str!("../../tests/fixtures/values.tsv"),
        include_str!("../../tests/fixtures/vector.tsv"),
        include_str!("../../tests/fixtures/wigner.tsv"),
        include_str!("../../tests/fixtures/masked.tsv"),
    ];
    let found: Vec<Row> = files
        .iter()
        .flat_map(|text| text.lines().skip(2))
        .filter(|line| line.split('\t').next() == Some(function))
        .map(|line| {
            let mut columns = line.split('\t').skip(1);
            let mut next = || {
                columns
                    .next()
                    .ok_or_else(|| format!("incomplete row for {function}"))
            };
            Ok(Row {
                args: next()?.split(';').collect(),
                error: next()?,
                value: next()?,
                scale: next()?,
            })
        })
        .collect::<Result<_, String>>()?;
    if found.is_empty() {
        return Err(format!("no fixture rows for {function}"));
    }
    let whole = |r: &Row| !r.args.is_empty() && (r.error.is_empty() || r.value.is_empty());
    if !found.iter().all(|r| whole(r) && !r.scale.contains(';')) {
        return Err(format!("invalid fixture rows for {function}"));
    }
    Ok(found)
}

/// The items of a list with commas.
pub(crate) fn list<T: FromStr<Err: Debug>>(text: &str) -> Result<Vec<T>, String> {
    let items = text.split(',').filter(|t| !t.is_empty());
    items
        .map(|t| t.parse().map_err(|e| format!("{e:?}")))
        .collect()
}
