//! Hand benchmark of synthesis. Run: `cargo test --release --test bench_synthesis -- --ignored --nocapture`.
//! It checks no time, so a busy machine cannot fail it.
use ricemath_sht::{Complex, Grid, Rings, synthesis};
use std::time::Instant;

#[test]
#[ignore = "hand benchmark"]
fn time_synthesis() {
    for top in [63_usize, 255, 1023, 4095] {
        let grid = Grid {
            rings: Rings::GaussLegendre(top + 1),
            longitudes: 2 * top + 1,
        };
        let a: Vec<Complex<f64>> = (0..(top + 1) * (top + 2) / 2)
            .map(|i| Complex::new(1.0 / (1.0 + f64::from(u32::try_from(i).unwrap())), 0.0))
            .collect();
        let mut map = vec![0.0_f64; (top + 1) * (2 * top + 1)];
        let mut scratch = vec![0.0_f64; grid.scratch_len(top).unwrap()];
        synthesis(&a, top, grid, &mut map, &mut scratch).unwrap();
        let reps = match top {
            63 => 40,
            255 => 5,
            _ => 1,
        };
        let runs = if top > 255 { 1 } else { 5 };
        let mut best = f64::MAX;
        for _ in 0..runs {
            let t = Instant::now();
            for _ in 0..reps {
                synthesis(&a, top, grid, &mut map, &mut scratch).unwrap();
            }
            best = best.min(t.elapsed().as_secs_f64() / f64::from(reps));
        }
        println!("synthesis top {top}: {:.3} ms", best * 1e3);
    }
}
