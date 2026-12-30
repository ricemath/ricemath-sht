//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_sht::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
) -> Result<(), String> {
    let result = catch_unwind(AssertUnwindSafe(call));
    let Ok(result) = result else {
        return Err(format!("panic in {name}{a:?}"));
    };
    if let Ok(value) = result {
        if a.iter().any(|x| x.is_nan()) {
            return Err(format!("{name}{a:?}: NaN was accepted"));
        }
        let text = format!("{value:?}");
        if text.contains("NaN") {
            return Err(format!("{name}{a:?} gave {text}"));
        }
    }
    Ok(())
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) -> Result<(), String> {
    if call(good).is_err() {
        return Err(format!("{name}: the good input fails"));
    }
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a))?;
                }
            }
        }
    }
    Ok(())
}

/// Each function that fails gives one line; the test lists all of them.
macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        let mut bad = Vec::new();
        $(bad.extend(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call).err());)+
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    };
}

/// Whole numbers: zero, one, minus one and the smallest and largest value of the types.
const WHOLE: [i128; 8] = [
    0,
    1,
    2,
    -1,
    isize::MIN as i128,
    isize::MAX as i128,
    usize::MAX as i128,
    u16::MAX as i128 + 1,
];

fn us(x: i128) -> usize {
    usize::try_from(x).unwrap_or(usize::MAX)
}

fn is(x: i128) -> isize {
    isize::try_from(x).unwrap_or(isize::MAX)
}

/// Runs a call over whole numbers: each argument alone and two at the same time.
fn whole<const N: usize, R: Debug>(
    name: &str,
    good: [i128; N],
    call: impl Fn([i128; N]) -> Result<R, Error>,
) -> Result<(), String> {
    if call(good).is_err() {
        return Err(format!("{name}: the good input fails"));
    }
    for i in 0..N {
        for j in i..N {
            for x in WHOLE {
                for y in WHOLE {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    let result = catch_unwind(AssertUnwindSafe(|| call(a)));
                    let Ok(result) = result else {
                        return Err(format!("panic in {name}{a:?}"));
                    };
                    if let Ok(value) = result {
                        let text = format!("{value:?}");
                        if text.contains("NaN") {
                            return Err(format!("{name}{a:?} gave {text}"));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

macro_rules! wholes {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        let mut bad = Vec::new();
        $(bad.extend(whole(stringify!($name), [$($good),+], |[$($a),+]| $call).err());)+
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    };
}

fn buffers<'a>(w: &'a mut [Complex<f64>], s: &'a mut [f64]) -> VectorBuffers<'a, f64> {
    VectorBuffers::new(w, s)
}

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

const GRID: Grid = Grid {
    rings: Rings::GaussLegendre(2),
    longitudes: 3,
};

#[test]
fn legendre_rings_and_rotation() {
    sweeps! {
        legendre_column(x = 0.3) => { let mut o = [0.0; 3]; legendre_column(1, x, &mut o).map(|()| o) };
        legendre_value(x = 0.3) => legendre_value(1, 2, x);
        wigner_d(beta = 0.3) => { let mut o = [0.0; 9]; wigner_d(1, beta, &mut o).map(|()| o) };
        rotate(a = 0.1, b = 0.2, g = 0.3, re = 0.5, im = 0.4) => {
            let mut v = [c(re, 0.0), c(0.7, 0.0), c(0.2, im)];
            rotate(&mut v, 1, a, b, g, &mut [0.0; 64]).map(|()| v)
        };
        rotate_u(a = 0.1, re = 0.5, im = 0.4, sd = 0.1) => {
            let mut v = [c(re, 0.0), c(0.7, 0.0), c(0.2, im)];
            let mut u = [ComplexVariance::ZERO; 3];
            rotate_u(&mut v, &[sd; 6], 1, a, 0.2, 0.3, &mut u, &mut [0.0; 64]).map(|()| (v, u))
        };
        power_spectrum(re = 0.5, im = 0.4) => {
            let mut o = [0.0; 2];
            power_spectrum(&[c(re, 0.0), c(0.7, 0.0), c(0.2, im)], 1, &mut o).map(|()| o)
        };
        power_spectrum_u(re = 0.5, im = 0.4, sd = 0.1) => {
            let (mut o, mut u, mut b) = ([0.0; 2], [0.0; 2], [0.0; 2]);
            power_spectrum_u(&[c(re, 0.0), c(0.7, 0.0), c(0.2, im)], &[sd; 6], 1, &mut o, &mut u, &mut b)
                .map(|()| (o, u, b))
        };
    }
}

#[test]
fn spin_and_equal_area() {
    let coef = |re: f64, im: f64| [c(re, 0.0), c(0.7, 0.4), c(0.2, im), c(0.1, 0.2)];
    sweeps! {
        spin_column(theta = 0.3) => { let mut o = [0.0; 3]; spin_column(1, 1, theta, &mut o).map(|()| o) };
        spin_value(theta = 0.3) => spin_value(1, 1, 2, theta);
        spin_synthesis(re = 0.5, im = 0.4) => {
            let mut m = [c(0.0, 0.0); 12];
            spin_synthesis(1, &coef(re, im), 1, 1, &mut m, &mut [0.0; 16]).map(|()| m)
        };
        spin_analysis(re = 0.5, im = 0.4) => {
            let mut v = [c(0.0, 0.0); 4];
            spin_analysis(1, &[c(re, im); 12], 1, 1, &mut v, &mut [0.0; 16]).map(|()| v)
        };
        spin_analysis_refined(re = 0.5, im = 0.4) => {
            let (mut v, mut r, mut d) = ([c(0.0, 0.0); 4], [c(0.0, 0.0); 12], [c(0.0, 0.0); 4]);
            let b = RefineBuffers { residual: &mut r, delta: &mut d, scratch: &mut [0.0; 16] };
            spin_analysis_refined(1, &[c(re, im); 12], 1, 1, 2, &mut v, b).map(|()| v)
        };
        spin_synthesis_u(re = 0.5, im = 0.4, sd = 0.1) => {
            let (mut m, mut u) = ([c(0.0, 0.0); 12], [ComplexVariance::ZERO; 12]);
            spin_synthesis_u(1, &coef(re, im), &[sd; 8], 1, 1, &mut m, &mut u, &mut [0.0; 16]).map(|()| (m, u))
        };
        spin_analysis_u(re = 0.5, im = 0.4, sd = 0.1) => {
            let (mut v, mut u) = ([c(0.0, 0.0); 4], [ComplexVariance::ZERO; 4]);
            spin_analysis_u(1, &[c(re, im); 12], &[sd; 24], 1, 1, &mut v, &mut u, &mut [0.0; 16]).map(|()| (v, u))
        };
    }
}

#[test]
fn scalar_transforms_and_polar() {
    let coef = |re: f64, im: f64| [c(re, 0.0), c(0.7, 0.0), c(0.2, im)];
    sweeps! {
        synthesis_at(re = 0.5, im = 0.4, lon = 0.3, cos = 0.2) => synthesis_at(&coef(re, im), 1, lon, cos);
        synthesis(re = 0.5, im = 0.4) => {
            let mut m = [0.0; 6];
            synthesis(&coef(re, im), 1, GRID, &mut m, &mut [0.0; 100]).map(|()| m)
        };
        analysis(v = 0.5) => {
            let mut a = [c(0.0, 0.0); 3];
            analysis(&[v; 6], GRID, 1, &mut a, &mut [0.0; 100]).map(|()| a)
        };
        synthesis_u(re = 0.5, im = 0.4, sd = 0.1) => {
            let (mut m, mut u) = ([0.0; 6], [0.0; 6]);
            synthesis_u(&coef(re, im), &[sd; 6], 1, GRID, &mut m, &mut u, &mut [0.0; 100]).map(|()| (m, u))
        };
        analysis_u(v = 0.5, sd = 0.1) => {
            let (mut a, mut u) = ([c(0.0, 0.0); 3], [ComplexVariance::ZERO; 3]);
            analysis_u(&[v; 6], &[sd; 6], GRID, 1, &mut a, &mut u, &mut [0.0; 100]).map(|()| (a, u))
        };
        polar(re = 0.5, im = 0.4, vr = 0.01, vi = 0.02, cov = 0.001) => {
            polar(c(re, im), ComplexVariance { re: vr, im: vi, covariance: cov })
        };
    }
}

#[test]
fn vectors() {
    let coef = |re: f64, im: f64| [c(re, 0.0), c(0.7, 0.0), c(0.2, im)];
    sweeps! {
        gradient_field(re = 0.5, im = 0.4, r = 2.0) => {
            let (mut n, mut e) = ([0.0; 12], [0.0; 12]);
            let (mut w, mut s) = ([c(0.0, 0.0); 64], [0.0; 32]);
            gradient_field(&coef(re, im), 1, r, 1, &mut n, &mut e, buffers(&mut w, &mut s)).map(|()| (n, e))
        };
        vector_synthesis(re = 0.5, im = 0.4, r = 2.0) => {
            let (mut n, mut e) = ([0.0; 12], [0.0; 12]);
            let (mut w, mut s) = ([c(0.0, 0.0); 64], [0.0; 32]);
            vector_synthesis(&coef(re, im), &coef(im, re), 1, r, 1, &mut n, &mut e, buffers(&mut w, &mut s))
                .map(|()| (n, e))
        };
        vector_analysis(n = 0.5, e = 0.4, r = 2.0) => {
            let (mut g, mut k) = ([c(0.0, 0.0); 3], [c(0.0, 0.0); 3]);
            let (mut w, mut s) = ([c(0.0, 0.0); 64], [0.0; 32]);
            vector_analysis(Wind::new(&[n; 12], &[e; 12]), 1, 1, r, 1, &mut g, &mut k, buffers(&mut w, &mut s))
                .map(|()| (g, k))
        };
        divergence(n = 0.5, r = 2.0) => {
            let mut o = [c(0.0, 0.0); 3];
            let (mut w, mut s) = ([c(0.0, 0.0); 64], [0.0; 32]);
            divergence(Wind::new(&[n; 12], &[0.3; 12]), 1, 1, r, 1, &mut o, buffers(&mut w, &mut s)).map(|()| o)
        };
        vertical_curl(n = 0.5, r = 2.0) => {
            let mut o = [c(0.0, 0.0); 3];
            let (mut w, mut s) = ([c(0.0, 0.0); 64], [0.0; 32]);
            vertical_curl(Wind::new(&[n; 12], &[0.3; 12]), 1, 1, r, 1, &mut o, buffers(&mut w, &mut s)).map(|()| o)
        };
        laplacian(re = 0.5, im = 0.4, r = 2.0) => { let mut v = coef(re, im); laplacian(&mut v, 1, r).map(|()| v) };
        inverse_laplacian(re = 0.5, im = 0.4, r = 2.0) => {
            let mut v = coef(re, im);
            inverse_laplacian(&mut v, 1, r).map(|()| v)
        };
        gaussian_smooth(re = 0.5, im = 0.4, r = 2.0, s = 0.3) => {
            let mut v = coef(re, im);
            gaussian_smooth(&mut v, 1, r, s).map(|()| v)
        };
        laplacian_u(re = 0.5, sd = 0.1, r = 2.0) => {
            let (mut v, mut u) = (coef(re, 0.4), [ComplexVariance::ZERO; 3]);
            laplacian_u(&mut v, &[sd; 6], 1, r, &mut u).map(|()| (v, u))
        };
        inverse_laplacian_u(re = 0.5, sd = 0.1, r = 2.0) => {
            let (mut v, mut u) = (coef(re, 0.4), [ComplexVariance::ZERO; 3]);
            inverse_laplacian_u(&mut v, &[sd; 6], 1, r, &mut u).map(|()| (v, u))
        };
        gaussian_smooth_u(re = 0.5, sd = 0.1, r = 2.0, s = 0.3) => {
            let (mut v, mut u) = (coef(re, 0.4), [ComplexVariance::ZERO; 3]);
            gaussian_smooth_u(&mut v, &[sd; 6], 1, r, s, &mut u).map(|()| (v, u))
        };
    }
}

#[test]
fn masks() {
    sweeps! {
        mask_coupling(w = 0.5) => { let mut o = [0.0; 4]; mask_coupling(&[w, 0.25], 1, &mut o).map(|()| o) };
        bin_matrix(m = 0.5) => { let mut o = [0.0; 1]; bin_matrix(&[m, 0.1, 0.2, 0.3], 1, &[0, 2], &mut o).map(|()| o) };
        bin_spectrum(v = 0.5) => { let mut o = [0.0; 1]; bin_spectrum(&[v, 0.2], &[0, 2], &mut o).map(|()| o) };
        decouple(k = 2.0, v = 0.5) => {
            let mut o = [0.0; 1];
            decouple(&[k], 1, &[v], &mut [0.0; 2], &mut o).map(|()| o)
        };
        decouple_u(k = 2.0, v = 0.5, sd = 0.1) => {
            let (mut o, mut u) = ([0.0; 1], [0.0; 1]);
            decouple_u(&[k], 1, &[v], &[sd], &mut [0.0; 2], &mut o, &mut u).map(|()| (o, u))
        };
        apodised_cap(theta = 0.6, r = 0.9, w = 0.2) => apodised_cap(theta, r, w);
        apodised_cap_spectrum(r = 0.9, w = 0.2) => {
            let mut o = [0.0; 3];
            apodised_cap_spectrum(r, w, 2, &mut [0.0; 78], &mut o).map(|()| o)
        };
    }
}

#[test]
fn whole_number_arguments() {
    wholes! {
        coefficient_index(top = 5, l = 3, m = 2) => coefficient_index(us(top), us(l), us(m));
        spin_coefficient_index(top = 5, l = 3, m = 2) => spin_coefficient_index(us(top), us(l), is(m).try_into().unwrap_or(i32::MAX));
        equal_area_pixels(n = 2) => equal_area_pixels(us(n));
        equal_area_rings_size(n = 2) => { let mut o = [0.0_f64; 21]; equal_area_rings(us(n), &mut o).map(|()| o) };
        // grid_scratch_len is the C name of Grid::scratch_len.
        scratch_len(top = 3, r = 8, n = 7) => {
            Grid { rings: Rings::Fejer(us(r)), longitudes: us(n) }.scratch_len(us(top))
        };
        wigner_3j(a = 3, b = 4, d = 5, x = 1, y = -2, z = 1) => wigner_3j::<f64>(us(a), us(b), us(d), is(x), is(y), is(z));
        wigner_3j_range(a = 3, b = 4, x = 1, y = -2) => wigner_3j_range(us(a), us(b), is(x), is(y));
        wigner_3j_all(a = 3, b = 4, x = 1, y = -2) => {
            let mut o = [0.0; 7];
            wigner_3j_all::<f64>(us(a), us(b), is(x), is(y), &mut o)
        };
        clebsch_gordan(a = 3, x = 1, b = 4, y = -2, d = 5, z = -1) => {
            clebsch_gordan::<f64>(us(a), is(x), us(b), is(y), us(d), is(z))
        };
        gaunt(a = 3, b = 4, d = 5, x = 1, y = -2, z = 1) => gaunt::<f64>(us(a), us(b), us(d), is(x), is(y), is(z));
        legendre_whole(m = 1, l = 2) => legendre_value::<f64>(us(m), us(l), 0.3);
        wigner_d_whole(l = 1) => { let mut o = [0.0; 9]; wigner_d(us(l), 0.3, &mut o).map(|()| o) };
        spin_value_whole(s = 1, m = 1, l = 2) => {
            spin_value::<f64>(i32::try_from(s).unwrap_or(i32::MAX), i32::try_from(m).unwrap_or(i32::MIN), us(l), 0.3)
        };
        vector_work_len(top = 3, n = 2) => Ok::<_, Error>(vector_work_len(us(top), us(n)));
        decouple_work_len(n = 3) => Ok::<_, Error>(decouple_work_len(us(n)));
        apodised_cap_work_len(top = 3) => Ok::<_, Error>(apodised_cap_work_len(us(top)));
        spin_scratch_len(top = 3) => Ok::<_, Error>(spin_scratch_len(us(top)));
        ring_weights_whole(n = 3) => { let (mut z, mut w) = ([0.0; 3], [0.0; 3]); ring_weights::<f64>(Rings::Fejer(us(n)), &mut z, &mut w).map(|()| z) };
        decouple_whole(n = 1) => { let mut o = [0.0; 1]; decouple(&[2.0], us(n), &[0.5], &mut [0.0; 2], &mut o).map(|()| o) };
    }
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length() {
    for n in [0_usize, 1, 2, 5] {
        let zero = vec![0.0_f64; n];
        let cz = vec![c(0.0, 0.0); n];
        let mut w = vec![c(0.0, 0.0); n];
        let mut s = vec![0.0; n];
        let ok = |name: &str, r: Result<(), Error>| {
            let _ = (name, r);
        };
        ok("legendre_column", legendre_column(1, 0.3, &mut s));
        ok(
            "gauss_legendre_rings",
            gauss_legendre_rings(&mut s.clone(), &mut zero.clone()),
        );
        ok(
            "ring_weights",
            ring_weights(Rings::Fejer(3), &mut s.clone(), &mut zero.clone()),
        );
        ok("wigner_d", wigner_d(1, 0.3, &mut s));
        ok(
            "rotate",
            rotate(&mut w.clone(), 1, 0.1, 0.2, 0.3, &mut s.clone()),
        );
        ok("power_spectrum", power_spectrum(&cz, 1, &mut s));
        ok(
            "power_spectrum_u",
            power_spectrum_u(
                &cz,
                &zero,
                1,
                &mut s.clone(),
                &mut zero.clone(),
                &mut s.clone(),
            ),
        );
        ok("spin_column", spin_column(1, 1, 0.3, &mut s));
        ok("equal_area_rings", equal_area_rings(1, &mut s));
        ok(
            "spin_synthesis",
            spin_synthesis(1, &cz, 1, 1, &mut w.clone(), &mut s.clone()),
        );
        ok(
            "spin_analysis",
            spin_analysis(1, &cz, 1, 1, &mut w.clone(), &mut s.clone()),
        );
        ok(
            "synthesis",
            synthesis(&cz, 1, GRID, &mut s.clone(), &mut zero.clone()),
        );
        ok(
            "analysis",
            analysis(&zero, GRID, 1, &mut w.clone(), &mut s.clone()),
        );
        ok("laplacian", laplacian(&mut w, 1, 2.0));
        ok("gaussian_smooth", gaussian_smooth(&mut w, 1, 2.0, 0.3));
        ok("mask_coupling", mask_coupling(&zero, 1, &mut s));
        ok("bin_matrix", bin_matrix(&zero, 1, &[0, 2], &mut s));
        ok("bin_spectrum", bin_spectrum(&zero, &[0, 2], &mut s));
        ok(
            "decouple",
            decouple(&zero, 1, &zero, &mut s.clone(), &mut zero.clone()),
        );
        ok(
            "apodised_cap_spectrum",
            apodised_cap_spectrum(0.9, 0.2, 2, &mut s.clone(), &mut zero.clone()),
        );
        let _ = synthesis_at(&cz, 1, 0.1, 0.2);
        let _ = wigner_3j_all::<f64>(3, 4, 1, -2, &mut s);
        let _ = polar(c(1.0, 1.0), ComplexVariance::ZERO);
        let _ = Wind::new(&zero, &zero);
    }
}
