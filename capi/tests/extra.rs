//! The reference rows of the Wigner and mask fixtures, replayed through the C exports.
#[cfg(test)]
mod extra_cases {
    use ricemath_sht_capi::f32_api as single;
    use ricemath_sht_capi::f64_api::*;
    use ricemath_sht_capi::{Detail, Input, Output};

    const WIGNER: &str = include_str!("../../tests/fixtures/wigner.tsv");
    const MASKED: &str = include_str!("../../tests/fixtures/masked.tsv");

    /// The rows of one function: arguments and value.
    fn rows(text: &'static str, name: &str) -> Vec<(Vec<&'static str>, &'static str)> {
        text.lines()
            .skip(2)
            .filter_map(|l| {
                let c: Vec<&str> = l.split('\t').collect();
                (c[0] == name).then(|| (c[1].split(';').collect(), c[3]))
            })
            .collect()
    }

    fn ints(a: &[&str]) -> Vec<isize> {
        a.iter().map(|v| v.parse().unwrap()).collect()
    }

    fn list(text: &str) -> Vec<f64> {
        text.split(',').map(|v| v.parse().unwrap()).collect()
    }

    fn deg(v: isize) -> usize {
        usize::try_from(v).unwrap()
    }

    fn out<T>(v: &mut [T]) -> Output<T> {
        Output {
            ptr: v.as_mut_ptr(),
            len: v.len(),
        }
    }

    fn inp<T>(v: &[T]) -> Input<T> {
        Input {
            ptr: v.as_ptr(),
            len: v.len(),
        }
    }

    fn gaunt_c(a: &[isize]) -> f64 {
        let mut o = [0.0_f64];
        let args = GauntArgs {
            l1: deg(a[0]),
            l2: deg(a[1]),
            l3: deg(a[2]),
            m1: a[3],
            m2: a[4],
            m3: a[5],
            out: out(&mut o),
        };
        // SAFETY: The buffer is live and sized for one value.
        // SAFETY: The arguments point at live buffers that outlive the call.
        assert_eq!(unsafe { rm_sht_gaunt(args, core::ptr::null_mut()) }, 0);
        o[0]
    }

    #[test]
    fn single_and_clebsch_gordan_values_match_the_reference() {
        for (a, v) in rows(WIGNER, "w3j_big") {
            let a = ints(&a);
            let mut o = [0.0_f64];
            let args = Wigner3jArgs {
                j1: deg(a[0]),
                j2: deg(a[1]),
                j3: deg(a[2]),
                m1: a[3],
                m2: a[4],
                m3: a[5],
                out: out(&mut o),
            };
            // SAFETY: The buffer is live and sized for one value.
            // SAFETY: The arguments point at live buffers that outlive the call.
            assert_eq!(unsafe { rm_sht_wigner_3j(args, core::ptr::null_mut()) }, 0);
            assert!((o[0] - v.parse::<f64>().unwrap()).abs() <= 1e-14);
        }
        for (a, v) in rows(WIGNER, "cg") {
            let a = ints(&a);
            let mut o = [0.0_f32];
            let args = single::ClebschGordanArgs {
                j1: deg(a[0]),
                m1: a[1],
                j2: deg(a[2]),
                m2: a[3],
                j: deg(a[4]),
                m: a[5],
                out: out(&mut o),
            };
            // SAFETY: The buffer is live and sized for one value.
            assert_eq!(
                // SAFETY: The arguments point at live buffers that outlive the call.
                unsafe { single::rm_sht_clebsch_gordan_f32(args, core::ptr::null_mut()) },
                0
            );
            assert!((f64::from(o[0]) - v.parse::<f64>().unwrap()).abs() <= 1e-5);
        }
        for (a, v) in rows(WIGNER, "gaunt") {
            assert!((gaunt_c(&ints(&a)) - v.parse::<f64>().unwrap()).abs() <= 1e-14);
        }
    }

    #[test]
    fn families_match_the_reference() {
        for (a, v) in rows(WIGNER, "w3j_all") {
            let a = ints(&a);
            let want = list(v);
            let mut range = [0_usize; 2];
            let r = Wigner3jRangeArgs {
                j1: deg(a[0]),
                j2: deg(a[1]),
                m1: a[2],
                m2: a[3],
                out: out(&mut range),
            };
            // SAFETY: The buffer is live and holds two values.
            assert_eq!(
                // SAFETY: The arguments point at live buffers that outlive the call.
                unsafe { rm_sht_wigner_3j_range(r, core::ptr::null_mut()) },
                0
            );
            assert_eq!(range[1], want.len());
            let mut family = vec![0.0_f64; range[1]];
            let mut first = [0_usize];
            let f = Wigner3jAllArgs {
                j1: deg(a[0]),
                j2: deg(a[1]),
                m1: a[2],
                m2: a[3],
                out: out(&mut family),
                first: out(&mut first),
            };
            // SAFETY: The buffers are live and disjoint.
            // SAFETY: The arguments point at live buffers that outlive the call.
            assert_eq!(unsafe { rm_sht_wigner_3j_all(f, core::ptr::null_mut()) }, 0);
            assert_eq!(first[0], range[0]);
            assert!(
                family
                    .iter()
                    .zip(&want)
                    .all(|(g, w)| (g - w).abs() <= 1e-14)
            );
        }
    }

    #[test]
    fn mask_rows_match_the_reference() {
        for (a, v) in rows(MASKED, "mask_m") {
            let top: usize = a[0].parse().unwrap();
            let w = list(a[1]);
            let want = list(v);
            let mut m = vec![0.0_f64; want.len()];
            let args = MaskCouplingArgs {
                w: inp(&w),
                top,
                out: out(&mut m),
            };
            // SAFETY: The buffers are live and disjoint.
            assert_eq!(
                // SAFETY: The arguments point at live buffers that outlive the call.
                unsafe { rm_sht_mask_coupling(args, core::ptr::null_mut()) },
                0
            );
            assert!(m.iter().zip(&want).all(|(g, x)| (g - x).abs() <= 1e-12));
        }
        for (a, v) in rows(MASKED, "mask_solve") {
            let n: usize = a[0].parse().unwrap();
            let (k, c, want) = (list(a[1]), list(a[2]), list(v));
            let mut work = vec![0.0_f64; 2 * n * n];
            let mut x = vec![0.0_f64; n];
            let args = DecoupleArgs {
                k: inp(&k),
                n,
                c: inp(&c),
                work: out(&mut work),
                out: out(&mut x),
            };
            // SAFETY: The buffers are live and disjoint.
            // SAFETY: The arguments point at live buffers that outlive the call.
            assert_eq!(unsafe { rm_sht_decouple(args, core::ptr::null_mut()) }, 0);
            assert!(x.iter().zip(&want).all(|(g, w)| (g - w).abs() <= 1e-13));
        }
    }

    #[test]
    fn invalid_inputs_give_a_status_and_a_name() {
        let mut o = [7.0_f64];
        let mut detail = Detail::default();
        let args = GauntArgs {
            l1: 2000,
            l2: 1,
            l3: 1,
            m1: 0,
            m2: 0,
            m3: 0,
            out: out(&mut o),
        };
        // SAFETY: The buffers are live; the detail is writable.
        // SAFETY: The arguments point at live buffers that outlive the call.
        assert_eq!(unsafe { rm_sht_gaunt(args, &raw mut detail) }, 1);
        assert_eq!(&detail.argument[..2], b"l1");
        assert!((o[0] - 7.0).abs() < f64::EPSILON);
        let mut two = [0.0_f64; 2];
        let args = GauntArgs {
            l1: 1,
            out: out(&mut two),
            ..args
        };
        // SAFETY: The buffers are live; the detail is writable.
        // SAFETY: The arguments point at live buffers that outlive the call.
        assert_eq!(unsafe { rm_sht_gaunt(args, &raw mut detail) }, 2);
        let args = GauntArgs {
            out: Output {
                ptr: core::ptr::null_mut(),
                len: 1,
            },
            ..args
        };
        // SAFETY: A null buffer with a length is the case under test; no data is read.
        // SAFETY: The arguments point at live buffers that outlive the call.
        assert_eq!(unsafe { rm_sht_gaunt(args, core::ptr::null_mut()) }, 4);
    }
}
