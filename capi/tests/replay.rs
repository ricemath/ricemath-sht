//! All oracle fixtures replayed against direct Rust calls.
#[cfg(test)]
#[path = "support/mod.rs"]
mod support;
#[cfg(test)]
mod f64_replay {
    use super::support;
    use ricemath_sht_capi::f64_api::*;
    type Real = f64;
    include!("support/replay.rs");
}
#[cfg(test)]
mod f32_replay {
    use super::support;
    use ricemath_sht_capi::f32_api::*;
    use ricemath_sht_capi::f32_api::{
        rm_sht_equal_area_rings_f32 as rm_sht_equal_area_rings,
        rm_sht_gauss_legendre_rings_f32 as rm_sht_gauss_legendre_rings,
        rm_sht_legendre_column_f32 as rm_sht_legendre_column,
        rm_sht_legendre_value_f32 as rm_sht_legendre_value, rm_sht_polar_f32 as rm_sht_polar,
        rm_sht_power_spectrum_f32 as rm_sht_power_spectrum,
        rm_sht_ring_weights_f32 as rm_sht_ring_weights, rm_sht_rotate_f32 as rm_sht_rotate,
        rm_sht_spin_value_f32 as rm_sht_spin_value, rm_sht_synthesis_at_f32 as rm_sht_synthesis_at,
        rm_sht_wigner_d_f32 as rm_sht_wigner_d,
    };
    type Real = f32;
    include!("support/replay.rs");
}
