//! Prints the fixture results of the Rust core, one line for each fixture row.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-sht-wasm --example fixture_results`
//!
//! Format. Fields are separated by tabs. Each result line has eight fields:
//!
//! 1. `R`.
//! 2. The type: `f64`, `f32`, or `text` for a function with text or integers only.
//!    This program runs every row in `f64`.
//! 3. The function number: the position of the function name in the sorted list of the function
//!    names of `tests/fixtures/values.tsv`, from 0.
//! 4. The function name, a `:`, and the fixture case. A row has no case name, so the case is the
//!    line number of the row in the fixture file (from 1).
//! 5. The arguments, a list separated by commas.
//! 6. The results, a list separated by commas. An empty list is `-`.
//! 7. The status: the number of the C status code. 0 is success.
//! 8. The detail field: the name of the detail field that the C function sets (`argument`), or
//!    `-` when it sets none.
//!
//! In a list, a floating-point number is its bits as 16 (f64) or 8 (f32) hexadecimal digits. An
//! integer is `i` and its decimal digits. A text is `t` and its UTF-8 bytes as hexadecimal
//! digits. A complex number is two numbers. A slice argument is `n` and its length, then its
//! elements. The last line is `END`, a tab, and the number of `R` lines.
//!
//! The program checks each result against the fixture value, with the limit of the Rust test of
//! that function. It ends with a failure status when one result does not agree.

use core::fmt::Write as _;
use ricemath_sht::{
    Complex, ComplexVariance, Error, Rings, equal_area_rings, gauss_legendre_rings,
    legendre_column, legendre_value, polar, power_spectrum, ring_weights, rotate, spin_value,
    synthesis_at, wigner_d,
};
use std::io::Write;
use std::process::ExitCode;

/// The fixture file.
pub(crate) const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// Fixture rows that no public Rust function can run: exact function name and the reason.
/// The list is empty: every function of the fixture file has a public Rust function.
pub(crate) const EXCEPTIONS: &[(&str, &str)] = &[];

/// One value of an argument list.
enum Item {
    /// An integer, as decimal digits.
    Int(String),
    /// A text.
    Text(String),
    /// A floating-point number.
    Float(f64),
    /// The length of a slice.
    Len(usize),
}

fn int(value: &impl ToString) -> Item {
    Item::Int(value.to_string())
}

fn encode(items: &[Item]) -> String {
    if items.is_empty() {
        return "-".to_owned();
    }
    let parts: Vec<String> = items
        .iter()
        .map(|item| match item {
            Item::Int(v) => format!("i{v}"),
            Item::Text(t) => {
                let hex: String = t.bytes().fold(String::new(), |mut h, b| {
                    let _ = write!(h, "{b:02x}");
                    h
                });
                format!("t{hex}")
            }
            Item::Float(v) => format!("{:016x}", v.to_bits()),
            Item::Len(n) => format!("n{n}"),
        })
        .collect();
    parts.join(",")
}

/// The C status number and detail name of an error (see `capi/src/lib.rs`).
fn status(error: Error) -> (i32, &'static str) {
    match error {
        Error::InvalidInput { name, .. } => (1, name),
        Error::Length { name, .. } => (2, name),
        Error::Overflow { function } => (3, function),
        _ => (5, ""),
    }
}

/// The values of a list with commas.
fn floats(text: &str) -> Result<Vec<f64>, String> {
    let items = text.split(',').filter(|t| !t.is_empty());
    items
        .map(|t| t.parse::<f64>().map_err(|e| format!("{t}: {e}")))
        .collect()
}

fn parse<T: core::str::FromStr>(text: Option<&&str>) -> Result<T, String> {
    let text = text.ok_or("missing argument")?;
    text.parse().map_err(|_| format!("bad number {text}"))
}

fn slice(values: &[f64]) -> Vec<Item> {
    let mut items = vec![Item::Len(values.len())];
    items.extend(values.iter().map(|v| Item::Float(*v)));
    items
}

fn complexes(flat: &[f64]) -> Vec<Complex<f64>> {
    let (pairs, _) = flat.as_chunks::<2>();
    pairs
        .iter()
        .map(|[re, im]| Complex::new(*re, *im))
        .collect()
}

/// How a result is compared with the fixture value.
enum Limit {
    /// `|got - want| < factor * epsilon * scale`, or `<=` when not `strict`.
    Scaled { factor: f64, strict: bool },
    /// `|got - want| <= factor * epsilon` (no scale).
    Plain(f64),
    /// `|got - want| <= 1e-14 * (1 + |want|)`.
    Relative,
}

/// The arguments, the outcome and the limit of one call.
struct Call {
    args: Vec<Item>,
    outcome: Result<Vec<f64>, Error>,
    limit: Limit,
}

fn run(name: &str, a: &[&str]) -> Result<Call, String> {
    let at = |i: usize| a.get(i);
    let need = |i: usize| a.get(i).copied().ok_or("missing argument");
    let scaled = |factor: f64, strict: bool| Limit::Scaled { factor, strict };
    let call = match name {
        "gauss_legendre_rings" => {
            let n: usize = parse(at(0))?;
            let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
            let outcome = gauss_legendre_rings(&mut z, &mut w).map(|()| [z, w].concat());
            Call {
                args: vec![int(&n)],
                outcome,
                limit: Limit::Plain(8.0),
            }
        }
        "legendre_column" => {
            let (m, top): (usize, usize) = (parse(at(0))?, parse(at(1))?);
            let x: f64 = parse(at(2))?;
            let mut out = vec![0.0_f64; (top + 1).saturating_sub(m)];
            let outcome = legendre_column(m, x, &mut out).map(|()| out);
            let args = vec![int(&m), int(&top), Item::Float(x)];
            Call {
                args,
                outcome,
                limit: scaled(32768.0, false),
            }
        }
        "legendre_value" => {
            let (m, degree): (usize, usize) = (parse(at(0))?, parse(at(1))?);
            let x: f64 = parse(at(2))?;
            let outcome = legendre_value(m, degree, x).map(|v| vec![v]);
            let args = vec![int(&m), int(&degree), Item::Float(x)];
            Call {
                args,
                outcome,
                limit: scaled(32768.0, false),
            }
        }
        "ring_weights" => {
            let kind = need(0)?;
            let n: usize = parse(at(1))?;
            let rings = match kind {
                "clenshaw_curtis" => Rings::ClenshawCurtis(n),
                "fejer" => Rings::Fejer(n),
                "driscoll_healy" => Rings::DriscollHealy(n),
                other => return Err(format!("unknown ring kind {other}")),
            };
            let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
            let outcome = ring_weights(rings, &mut z, &mut w).map(|()| w);
            let args = vec![Item::Text(kind.to_owned()), int(&n)];
            Call {
                args,
                outcome,
                limit: scaled(64.0, true),
            }
        }
        _ => return run_transform(name, a),
    };
    Ok(call)
}

fn run_transform(name: &str, a: &[&str]) -> Result<Call, String> {
    let at = |i: usize| a.get(i);
    let need = |i: usize| a.get(i).copied().ok_or("missing argument");
    let scaled = |factor: f64, strict: bool| Limit::Scaled { factor, strict };
    let call = match name {
        "synthesis_at" => {
            let top: usize = parse(at(0))?;
            let (phi, x): (f64, f64) = (parse(at(1))?, parse(at(2))?);
            let flat = floats(need(3)?)?;
            let outcome = synthesis_at(&complexes(&flat), top, phi, x).map(|v| vec![v]);
            let mut args = vec![int(&top), Item::Float(phi), Item::Float(x)];
            args.extend(slice(&flat));
            Call {
                args,
                outcome,
                limit: scaled(256.0, true),
            }
        }
        "power_spectrum" => {
            let top: usize = parse(at(0))?;
            let flat = floats(need(1)?)?;
            let mut out = vec![0.0_f64; top + 1];
            let outcome = power_spectrum(&complexes(&flat), top, &mut out).map(|()| out);
            let mut args = vec![int(&top)];
            args.extend(slice(&flat));
            Call {
                args,
                outcome,
                limit: scaled(256.0, true),
            }
        }
        "rotate" => {
            let top: usize = parse(at(0))?;
            let angles: [f64; 3] = [parse(at(1))?, parse(at(2))?, parse(at(3))?];
            let flat = floats(need(4)?)?;
            let mut coefficients = complexes(&flat);
            let mut scratch = vec![0.0_f64; (2 * top + 1).pow(2) + 2 * (top + 1)];
            let [alpha, beta, gamma] = angles;
            let outcome = rotate(&mut coefficients, top, alpha, beta, gamma, &mut scratch)
                .map(|()| coefficients.iter().flat_map(|v| [v.re, v.im]).collect());
            let mut args = vec![int(&top)];
            args.extend(angles.map(Item::Float));
            args.extend(slice(&flat));
            Call {
                args,
                outcome,
                limit: scaled(256.0, true),
            }
        }
        _ => return run_other(name, a),
    };
    Ok(call)
}

fn run_other(name: &str, a: &[&str]) -> Result<Call, String> {
    let at = |i: usize| a.get(i);
    let scaled = |factor: f64, strict: bool| Limit::Scaled { factor, strict };
    let call = match name {
        "wigner_d" => {
            let l: usize = parse(at(0))?;
            let beta: f64 = parse(at(1))?;
            let mut out = vec![0.0_f64; (2 * l + 1).pow(2)];
            let outcome = wigner_d(l, beta, &mut out).map(|()| out);
            Call {
                args: vec![int(&l), Item::Float(beta)],
                outcome,
                limit: scaled(128.0, true),
            }
        }
        "spin_value" => {
            let (spin, m): (i32, i32) = (parse(at(0))?, parse(at(1))?);
            let degree: usize = parse(at(2))?;
            let theta: f64 = parse(at(3))?;
            let outcome = spin_value(spin, m, degree, theta).map(|v| vec![v]);
            let args = vec![int(&spin), int(&m), int(&degree), Item::Float(theta)];
            Call {
                args,
                outcome,
                limit: scaled(128.0, true),
            }
        }
        "equal_area_rings" => {
            let n: usize = parse(at(0))?;
            let mut out = vec![0.0_f64; 3 * (4 * n).saturating_sub(1)];
            let outcome = equal_area_rings(n, &mut out).map(|()| out);
            Call {
                args: vec![int(&n)],
                outcome,
                limit: scaled(128.0, true),
            }
        }
        "polar" => {
            let v = a
                .iter()
                .map(|t| parse(Some(t)))
                .collect::<Result<Vec<f64>, _>>()?;
            let get = |i: usize| v.get(i).copied().unwrap_or(0.0);
            let variance = ComplexVariance {
                re: get(2),
                im: get(3),
                covariance: get(4),
            };
            let outcome = polar(Complex::new(get(0), get(1)), variance)
                .map(|p| vec![p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev]);
            let args = v.iter().map(|x| Item::Float(*x)).collect();
            Call {
                args,
                outcome,
                limit: Limit::Relative,
            }
        }
        other => return Err(format!("no public function for {other}")),
    };
    Ok(call)
}

/// Whether the results agree with the fixture value.
fn agrees(got: &[f64], want: &[f64], limit: &Limit, scale: f64) -> bool {
    got.len() >= want.len()
        && got.iter().zip(want).all(|(g, w)| {
            let d = (g - w).abs();
            match limit {
                Limit::Scaled { factor, strict } => {
                    let l = factor * f64::EPSILON * scale;
                    if *strict { d < l } else { d <= l }
                }
                Limit::Plain(factor) => d <= factor * f64::EPSILON,
                Limit::Relative => d <= 1e-14 * (1.0 + w.abs()),
            }
        })
}

/// The number of fixture rows, and the sorted function names.
fn function_names() -> Vec<&'static str> {
    let mut names: Vec<&str> = FIXTURES
        .lines()
        .skip(2)
        .filter_map(|l| l.split('\t').next())
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// Writes the result lines and the END line. Returns the number of `R` lines.
pub(crate) fn render(out: &mut impl Write) -> Result<usize, String> {
    let names = function_names();
    let mut count = 0_usize;
    let mut text = String::new();
    for (index, line) in FIXTURES.lines().enumerate().skip(2) {
        let cols: Vec<&str> = line.split('\t').collect();
        let name = *cols.first().ok_or("empty fixture row")?;
        if EXCEPTIONS.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let number = names
            .iter()
            .position(|n| *n == name)
            .ok_or("unknown function")?;
        let args: Vec<&str> = cols.get(1).ok_or("no args")?.split(';').collect();
        let call = run(name, &args)?;
        let want = floats(cols.get(3).copied().unwrap_or(""))?;
        let scale: f64 = cols.get(4).and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let (results, code, detail) = match &call.outcome {
            Ok(values) => {
                if !cols.get(2).is_some_and(|e| e.is_empty()) {
                    return Err(format!("line {}: the row expects an error", index + 1));
                }
                if !agrees(values, &want, &call.limit, scale) {
                    return Err(format!(
                        "line {}: {name} disagrees with the fixture",
                        index + 1
                    ));
                }
                let items: Vec<Item> = values.iter().map(|v| Item::Float(*v)).collect();
                (encode(&items), 0, "-")
            }
            Err(error) => {
                let (code, detail) = status(*error);
                (
                    "-".to_owned(),
                    code,
                    if detail.is_empty() { "-" } else { "argument" },
                )
            }
        };
        let _ = writeln!(
            text,
            "R\tf64\t{number}\t{name}:{}\t{}\t{results}\t{code}\t{detail}",
            index + 1,
            encode(&call.args)
        );
        count += 1;
    }
    let _ = writeln!(text, "END\t{count}");
    out.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(count)
}

pub(crate) fn main() -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    match render(&mut stdout) {
        Ok(_) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {message}");
            ExitCode::FAILURE
        }
    }
}
