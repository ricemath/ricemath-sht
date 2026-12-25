//! Wigner 3j symbols, Clebsch-Gordan coefficients and Gaunt coefficients for integer degrees.
//!
//! Method: the three-term recurrence of the 3j symbol in its third degree `j3`, derived from the
//! definition of the symbol as the coupling of three angular momenta (`read: none`,
//! `locator: missing`: no paper and no code of another library was read). The values of one
//! family `(j1 j2 j3; m1 m2 m3)` with `j1`, `j2`, `m1`, `m2` fixed obey
//!
//! `j E(j+1) f(j+1) + F(j) f(j) + (j+1) E(j) f(j-1) = 0`
//!
//! with `E(j)^2 = (j^2 - (j1-j2)^2) ((j1+j2+1)^2 - j^2) (j^2 - m3^2)` and
//! `F(j) = (2j+1) (-(j1(j1+1) - j2(j2+1)) m3 + j(j+1) (m2-m1))`.
//! The sweep runs up from the smallest `j3` and down from the largest. Both runs stop in the
//! middle of the oscillating range, where they join. The recurrence is scaled by powers of ten
//! so that no step overflows. The sum rule `sum (2 j3 + 1) f^2 = 1` fixes the size, and the value
//! at the largest `j3` has the sign `(-1)^(j1 - j2 - m3)`. All arithmetic is `f64`; the result is
//! rounded to the float type of the call.
//!
//! The largest degree that the tests check against high-precision values is 1000.
//! Functions with uncertainty (`_u`) are not made: the inputs are integers, so no first-order
//! rule exists.

use crate::{Error, Float};

/// The largest `j1` or `j2`.
const MAX_DEGREE: usize = 1023;
/// The largest `j3`.
const MAX_THIRD: usize = 2046;
/// The room for one family: `j1 + j2 + 1` values at most.
const WORK: usize = 2 * MAX_DEGREE + 1;
/// A value above this size triggers a rescale.
const BIG: f64 = 1e100;
/// The factor of a rescale.
const TINY: f64 = 1e-100;

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn num(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(0))
}

fn snum(i: isize) -> f64 {
    f64::from(i32::try_from(i).unwrap_or(0))
}

fn rd(b: &[f64], i: usize) -> f64 {
    b.get(i).copied().unwrap_or(0.0)
}

fn wr(b: &mut [f64], i: usize, v: f64) {
    if let Some(x) = b.get_mut(i) {
        *x = v;
    }
}

fn scale(b: &mut [f64], from: usize, to: usize, f: f64) {
    if let Some(part) = b.get_mut(from..to) {
        for v in part {
            *v *= f;
        }
    }
}

/// The constants of one family and the terms of its recurrence.
struct Coupling {
    jmin: usize,
    d2: f64,
    s2: f64,
    m3: f64,
    m3_sq: f64,
    a: f64,
    dm: f64,
    start: f64,
    sign: f64,
}

impl Coupling {
    fn new(j1: usize, j2: usize, m1: isize, m2: isize) -> Self {
        let m3 = -(m1 + m2);
        let (f1, f2) = (num(j1), num(j2));
        let jmin = j1.abs_diff(j2).max(m3.unsigned_abs());
        let odd = (isize::try_from(j1 + j2).unwrap_or(0) + m3).rem_euclid(2) == 1;
        Self {
            jmin,
            d2: (f1 - f2) * (f1 - f2),
            s2: (f1 + f2 + 1.0) * (f1 + f2 + 1.0),
            m3: snum(m3),
            m3_sq: snum(m3) * snum(m3),
            a: f1 * (f1 + 1.0) - f2 * (f2 + 1.0),
            dm: snum(m2 - m1),
            start: if j1 == 0 {
                0.0
            } else {
                snum(m1) / libm::sqrt(f1 * (f1 + 1.0))
            },
            sign: if odd { -1.0 } else { 1.0 },
        }
    }

    fn e(&self, j: f64) -> f64 {
        let q = j * j;
        libm::sqrt(((q - self.d2) * (self.s2 - q) * (q - self.m3_sq)).max(0.0))
    }

    fn f(&self, j: f64) -> f64 {
        (2.0 * j + 1.0) * (j * (j + 1.0) * self.dm - self.a * self.m3)
    }

    fn up(&self, j: f64, cur: f64, prev: f64) -> f64 {
        -(self.f(j) * cur + (j + 1.0) * self.e(j) * prev) / (j * self.e(j + 1.0))
    }

    fn down(&self, j: f64, cur: f64, next: f64) -> f64 {
        -(self.f(j) * cur + j * self.e(j + 1.0) * next) / ((j + 1.0) * self.e(j))
    }

    fn oscillates(&self, j: f64) -> bool {
        let f = self.f(j);
        f * f < 4.0 * j * (j + 1.0) * self.e(j) * self.e(j + 1.0)
    }

    /// The first and the last index where the solutions of the recurrence oscillate.
    fn span(&self, n: usize) -> Option<(usize, usize)> {
        let mut found: Option<(usize, usize)> = None;
        for i in 0..n {
            if self.oscillates(num(self.jmin + i)) {
                found = Some((found.map_or(i, |f| f.0), i));
            }
        }
        found
    }

    /// The value after `cur` when the sweep goes up.
    fn next_up(&self, i: usize, cur: f64, prev: f64) -> f64 {
        if i == 0 && self.jmin == 0 {
            self.start
        } else {
            self.up(num(self.jmin + i), cur, prev)
        }
    }
}

/// One sweep up over the whole family.
fn forward(c: &Coupling, buf: &mut [f64], n: usize) {
    let (mut prev, mut cur) = (0.0, 1.0);
    wr(buf, 0, cur);
    for i in 0..n - 1 {
        let next = c.next_up(i, cur, prev);
        prev = cur;
        cur = next;
        if cur.abs() > BIG {
            scale(buf, 0, i + 1, TINY);
            cur *= TINY;
            prev *= TINY;
        }
        wr(buf, i + 1, cur);
    }
}

/// The sweep down from the top to index `kc - 1`.
fn backward(c: &Coupling, buf: &mut [f64], n: usize, kc: usize) {
    let (mut next, mut cur) = (0.0, 1.0);
    wr(buf, n - 1, cur);
    for i in (kc..n).rev() {
        let prev = c.down(num(c.jmin + i), cur, next);
        next = cur;
        cur = prev;
        wr(buf, i - 1, cur);
        if cur.abs() > BIG {
            scale(buf, i - 1, n, TINY);
            cur *= TINY;
            next *= TINY;
        }
    }
}

/// The sweep up to index `kc + 1`. The three values from `kc - 1` go to `fw`.
fn upward(c: &Coupling, buf: &mut [f64], fw: &mut [f64; 3], kc: usize) {
    let base = kc - 1;
    let store = |buf: &mut [f64], fw: &mut [f64; 3], i: usize, v: f64| {
        if i < base {
            wr(buf, i, v);
        } else if let Some(x) = fw.get_mut(i - base) {
            *x = v;
        }
    };
    let (mut prev, mut cur) = (0.0, 1.0);
    store(buf, fw, 0, cur);
    for i in 0..=kc {
        let next = c.next_up(i, cur, prev);
        prev = cur;
        cur = next;
        if cur.abs() > BIG {
            scale(buf, 0, base.min(i + 1), TINY);
            for v in fw.iter_mut() {
                *v *= TINY;
            }
            cur *= TINY;
            prev *= TINY;
        }
        store(buf, fw, i + 1, cur);
    }
}

/// Both sweeps and the join of the two at the index among `kc - 1 ..= kc + 1` that is best.
fn joined(c: &Coupling, buf: &mut [f64], n: usize, kc: usize) {
    backward(c, buf, n, kc);
    let mut fw = [0.0_f64; 3];
    upward(c, buf, &mut fw, kc);
    let base = kc - 1;
    let mut best = (0.0, 1.0);
    for (o, f) in fw.iter().enumerate() {
        let b = rd(buf, base + o);
        let weight = f.abs() * b.abs();
        if weight > best.0 {
            best = (weight, b / f);
        }
    }
    scale(buf, 0, base, best.1);
}

/// The sizes by the sum rule and the sign at the top.
fn normalise(c: &Coupling, buf: &mut [f64], n: usize) {
    let mut sum = 0.0;
    for i in 0..n {
        let v = rd(buf, i);
        sum += (2.0 * num(c.jmin + i) + 1.0) * v * v;
    }
    let mut factor = 1.0 / libm::sqrt(sum);
    if (rd(buf, n - 1) < 0.0) != (c.sign < 0.0) {
        factor = -factor;
    }
    scale(buf, 0, n, factor);
}

/// Fills `buf` with the symbols for `j3 = jmin ..= j1 + j2`. Returns `jmin` and the count.
/// The arguments must be valid.
fn fill(j1: usize, j2: usize, m1: isize, m2: isize, buf: &mut [f64]) -> (usize, usize) {
    let c = Coupling::new(j1, j2, m1, m2);
    let top = j1 + j2;
    if c.jmin > top {
        return (c.jmin, 0);
    }
    let n = top - c.jmin + 1;
    if n == 1 {
        wr(buf, 0, c.sign / libm::sqrt(2.0 * num(c.jmin) + 1.0));
        return (c.jmin, 1);
    }
    match c.span(n) {
        Some((a, b)) if n >= 4 => joined(&c, buf, n, a.midpoint(b).clamp(1, n - 2)),
        _ => forward(&c, buf, n),
    }
    normalise(&c, buf, n);
    if m1 == 0 && m2 == 0 {
        // Exact zeros: the symbol with all orders 0 is 0 when j1 + j2 + j3 is odd.
        for i in 0..n {
            if (j1 + j2 + c.jmin + i) % 2 == 1 {
                wr(buf, i, 0.0);
            }
        }
    }
    (c.jmin, n)
}

fn check_order(j: usize, m: isize, name: &'static str) -> Result<(), Error> {
    if m.unsigned_abs() > j {
        return Err(invalid(name, "the order must satisfy |m| <= j"));
    }
    Ok(())
}

fn check_degree(j: usize, name: &'static str, limit: usize) -> Result<(), Error> {
    if j > limit {
        return Err(invalid(name, "exceeds supported degree"));
    }
    Ok(())
}

fn check_family(j1: usize, j2: usize, m1: isize, m2: isize) -> Result<(), Error> {
    check_degree(j1, "j1", MAX_DEGREE)?;
    check_degree(j2, "j2", MAX_DEGREE)?;
    check_order(j1, m1, "m1")?;
    check_order(j2, m2, "m2")
}

fn check_all(j: [usize; 3], m: [isize; 3], names: [&'static str; 6]) -> Result<(), Error> {
    check_degree(j[0], names[0], MAX_DEGREE)?;
    check_degree(j[1], names[1], MAX_DEGREE)?;
    check_degree(j[2], names[2], MAX_THIRD)?;
    check_order(j[0], m[0], names[3])?;
    check_order(j[1], m[1], names[4])?;
    check_order(j[2], m[2], names[5])
}

/// True when the triangle rule or the sum rule of the orders makes the symbol zero.
fn forbidden(j: [usize; 3], m: [isize; 3]) -> bool {
    m[0] + m[1] + m[2] != 0 || j[2] < j[0].abs_diff(j[1]) || j[2] > j[0] + j[1]
}

/// The symbol as `f64`, for valid and allowed arguments.
fn symbol(j: [usize; 3], m: [isize; 3]) -> f64 {
    let mut buf = [0.0_f64; WORK];
    let (jmin, _) = fill(j[0], j[1], m[0], m[1], &mut buf);
    rd(&buf, j[2].saturating_sub(jmin))
}

/// Gives the Wigner 3j symbol `(j1 j2 j3; m1 m2 m3)` for integer degrees and orders.
///
/// The degrees and orders have no unit. The symbol is the real number that couples three angular
/// momenta to zero. It is 0 for a forbidden combination: `m1 + m2 + m3 != 0`, or `j3` outside
/// `|j1 - j2| ..= j1 + j2`. The sign rule of Condon and Shortley holds. The value is exact to
/// a few times the machine epsilon of `f64`; the tests check it against high-precision values up
/// to degree 1000.
///
/// The valid range is `j1 <= 1023`, `j2 <= 1023`, `j3 <= 2046` and `|m| <= j` for each column.
/// Work is O(j1 + j2) and the function needs about 16 kB of stack.
///
/// # How it fits
///
/// [`wigner_3j_all`] gives every `j3` of one family in one call, and is faster when you need
/// many of them. [`clebsch_gordan`] and [`gaunt`] build on the symbol.
///
/// # Errors
/// [`Error::InvalidInput`] naming `j1`, `j2` or `j3` when it exceeds its limit, and naming `m1`,
/// `m2` or `m3` when `|m|` is larger than its degree.
///
/// # Examples
/// ```
/// let v: f64 = ricemath_sht::wigner_3j(1, 1, 0, 0, 0, 0)?;
/// assert!((v + 1.0 / 3.0_f64.sqrt()).abs() < 1e-14);
/// // Forbidden: the orders do not sum to zero.
/// assert_eq!(ricemath_sht::wigner_3j::<f64>(1, 1, 0, 1, 0, 0)?, 0.0);
/// // An order larger than its degree is an error.
/// assert!(ricemath_sht::wigner_3j::<f64>(1, 1, 0, 2, 0, -2).is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - method in docs/methods/wigner3j.md#wigner_3j.
/// - incomplete: recurrence derived in no document.
/// - the module doc says no paper was read.
pub fn wigner_3j<T: Float>(
    j1: usize,
    j2: usize,
    j3: usize,
    m1: isize,
    m2: isize,
    m3: isize,
) -> Result<T, Error> {
    let (j, m) = ([j1, j2, j3], [m1, m2, m3]);
    check_all(j, m, ["j1", "j2", "j3", "m1", "m2", "m3"])?;
    if forbidden(j, m) || (m == [0, 0, 0] && (j1 + j2 + j3) % 2 == 1) {
        return Ok(T::ZERO);
    }
    Ok(T::from_f64(symbol(j, m)))
}

/// Gives the smallest third degree and the number of third degrees of one family of symbols.
///
/// The family is `(j1 j2 j3; m1 m2 -m1-m2)` for all `j3`. Degrees and orders have no unit. The
/// result is `(j3_min, count)` with `j3_min = max(|j1 - j2|, |m1 + m2|)`; the largest is
/// `j1 + j2`. The count is 0 when `|m1 + m2| > j1 + j2`. Use `count` as the length of `out`
/// in [`wigner_3j_all`].
///
/// # Errors
/// [`Error::InvalidInput`] naming `j1`, `j2` (above 1023), `m1` or `m2` (`|m|` above its degree).
///
/// # Examples
/// ```
/// assert_eq!(ricemath_sht::wigner_3j_range(2, 3, 1, -1)?, (1, 5));
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - method in docs/methods/wigner3j.md#wigner_3j_range.
/// - complete.
pub fn wigner_3j_range(
    j1: usize,
    j2: usize,
    m1: isize,
    m2: isize,
) -> Result<(usize, usize), Error> {
    check_family(j1, j2, m1, m2)?;
    let jmin = j1.abs_diff(j2).max((m1 + m2).unsigned_abs());
    Ok((jmin, (j1 + j2 + 1).saturating_sub(jmin)))
}

/// Gives every Wigner 3j symbol `(j1 j2 j3; m1 m2 -m1-m2)` of one family for all allowed `j3`.
///
/// Degrees and orders have no unit. `out[i]` gets the symbol for `j3 = j3_min + i`, where
/// `j3_min` is the value that the call returns and [`wigner_3j_range`] gives before the call.
/// A three-term recurrence in `j3` runs up from `j3_min` and down from `j1 + j2`; the two runs
/// join in the middle and are scaled to avoid overflow. Work is O(j1 + j2), about 16 kB of stack.
/// The valid range is `j1 <= 1023`, `j2 <= 1023` and `|m| <= j`.
///
/// # How it fits
///
/// This is the fast route to many symbols. [`wigner_3j`] gives one value.
///
/// # Errors
/// [`Error::InvalidInput`] naming `j1`, `j2`, `m1` or `m2`, and [`Error::Length`] naming `out`
/// when its length is not the count of [`wigner_3j_range`]. Validation leaves `out` unchanged.
///
/// # Examples
/// ```
/// let mut out = [0.0_f64; 3];
/// let first = ricemath_sht::wigner_3j_all(1, 1, 0, 0, &mut out)?;
/// assert_eq!(first, 0);
/// assert!((out[0] + 1.0 / 3.0_f64.sqrt()).abs() < 1e-14); // (1 1 0; 0 0 0)
/// assert!(out[1].abs() < 1e-14); // (1 1 1; 0 0 0)
/// assert!((out[2] - (2.0_f64 / 15.0).sqrt()).abs() < 1e-14); // (1 1 2; 0 0 0)
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - same method as `wigner_3j`.
/// - incomplete: same method as wigner_3j, which is open.
pub fn wigner_3j_all<T: Float>(
    j1: usize,
    j2: usize,
    m1: isize,
    m2: isize,
    out: &mut [T],
) -> Result<usize, Error> {
    let (jmin, count) = wigner_3j_range(j1, j2, m1, m2)?;
    if out.len() != count {
        return Err(Error::Length {
            name: "out",
            expected: count,
            found: out.len(),
        });
    }
    let mut buf = [0.0_f64; WORK];
    fill(j1, j2, m1, m2, &mut buf);
    for (o, v) in out.iter_mut().zip(buf.iter()) {
        *o = T::from_f64(*v);
    }
    Ok(jmin)
}

/// Gives the Clebsch-Gordan coefficient `<j1 m1 j2 m2 | j m>` for integer degrees and orders.
///
/// Degrees and orders have no unit. The coefficient is the overlap of the coupled state
/// `|j m>` with the product state `|j1 m1>|j2 m2>`, with the phase rule of Condon and Shortley:
/// `(-1)^(j1 - j2 + m) sqrt(2j + 1) (j1 j2 j; m1 m2 -m)`. It is 0 for a forbidden combination:
/// `m1 + m2 != m`, or `j` outside `|j1 - j2| ..= j1 + j2`. Valid range: `j1 <= 1023`,
/// `j2 <= 1023`, `j <= 2046` and `|m| <= j` for each state.
///
/// # How it fits
///
/// It is a scaled [`wigner_3j`].
///
/// # Errors
/// [`Error::InvalidInput`] naming `j1`, `j2` or `j` above its limit, and naming `m1`, `m2` or `m`
/// when `|m|` is larger than its degree.
///
/// # Examples
/// ```
/// let v: f64 = ricemath_sht::clebsch_gordan(1, 0, 1, 0, 0, 0)?;
/// assert!((v + 1.0 / 3.0_f64.sqrt()).abs() < 1e-14);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - method in docs/methods/wigner3j.md#clebsch_gordan.
/// - incomplete: textbook relation to the 3j symbol.
/// - no source was read.
pub fn clebsch_gordan<T: Float>(
    j1: usize,
    m1: isize,
    j2: usize,
    m2: isize,
    j: usize,
    m: isize,
) -> Result<T, Error> {
    check_degree(j1, "j1", MAX_DEGREE)?;
    check_degree(j2, "j2", MAX_DEGREE)?;
    check_degree(j, "j", MAX_THIRD)?;
    check_order(j1, m1, "m1")?;
    check_order(j2, m2, "m2")?;
    check_order(j, m, "m")?;
    let (jj, mm) = ([j1, j2, j], [m1, m2, -m]);
    if forbidden(jj, mm) {
        return Ok(T::ZERO);
    }
    let phase = if (isize::try_from(j1 + j2).unwrap_or(0) + m).rem_euclid(2) == 1 {
        -1.0
    } else {
        1.0
    };
    Ok(T::from_f64(
        phase * libm::sqrt(2.0 * num(j) + 1.0) * symbol(jj, mm),
    ))
}

/// Gives the Gaunt coefficient: the integral of `Y(l1,m1) Y(l2,m2) Y(l3,m3)` over the sphere.
///
/// Degrees and orders have no unit. `Y` are the complex spherical harmonics with the phase rule
/// of Condon and Shortley and unit norm over the sphere; no function is conjugated. The value is
/// `sqrt((2 l1 + 1)(2 l2 + 1)(2 l3 + 1) / (4 pi)) (l1 l2 l3; 0 0 0) (l1 l2 l3; m1 m2 m3)`. It is
/// 0 when `m1 + m2 + m3 != 0`, when the triangle rule fails or when `l1 + l2 + l3` is odd.
/// Valid range: `l1 <= 1023`, `l2 <= 1023`, `l3 <= 2046` and `|m| <= l` for each harmonic.
/// To integrate a conjugate harmonic, use `m -> -m` and the factor `(-1)^m`.
///
/// # How it fits
///
/// It is the product rule of two harmonics: `Y1 Y2 = sum G Y3*`. It uses [`wigner_3j`] twice.
///
/// # Errors
/// [`Error::InvalidInput`] naming `l1`, `l2` or `l3` above its limit, and naming `m1`, `m2` or
/// `m3` when `|m|` is larger than its degree.
///
/// # Examples
/// ```
/// let g: f64 = ricemath_sht::gaunt(0, 0, 0, 0, 0, 0)?;
/// assert!((g - 1.0 / (4.0 * core::f64::consts::PI).sqrt()).abs() < 1e-15);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - method in docs/methods/wigner3j.md#gaunt.
/// - incomplete: textbook relation to the 3j symbol.
/// - no source was read.
pub fn gaunt<T: Float>(
    l1: usize,
    l2: usize,
    l3: usize,
    m1: isize,
    m2: isize,
    m3: isize,
) -> Result<T, Error> {
    let (l, m) = ([l1, l2, l3], [m1, m2, m3]);
    check_all(l, m, ["l1", "l2", "l3", "m1", "m2", "m3"])?;
    if forbidden(l, m) || (l1 + l2 + l3) % 2 == 1 {
        return Ok(T::ZERO);
    }
    let root = libm::sqrt(
        num(2 * l1 + 1) * num(2 * l2 + 1) * num(2 * l3 + 1) / (4.0 * core::f64::consts::PI),
    );
    Ok(T::from_f64(root * symbol(l, [0, 0, 0]) * symbol(l, m)))
}
