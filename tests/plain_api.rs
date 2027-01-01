//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_sht::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

/// Numbers that are not round: the last bits have a meaning.
fn reals(n: usize, seed: u32) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let k = u32::try_from(i).unwrap() * 7 + seed;
            f64::from(k % 13 + 1) / 7.3 - 0.61 + f64::from(k % 5) / 17.0
        })
        .collect()
}

/// Spread of small positive numbers for standard deviations and weights.
fn small(n: usize) -> Vec<f64> {
    reals(n, 3).iter().map(|x| x.abs() / 9.0 + 0.013).collect()
}

fn complexes(n: usize, seed: u32) -> Vec<Complex<f64>> {
    let (re, im) = (reals(n, seed), reals(n, seed + 5));
    re.into_iter()
        .zip(im)
        .map(|(a, b)| Complex::new(a, b))
        .collect()
}

/// Coefficients of a real field: `m = 0` has no imaginary part.
fn field(top: usize) -> Vec<Complex<f64>> {
    field_seed(top, 1)
}

fn field_seed(top: usize, seed: u32) -> Vec<Complex<f64>> {
    let mut c = complexes((top + 1) * (top + 2) / 2, seed);
    for l in 0..=top {
        c[coefficient_index(top, l, 0).unwrap()].im = 0.0;
    }
    c
}

const GRID: Grid = Grid {
    rings: Rings::GaussLegendre(4),
    longitudes: 7,
};

fn grid_map() -> Vec<f64> {
    let mut map = vec![0.0; 28];
    let mut scratch = vec![0.0; GRID.scratch_len(3).unwrap()];
    synthesis(&field(3), 3, GRID, &mut map, &mut scratch).unwrap();
    map
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 5], |out| legendre_column(1, 0.3719, out));
        with(&[0.0; 4], |out| legendre_column(0, -0.8123, out));
        legendre_value::<f64>(3, 5, 0.4417);
        legendre_value::<f32>(2, 4, 0.4417);
        with(&[0.0; 5], |z| {
            let mut w = [0.0; 5];
            let r = gauss_legendre_rings(z, &mut w);
            (r, w)
        });
        with(&[0.0; 6], |z| {
            let mut w = [0.0; 6];
            let r = ring_weights(Rings::ClenshawCurtis(6), z, &mut w);
            (r, w)
        });
        with(&[0.0; 5], |z| {
            let mut w = [0.0; 5];
            let r = ring_weights(Rings::Fejer(5), z, &mut w);
            (r, w)
        });
        with(&[0.0; 5], |z| {
            let mut w = [0.0; 5];
            let r = ring_weights(Rings::DriscollHealy(5), z, &mut w);
            (r, w)
        });
        with(&[0.0; 5], |z| {
            let mut w = [0.0; 5];
            let r = ring_weights(Rings::GaussLegendre(5), z, &mut w);
            (r, w)
        });
        with(&[0.0; 25], |out| wigner_d(2, 0.9137, out));
        with(&[0.0; 9], |out| wigner_d(1, 2.7311, out));
        {
            let mut c = field(3);
            let r = rotate(&mut c, 3, 0.4113, 1.2917, -0.7331, &mut [0.0; 64]);
            (r, c)
        };
        {
            let mut c = field(3);
            let mut u = [ComplexVariance::ZERO; 10];
            let r = rotate_u(&mut c, &small(20), 3, 0.4113, 1.2917, -0.7331, &mut u, &mut [0.0; 64]);
            (r, c, u)
        };
        with(&[0.0; 4], |out| power_spectrum(&field(3), 3, out));
        {
            let (mut o, mut u, mut b) = ([0.0; 4], [0.0; 4], [0.0; 4]);
            let r = power_spectrum_u(&field(3), &small(20), 3, &mut o, &mut u, &mut b);
            (r, o, u, b)
        };
        with(&[0.0; 5], |out| spin_column(2, 1, 0.8317, out));
        spin_value::<f64>(2, 1, 4, 0.8317);
        spin_value::<f32>(-1, 2, 3, 1.2317);
        with(&[0.0; 9], |out| equal_area_rings(1, out));
        with(&[0.0; 21], |out| equal_area_rings(2, out));
        equal_area_pixels(3);
        spin_scratch_len(7);
        spin_coefficient_index(3, 2, -1);
        spin_coefficient_index(3, 3, 3);
        coefficient_index(5, 3, 2);
        // grid_scratch_len is the C name of Grid::scratch_len.
        Grid { rings: Rings::Fejer(8), longitudes: 9 }.scratch_len(3);
        polar(Complex::new(0.731_f64, -1.4219), ComplexVariance { re: 0.0121, im: 0.0173, covariance: 0.0031 });
        polar(Complex::new(0.731_f32, -1.4219), ComplexVariance { re: 0.0121, im: 0.0173, covariance: 0.0031 });
        Complex::new(0.3_f64, -0.7).re;
    }
    .to_vec()
}

fn synthesis_calls() -> Vec<(&'static str, String)> {
    pins! {
        synthesis_at(&field(3), 3, 0.7123, 0.3119);
        synthesis_at(&field(3).iter().map(|c| Complex::new(f32::from_f64(c.re), f32::from_f64(c.im))).collect::<Vec<_>>(), 3, 0.7123_f32, 0.3119_f32);
        grid_map();
        {
            let mut c = vec![Complex::new(0.0, 0.0); 10];
            let r = analysis(&grid_map(), GRID, 3, &mut c, &mut vec![0.0; GRID.scratch_len(3).unwrap()]);
            (r, c)
        };
        {
            let (mut m, mut u) = ([0.0; 28], [0.0; 28]);
            let r = synthesis_u(&field(3), &small(20), 3, GRID, &mut m, &mut u, &mut vec![0.0; GRID.scratch_len(3).unwrap()]);
            (r, m, u)
        };
        {
            let (mut c, mut v) = ([Complex::new(0.0, 0.0); 10], [ComplexVariance::ZERO; 10]);
            let r = analysis_u(&grid_map(), &small(28), GRID, 3, &mut c, &mut v, &mut vec![0.0; GRID.scratch_len(3).unwrap()]);
            (r, c, v)
        };
    }
    .to_vec()
}

fn spin_calls() -> Vec<(&'static str, String)> {
    let top = 2;
    let map = complexes(48, 2);
    let coef = complexes(9, 6);
    pins! {
        {
            let mut m = vec![Complex::new(0.0, 0.0); 48];
            let r = spin_synthesis(2, &coef, top, 2, &mut m, &mut [0.0; 20]);
            (r, m)
        };
        {
            let mut c = vec![Complex::new(0.0, 0.0); 9];
            let r = spin_analysis(2, &map, 2, top, &mut c, &mut [0.0; 20]);
            (r, c)
        };
        {
            let mut c = vec![Complex::new(0.0, 0.0); 9];
            let (mut r, mut d) = (vec![Complex::new(0.0, 0.0); 48], vec![Complex::new(0.0, 0.0); 9]);
            let b = RefineBuffers { residual: &mut r, delta: &mut d, scratch: &mut [0.0; 20] };
            let e = spin_analysis_refined(1, &map, 2, top, 2, &mut c, b);
            (e, c)
        };
        {
            let (mut m, mut v) = (vec![Complex::new(0.0, 0.0); 48], vec![ComplexVariance::ZERO; 48]);
            let r = spin_synthesis_u(1, &coef, &small(18), top, 2, &mut m, &mut v, &mut [0.0; 20]);
            (r, m, v)
        };
        {
            let (mut c, mut v) = (vec![Complex::new(0.0, 0.0); 9], vec![ComplexVariance::ZERO; 9]);
            let r = spin_analysis_u(1, &map, &small(96), 2, top, &mut c, &mut v, &mut [0.0; 20]);
            (r, c, v)
        };
    }
    .to_vec()
}

fn vector_calls() -> Vec<(&'static str, String)> {
    let top = 2;
    let (c, k) = (field(2), field_seed(2, 4));
    let wind_n = reals(48, 2);
    let wind_e = reals(48, 4);
    let buffers = |w: &mut Vec<Complex<f64>>, s: &mut Vec<f64>| {
        *w = vec![Complex::new(0.0, 0.0); vector_work_len(top, 2)];
        *s = vec![0.0; 30];
    };
    pins! {
        vector_work_len(3, 2);
        {
            let (mut w, mut s) = (vec![], vec![]);
            buffers(&mut w, &mut s);
            let (mut n, mut e) = ([0.0; 48], [0.0; 48]);
            let r = gradient_field(&c, top, 6.371, 2, &mut n, &mut e, VectorBuffers::new(&mut w, &mut s));
            (r, n, e)
        };
        {
            let (mut w, mut s) = (vec![], vec![]);
            buffers(&mut w, &mut s);
            let (mut n, mut e) = ([0.0; 48], [0.0; 48]);
            let r = vector_synthesis(&c, &k, top, 6.371, 2, &mut n, &mut e, VectorBuffers::new(&mut w, &mut s));
            (r, n, e)
        };
        {
            let (mut w, mut s) = (vec![], vec![]);
            buffers(&mut w, &mut s);
            let (mut g, mut u) = ([Complex::new(0.0, 0.0); 6], [Complex::new(0.0, 0.0); 6]);
            let r = vector_analysis(Wind::new(&wind_n, &wind_e), 2, top, 6.371, 2, &mut g, &mut u, VectorBuffers::new(&mut w, &mut s));
            (r, g, u)
        };
        {
            let (mut w, mut s) = (vec![], vec![]);
            buffers(&mut w, &mut s);
            let mut o = [Complex::new(0.0, 0.0); 6];
            let r = divergence(Wind::new(&wind_n, &wind_e), 2, top, 6.371, 2, &mut o, VectorBuffers::new(&mut w, &mut s));
            (r, o)
        };
        {
            let (mut w, mut s) = (vec![], vec![]);
            buffers(&mut w, &mut s);
            let mut o = [Complex::new(0.0, 0.0); 6];
            let r = vertical_curl(Wind::new(&wind_n, &wind_e), 2, top, 6.371, 2, &mut o, VectorBuffers::new(&mut w, &mut s));
            (r, o)
        };
        { let mut a = c.clone(); let r = laplacian(&mut a, top, 6.371); (r, a) };
        { let mut a = c.clone(); let r = inverse_laplacian(&mut a, top, 6.371); (r, a) };
        { let mut a = c.clone(); let r = gaussian_smooth(&mut a, top, 6.371, 0.2113); (r, a) };
        {
            let (mut a, mut u) = (c.clone(), [ComplexVariance::ZERO; 6]);
            let r = laplacian_u(&mut a, &small(12), top, 6.371, &mut u);
            (r, a, u)
        };
        {
            let (mut a, mut u) = (c.clone(), [ComplexVariance::ZERO; 6]);
            let r = inverse_laplacian_u(&mut a, &small(12), top, 6.371, &mut u);
            (r, a, u)
        };
        {
            let (mut a, mut u) = (c.clone(), [ComplexVariance::ZERO; 6]);
            let r = gaussian_smooth_u(&mut a, &small(12), top, 6.371, 0.2113, &mut u);
            (r, a, u)
        };
        Wind::new(&[1.5_f64], &[2.5]).north;
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    let w = reals(30, 1);
    let m = small(9);
    pins! {
        wigner_3j::<f64>(3, 4, 5, 1, -2, 1);
        wigner_3j::<f32>(3, 4, 5, 1, -2, 1);
        wigner_3j_range(3, 4, 1, -2);
        with(&[0.0; 7], |out| wigner_3j_all(3, 4, 1, -2, out));
        clebsch_gordan::<f64>(3, 1, 4, -2, 5, -1);
        clebsch_gordan::<f32>(2, 1, 3, 0, 4, 1);
        gaunt::<f64>(3, 4, 5, 1, -2, 1);
        gaunt::<f32>(2, 3, 3, 1, 0, -1);
        with(&[0.0; 9], |out| mask_coupling(&w.iter().map(|x| x.abs()).collect::<Vec<_>>(), 2, out));
        with(&[0.0; 4], |out| bin_matrix(&m, 2, &[0, 1, 3], out));
        with(&[0.0; 2], |out| bin_spectrum(&small(5), &[0, 2, 5], out));
        decouple_work_len(2);
        {
            let mut out = [0.0; 2];
            let r = decouple(&[2.3, 0.4, 0.2, 1.7], 2, &[0.77, 1.3], &mut [0.0; 8], &mut out);
            (r, out)
        };
        {
            let (mut out, mut u) = ([0.0; 2], [0.0; 2]);
            let r = decouple_u(&[2.3, 0.4, 0.2, 1.7], 2, &[0.77, 1.3], &[0.11, 0.21], &mut [0.0; 8], &mut out, &mut u);
            (r, out, u)
        };
        apodised_cap(0.6137_f64, 0.9113, 0.2371);
        apodised_cap(0.6137_f32, 0.9113, 0.2371);
        apodised_cap_work_len(4);
        {
            let mut out = [0.0_f64; 4];
            let r = apodised_cap_spectrum(0.9113, 0.2371, 3, &mut vec![0.0; apodised_cap_work_len(3)], &mut out);
            (r, out)
        };
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        first_calls(),
        synthesis_calls(),
        spin_calls(),
        vector_calls(),
        other_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    if std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("0") {
        return;
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    // The pinned data is compiled in, so the test does not depend on the run-time location of the
    // checkout or package (a packaged crate is tested from an unpacked copy).
    let pinned = include_str!("data/plain_api.tsv");
    let changed = changes(pinned, &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
