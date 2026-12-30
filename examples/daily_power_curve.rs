//! Example of daily work: how strong a gravity anomaly map is at each size of pattern.
//!
//! Run: `cargo run --offline --example daily_power_curve`.

use ricemath_sht::{Complex, coefficient_index, power_spectrum};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let top = 2;
    let mut a = [Complex::new(0.0_f64, 0.0); 6];
    // The coefficients are in mGal. Degree 1 order 0 is 3, degree 2 order 1 is 1 + 2i.
    for (l, m, value) in [
        (1, 0, Complex::new(3.0, 0.0)),
        (2, 1, Complex::new(1.0, 2.0)),
    ] {
        if let Some(slot) = a.get_mut(coefficient_index(top, l, m)?) {
            *slot = value;
        }
    }
    let mut c = [0.0_f64; 3];
    power_spectrum(&a, top, &mut c)?;
    let mut out = std::io::stdout().lock();
    for (l, value) in c.iter().enumerate() {
        writeln!(out, "degree {l}: power = {value:.4} mGal^2")?;
    }
    Ok(())
}
