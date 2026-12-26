//! Tests of the user pages: the quick start of README.md and the page check.

use ricemath_sht::gauss_legendre_rings;

#[test]
fn quick_start_prints() {
    let (mut z, mut w) = ([0.0_f64; 2], [0.0_f64; 2]);
    gauss_legendre_rings(&mut z, &mut w).unwrap();
    println!("z = {:?}", z);
    println!("w = {:?}", w);
}
