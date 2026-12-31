//! Example of daily work: the mean temperature of the Earth from three rings of stations.
//!
//! Run: `cargo run --offline --example daily_mean_temperature`.

use ricemath_sht::gauss_legendre_rings;
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let (mut z, mut w) = ([0.0_f64; 3], [0.0_f64; 3]);
    gauss_legendre_rings(&mut z, &mut w)?;
    // The mean temperature of each ring of stations, in kelvin, from north to south.
    let kelvin = [250.0_f64, 300.0, 280.0];
    let mut sum = 0.0;
    for (weight, t) in w.iter().zip(kelvin) {
        sum += weight * t;
    }
    // The weights of the rings add up to 2: divide by 2 to get the mean over the sphere.
    let mut out = std::io::stdout().lock();
    writeln!(out, "mean temperature = {:.3} K", sum / 2.0)?;
    Ok(())
}
