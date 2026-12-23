//! Shared bitwise comparisons.
use ricemath_sht::{Complex, ComplexVariance, Error, Polar};
use ricemath_sht_capi::{Detail, Input, Output};

#[cfg(test)]
pub(crate) fn input<T>(data: &[T]) -> Input<T> {
    Input {
        ptr: data.as_ptr(),
        len: data.len(),
    }
}

#[cfg(test)]
pub(crate) fn output<T>(data: &mut [T]) -> Output<T> {
    Output {
        ptr: data.as_mut_ptr(),
        len: data.len(),
    }
}

#[cfg(test)]
pub(crate) trait Bits {
    fn bits(&self) -> Vec<u64>;
}
#[cfg(test)]
impl Bits for f64 {
    fn bits(&self) -> Vec<u64> {
        vec![self.to_bits()]
    }
}
#[cfg(test)]
impl Bits for f32 {
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(self.to_bits())]
    }
}
#[cfg(test)]
impl Bits for usize {
    fn bits(&self) -> Vec<u64> {
        vec![u64::try_from(*self).unwrap()]
    }
}
#[cfg(test)]
impl<T: Bits> Bits for Complex<T> {
    fn bits(&self) -> Vec<u64> {
        [self.re.bits(), self.im.bits()].concat()
    }
}
#[cfg(test)]
impl<T: Bits> Bits for ComplexVariance<T> {
    fn bits(&self) -> Vec<u64> {
        [self.re.bits(), self.im.bits(), self.covariance.bits()].concat()
    }
}
#[cfg(test)]
impl<T: Bits> Bits for Polar<T> {
    fn bits(&self) -> Vec<u64> {
        [
            self.amplitude.bits(),
            self.amplitude_std_dev.bits(),
            self.phase.bits(),
            self.phase_std_dev.bits(),
        ]
        .concat()
    }
}

#[cfg(test)]
pub(crate) fn bits<T: Bits>(a: &[T], b: &[T]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!(x.bits(), y.bits());
    }
}

#[cfg(test)]
pub(crate) fn check<T>(status: i32, detail: &Detail, expected: &Result<T, Error>) {
    match expected {
        Ok(_) => assert_eq!(status, 0),
        Err(error) => {
            let (kind, name) = match error {
                Error::InvalidInput { name, .. } => (1, *name),
                Error::Length { name, .. } => (2, *name),
                Error::Overflow { function } => (3, *function),
                _ => (5, ""),
            };
            assert_eq!(status, kind);
            assert_eq!(detail.kind, kind);
            let end = detail.argument.iter().position(|b| *b == 0).unwrap();
            assert_eq!(&detail.argument[..end], name.as_bytes());
        }
    }
}
