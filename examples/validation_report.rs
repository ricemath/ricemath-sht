//! The validation report: replays every fixture row through the crate for `f64` and `f32` and
//! writes the worst error of each fixture function as a JSON list.
//!
//! Run: `cargo run --example validation_report -- docs/validation-report.json`. With no argument
//! the list goes to standard output. The error of one value is
//! `abs(result - expected) / (eps * scale)`, with `eps` of the type. The `scale` is the column
//! `scale` of the row. A row with no `scale` (the `polar` rows) uses `1 + abs(expected)`, the rule
//! of `tests/polar.rs`. A result of kind `exact` has the error 0, and one difference is an error
//! of the program. No fixture function has that kind now.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "the fixture reader of the tests is used as it is, and a bad fixture file must stop the program"
)]
mod common;

use core::fmt::Debug;
use core::str::FromStr;
use ricemath_sht::{
    Complex, ComplexVariance, Float, Rings, VectorBuffers, apodised_cap_spectrum,
    apodised_cap_work_len, clebsch_gordan, coefficient_index, decouple, decouple_work_len,
    equal_area_rings, gaunt, gauss_legendre_rings, gaussian_smooth, gradient_field, laplacian,
    legendre_column, legendre_value, mask_coupling, polar, power_spectrum, ring_weights, rotate,
    spin_coefficient_index, spin_scratch_len, spin_synthesis, spin_value, synthesis_at,
    vector_synthesis, vector_work_len, wigner_3j, wigner_3j_all, wigner_d,
};
use std::io::Write;

type Outcome = Result<f64, String>;

fn bad<E: Debug>(e: E) -> String {
    format!("{e:?}")
}

fn arg(r: &common::Row, i: usize) -> Result<&str, String> {
    r.args
        .get(i)
        .copied()
        .ok_or_else(|| format!("missing argument {i}"))
}

fn num<N: FromStr<Err: Debug>>(r: &common::Row, i: usize) -> Result<N, String> {
    arg(r, i)?.parse().map_err(bad)
}

fn real<T: Float>(r: &common::Row, i: usize) -> Result<T, String> {
    Ok(T::from_f64(num::<f64>(r, i)?))
}

fn scale_of(r: &common::Row) -> Result<f64, String> {
    if r.scale.is_empty() {
        Ok(1.0)
    } else {
        r.scale.parse().map_err(bad)
    }
}

/// The largest error of `got` against the list `want`, in units of `eps * scale`.
fn worst_of<T: Float>(got: &[f64], want: &[f64], scale: f64) -> Outcome {
    if got.len() != want.len() {
        return Err(format!("{} values, {} expected", got.len(), want.len()));
    }
    let unit = T::EPSILON.to_f64() * scale;
    let mut worst = 0.0_f64;
    for (g, w) in got.iter().zip(want) {
        let e = (g - w).abs() / unit;
        if e.is_nan() {
            return Err(format!("{g} is not a number"));
        }
        worst = worst.max(e);
    }
    Ok(worst)
}

fn floats<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}

fn pairs<T: Float>(text: &str) -> Vec<Complex<T>> {
    let flat: Vec<f64> = common::list(text);
    flat.chunks_exact(2)
        .map(|v| {
            let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
            Complex::new(T::from_f64(at(0)), T::from_f64(at(1)))
        })
        .collect()
}

fn gauss<T: Float>(r: &common::Row) -> Outcome {
    let n: usize = num(r, 0)?;
    let (mut z, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    gauss_legendre_rings(&mut z, &mut w).map_err(bad)?;
    let got: Vec<T> = z.into_iter().chain(w).collect();
    worst_of::<T>(&floats(&got), &common::list(r.value), scale_of(r)?)
}

fn legendre_col<T: Float>(r: &common::Row) -> Outcome {
    let (m, top): (usize, usize) = (num(r, 0)?, num(r, 1)?);
    let x: T = real(r, 2)?;
    let mut out = vec![T::ZERO; top + 1 - m];
    legendre_column(m, x, &mut out).map_err(bad)?;
    worst_of::<T>(&floats(&out), &common::list(r.value), scale_of(r)?)
}

fn legendre_val<T: Float>(r: &common::Row) -> Outcome {
    let (m, degree): (usize, usize) = (num(r, 0)?, num(r, 1)?);
    let got = legendre_value(m, degree, real::<T>(r, 2)?).map_err(bad)?;
    worst_of::<T>(
        &[got.to_f64()],
        &[r.value.parse().map_err(bad)?],
        scale_of(r)?,
    )
}

fn weights<T: Float>(r: &common::Row) -> Outcome {
    let n: usize = num(r, 1)?;
    let rings = match arg(r, 0)? {
        "clenshaw_curtis" => Rings::ClenshawCurtis(n),
        "fejer" => Rings::Fejer(n),
        "driscoll_healy" => Rings::DriscollHealy(n),
        other => return Err(format!("unknown ring family {other}")),
    };
    let (mut z, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    ring_weights(rings, &mut z, &mut w).map_err(bad)?;
    worst_of::<T>(&floats(&w), &common::list(r.value), scale_of(r)?)
}

fn wigner_d_row<T: Float>(r: &common::Row) -> Outcome {
    let l: usize = num(r, 0)?;
    let mut out = vec![T::ZERO; (2 * l + 1).pow(2)];
    wigner_d(l, real::<T>(r, 1)?, &mut out).map_err(bad)?;
    worst_of::<T>(&floats(&out), &common::list(r.value), scale_of(r)?)
}

fn rotate_row<T: Float>(r: &common::Row) -> Outcome {
    let top: usize = num(r, 0)?;
    let mut a = pairs::<T>(arg(r, 4)?);
    let mut scratch = vec![T::ZERO; (2 * top + 1).pow(2) + 2 * (top + 1)];
    let angles = (real::<T>(r, 1)?, real::<T>(r, 2)?, real::<T>(r, 3)?);
    rotate(&mut a, top, angles.0, angles.1, angles.2, &mut scratch).map_err(bad)?;
    let got: Vec<f64> = a
        .iter()
        .flat_map(|v| [v.re.to_f64(), v.im.to_f64()])
        .collect();
    worst_of::<T>(&got, &common::list(r.value), scale_of(r)?)
}

fn spectrum_row<T: Float>(r: &common::Row) -> Outcome {
    let top: usize = num(r, 0)?;
    let a = pairs::<T>(arg(r, 1)?);
    let mut out = vec![T::ZERO; top + 1];
    power_spectrum(&a, top, &mut out).map_err(bad)?;
    worst_of::<T>(&floats(&out), &common::list(r.value), scale_of(r)?)
}

fn spin_row<T: Float>(r: &common::Row) -> Outcome {
    let (spin, m): (i32, i32) = (num(r, 0)?, num(r, 1)?);
    let degree: usize = num(r, 2)?;
    let got = spin_value(spin, m, degree, real::<T>(r, 3)?).map_err(bad)?;
    worst_of::<T>(
        &[got.to_f64()],
        &[r.value.parse().map_err(bad)?],
        scale_of(r)?,
    )
}

fn equal_area_row<T: Float>(r: &common::Row) -> Outcome {
    let n: usize = num(r, 0)?;
    let mut out = vec![T::ZERO; 3 * (4 * n - 1)];
    equal_area_rings(n, &mut out).map_err(bad)?;
    worst_of::<T>(&floats(&out), &common::list(r.value), scale_of(r)?)
}

fn synthesis_row<T: Float>(r: &common::Row) -> Outcome {
    let top: usize = num(r, 0)?;
    let a = pairs::<T>(arg(r, 3)?);
    let got = synthesis_at(&a, top, real::<T>(r, 1)?, real::<T>(r, 2)?).map_err(bad)?;
    worst_of::<T>(
        &[got.to_f64()],
        &[r.value.parse().map_err(bad)?],
        scale_of(r)?,
    )
}

fn polar_row<T: Float>(r: &common::Row) -> Outcome {
    let v: Vec<T> = (0..5).map(|i| real::<T>(r, i)).collect::<Result<_, _>>()?;
    let at = |i: usize| v.get(i).copied().unwrap_or(T::ZERO);
    let variance = ComplexVariance {
        re: at(2),
        im: at(3),
        covariance: at(4),
    };
    let p = polar(Complex::new(at(0), at(1)), variance).map_err(bad)?;
    let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev].map(Float::to_f64);
    let want: Vec<f64> = common::list(r.value);
    let mut worst = 0.0_f64;
    for (g, e) in got.iter().zip(&want) {
        worst = worst.max(worst_of::<T>(&[*g], &[*e], 1.0 + e.abs())?);
    }
    Ok(worst)
}

fn unit<T: Float>(top: usize, l: usize, m: usize) -> Result<Vec<Complex<T>>, String> {
    let mut a = vec![Complex::new(T::ZERO, T::ZERO); (top + 1) * (top + 2) / 2];
    let i = coefficient_index(top, l, m).map_err(bad)?;
    *a.get_mut(i).ok_or("index")? = Complex::new(T::ONE, T::ZERO);
    Ok(a)
}

fn vector_row<T: Float>(r: &common::Row, curl: bool) -> Outcome {
    let (l, m, n): (usize, usize, usize) = (num(r, 0)?, num(r, 1)?, num(r, 2)?);
    let radius: T = real(r, 3)?;
    let pixels = 12 * n * n;
    let (mut north, mut east) = (vec![T::ZERO; pixels], vec![T::ZERO; pixels]);
    let mut work = vec![Complex::new(T::ZERO, T::ZERO); vector_work_len(l, n)];
    let mut scratch = vec![T::ZERO; spin_scratch_len(l)];
    let a = unit::<T>(l, l, m)?;
    let buffers = VectorBuffers::new(&mut work, &mut scratch);
    if curl {
        let none = vec![Complex::new(T::ZERO, T::ZERO); a.len()];
        vector_synthesis(&none, &a, l, radius, n, &mut north, &mut east, buffers).map_err(bad)?;
    } else {
        gradient_field(&a, l, radius, n, &mut north, &mut east, buffers).map_err(bad)?;
    }
    let got: Vec<T> = north.into_iter().chain(east).collect();
    worst_of::<T>(&floats(&got), &common::list(r.value), scale_of(r)?)
}

fn gradient_row<T: Float>(r: &common::Row) -> Outcome {
    vector_row::<T>(r, false)
}

fn curl_row<T: Float>(r: &common::Row) -> Outcome {
    vector_row::<T>(r, true)
}

fn smooth_row<T: Float>(r: &common::Row) -> Outcome {
    let l: usize = num(r, 0)?;
    let mut a = unit::<T>(l, l, 0)?;
    gaussian_smooth(&mut a, l, real::<T>(r, 1)?, real::<T>(r, 2)?).map_err(bad)?;
    let i = coefficient_index(l, l, 0).map_err(bad)?;
    let got = a.get(i).ok_or("index")?.re.to_f64();
    worst_of::<T>(&[got], &[r.value.parse().map_err(bad)?], scale_of(r)?)
}

fn laplacian_row<T: Float>(r: &common::Row) -> Outcome {
    let (l, m): (usize, usize) = (num(r, 0)?, num(r, 1)?);
    let mut a = unit::<T>(l, l, m)?;
    laplacian(&mut a, l, real::<T>(r, 3)?).map_err(bad)?;
    let mut full = vec![Complex::new(T::ZERO, T::ZERO); (l + 1) * (l + 1)];
    for deg in 0..=l {
        for order in 0..=deg {
            let v = *a
                .get(coefficient_index(l, deg, order).map_err(bad)?)
                .ok_or("index")?;
            let o = i32::try_from(order).map_err(bad)?;
            let s = if order % 2 == 0 { T::ONE } else { -T::ONE };
            let plus = spin_coefficient_index(l, deg, o).map_err(bad)?;
            let minus = spin_coefficient_index(l, deg, -o).map_err(bad)?;
            *full.get_mut(plus).ok_or("index")? = v;
            *full.get_mut(minus).ok_or("index")? = Complex::new(s * v.re, -(s * v.im));
        }
    }
    let n = 2;
    let mut map = vec![Complex::new(T::ZERO, T::ZERO); 12 * n * n];
    let mut scratch = vec![T::ZERO; spin_scratch_len(l)];
    spin_synthesis(0, &full, l, n, &mut map, &mut scratch).map_err(bad)?;
    let got: Vec<f64> = map.iter().map(|v| v.re.to_f64()).collect();
    worst_of::<T>(&got, &common::list(r.value), scale_of(r)?)
}

fn ints<const N: usize>(r: &common::Row) -> Result<[isize; N], String> {
    let mut out = [0_isize; N];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = num(r, i)?;
    }
    Ok(out)
}

fn deg(v: isize) -> Result<usize, String> {
    usize::try_from(v).map_err(bad)
}

fn exact_row<T: Float>(r: &common::Row) -> Outcome {
    let a = ints::<6>(r)?;
    let got = wigner_3j::<T>(deg(a[0])?, deg(a[1])?, deg(a[2])?, a[3], a[4], a[5]).map_err(bad)?;
    let sign = if r.value.starts_with('-') { -1.0 } else { 1.0 };
    let (n, d) = r
        .value
        .get(1..)
        .and_then(|t| t.split_once('/'))
        .ok_or("value")?;
    let want = sign * (n.parse::<f64>().map_err(bad)? / d.parse::<f64>().map_err(bad)?).sqrt();
    worst_of::<T>(&[got.to_f64()], &[want], scale_of(r)?)
}

fn big_row<T: Float>(r: &common::Row) -> Outcome {
    let a = ints::<6>(r)?;
    let got = wigner_3j::<T>(deg(a[0])?, deg(a[1])?, deg(a[2])?, a[3], a[4], a[5]).map_err(bad)?;
    worst_of::<T>(
        &[got.to_f64()],
        &[r.value.parse().map_err(bad)?],
        scale_of(r)?,
    )
}

fn family_row<T: Float>(r: &common::Row) -> Outcome {
    let a = ints::<4>(r)?;
    let want: Vec<f64> = common::list(r.value);
    let mut out = vec![T::ZERO; want.len()];
    wigner_3j_all(deg(a[0])?, deg(a[1])?, a[2], a[3], &mut out).map_err(bad)?;
    worst_of::<T>(&floats(&out), &want, scale_of(r)?)
}

fn cg_row<T: Float>(r: &common::Row) -> Outcome {
    let a = ints::<6>(r)?;
    let got =
        clebsch_gordan::<T>(deg(a[0])?, a[1], deg(a[2])?, a[3], deg(a[4])?, a[5]).map_err(bad)?;
    worst_of::<T>(
        &[got.to_f64()],
        &[r.value.parse().map_err(bad)?],
        scale_of(r)?,
    )
}

fn gaunt_row<T: Float>(r: &common::Row) -> Outcome {
    let a = ints::<6>(r)?;
    let got = gaunt::<T>(deg(a[0])?, deg(a[1])?, deg(a[2])?, a[3], a[4], a[5]).map_err(bad)?;
    worst_of::<T>(
        &[got.to_f64()],
        &[r.value.parse().map_err(bad)?],
        scale_of(r)?,
    )
}

fn cap_spectrum_row<T: Float>(r: &common::Row) -> Outcome {
    let top: usize = num(r, 2)?;
    let mut work = vec![0.0; apodised_cap_work_len(top)];
    let mut out = vec![T::ZERO; top + 1];
    apodised_cap_spectrum(real::<T>(r, 0)?, real::<T>(r, 1)?, top, &mut work, &mut out)
        .map_err(bad)?;
    worst_of::<T>(&floats(&out), &common::list(r.value), scale_of(r)?)
}

fn coupling_row<T: Float>(r: &common::Row) -> Outcome {
    let top: usize = num(r, 0)?;
    let w: Vec<T> = common::list::<f64>(arg(r, 1)?)
        .into_iter()
        .map(T::from_f64)
        .collect();
    let mut out = vec![T::ZERO; (top + 1) * (top + 1)];
    mask_coupling(&w, top, &mut out).map_err(bad)?;
    worst_of::<T>(&floats(&out), &common::list(r.value), scale_of(r)?)
}

fn decouple_row<T: Float>(r: &common::Row) -> Outcome {
    let n: usize = num(r, 0)?;
    let k: Vec<T> = common::list::<f64>(arg(r, 1)?)
        .into_iter()
        .map(T::from_f64)
        .collect();
    let c: Vec<T> = common::list::<f64>(arg(r, 2)?)
        .into_iter()
        .map(T::from_f64)
        .collect();
    let mut work = vec![0.0; decouple_work_len(n)];
    let mut out = vec![T::ZERO; n];
    decouple(&k, n, &c, &mut work, &mut out).map_err(bad)?;
    worst_of::<T>(&floats(&out), &common::list(r.value), scale_of(r)?)
}

/// One record of the report for one fixture function and one type.
fn record(name: &str, ty: &str, row: fn(&common::Row) -> Outcome) -> Result<String, String> {
    let rows = common::rows(match name {
        "apodised_cap_spectrum" => "mask_w",
        "mask_coupling" => "mask_m",
        "decouple" => "mask_solve",
        other => other,
    });
    let (mut errors, mut worst) = (0_usize, 0.0_f64);
    for r in &rows {
        if r.error.is_empty() {
            worst = worst.max(row(r).map_err(|e| format!("{name} {ty} {:?}: {e}", r.args))?);
        } else {
            errors += 1;
        }
    }
    Ok(format!(
        "  {{\"name\":\"{name}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{errors},\"worst\":{worst:.3e}}}",
        rows.len()
    ))
}

fn both(
    name: &str,
    f64_row: fn(&common::Row) -> Outcome,
    f32_row: fn(&common::Row) -> Outcome,
) -> Result<Vec<String>, String> {
    Ok(vec![
        record(name, "f64", f64_row)?,
        record(name, "f32", f32_row)?,
    ])
}

fn main() -> Result<(), String> {
    let mut lines: Vec<String> = Vec::new();
    macro_rules! add {
        ($name:expr, $f:ident) => {
            lines.extend(both($name, $f::<f64>, $f::<f32>)?)
        };
    }
    add!("equal_area_rings", equal_area_row);
    add!("gauss_legendre_rings", gauss);
    add!("legendre_column", legendre_col);
    add!("legendre_value", legendre_val);
    add!("polar", polar_row);
    add!("power_spectrum", spectrum_row);
    add!("ring_weights", weights);
    add!("rotate", rotate_row);
    add!("spin_value", spin_row);
    add!("synthesis_at", synthesis_row);
    add!("wigner_d", wigner_d_row);
    add!("laplacian_scalar", laplacian_row);
    add!("smooth_factor", smooth_row);
    add!("vector_curl", curl_row);
    add!("vector_gradient", gradient_row);
    add!("cg", cg_row);
    add!("gaunt", gaunt_row);
    add!("w3j_all", family_row);
    add!("w3j_big", big_row);
    add!("w3j_exact", exact_row);
    add!("apodised_cap_spectrum", cap_spectrum_row);
    add!("mask_coupling", coupling_row);
    add!("decouple", decouple_row);
    let text = format!("[\n{}\n]\n", lines.join(",\n"));
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(path, text).map_err(bad),
        None => std::io::stdout().write_all(text.as_bytes()).map_err(bad),
    }
}
