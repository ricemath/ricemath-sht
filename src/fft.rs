//! Private interleaved Fourier transform. Bluestein reduces arbitrary lengths to radix two.
use crate::{Complex, Float};

pub(crate) fn number<T: Float>(n: usize) -> T {
    T::from_f64(f64::from(u32::try_from(n).unwrap_or(u32::MAX)))
}

pub(crate) fn get<T: Float>(a: &[T], i: usize) -> Complex<T> {
    Complex::new(
        a.get(2 * i).copied().unwrap_or(T::ZERO),
        a.get(2 * i + 1).copied().unwrap_or(T::ZERO),
    )
}

pub(crate) fn set<T: Float>(a: &mut [T], i: usize, v: Complex<T>) {
    if let Some(x) = a.get_mut(2 * i) {
        *x = v.re;
    }
    if let Some(x) = a.get_mut(2 * i + 1) {
        *x = v.im;
    }
}

fn phase<T: Float>(angle: T) -> Complex<T> {
    let (s, c) = angle.sin_cos();
    Complex::new(c, s)
}

fn radix<T: Float>(a: &mut [T], inverse: bool) {
    let n = a.len() / 2;
    let mut j = 0;
    for i in 1..n {
        let mut bit = n / 2;
        while j & bit != 0 {
            j ^= bit;
            bit /= 2;
        }
        j ^= bit;
        if i < j {
            let x = get(a, i);
            let y = get(a, j);
            set(a, i, y);
            set(a, j, x);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut width = 2;
    while width <= n {
        let step = phase(T::from_f64(sign * core::f64::consts::TAU) / number(width));
        for start in (0..n).step_by(width) {
            let mut w = Complex::new(T::ONE, T::ZERO);
            for k in 0..width / 2 {
                let x = get(a, start + k);
                let y = get(a, start + k + width / 2) * w;
                set(a, start + k, x + y);
                set(a, start + k + width / 2, x - y);
                w = w * step;
            }
        }
        width *= 2;
    }
    if inverse {
        let scale = number::<T>(n);
        for x in a {
            *x = *x / scale;
        }
    }
}

/// Unnormalised transform, with positive sign for inverse.
pub(crate) fn transform<T: Float>(data: &mut [T], work: &mut [T], inverse: bool) {
    let n = data.len() / 2;
    if n.is_power_of_two() {
        radix(data, inverse);
        if inverse {
            for x in data {
                *x = *x * number(n);
            }
        }
        return;
    }
    let p = (2 * n - 1).next_power_of_two();
    let (a, b) = work.split_at_mut(2 * p);
    let b = b.get_mut(..2 * p).unwrap_or(&mut []);
    a.fill(T::ZERO);
    b.fill(T::ZERO);
    let sign = if inverse { 1.0 } else { -1.0 };
    for j in 0..n {
        // Reduce the square before float conversion for accurate f32 chirps.
        let angle =
            T::from_f64(sign * core::f64::consts::PI) * number((j * j) % (2 * n)) / number(n);
        let w = phase(angle);
        set(a, j, get(data, j) * w);
        let conjugate = Complex::new(w.re, -w.im);
        set(b, j, conjugate);
        if j > 0 {
            set(b, p - j, conjugate);
        }
    }
    radix(a, false);
    radix(b, false);
    for j in 0..p {
        set(a, j, get(a, j) * get(b, j));
    }
    radix(a, true);
    for j in 0..n {
        let angle =
            T::from_f64(sign * core::f64::consts::PI) * number((j * j) % (2 * n)) / number(n);
        set(data, j, get(a, j) * phase(angle));
    }
}
