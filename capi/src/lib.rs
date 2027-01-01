//! C99 bindings with caller-owned buffers. See docs/c-api.md.
use core::mem::{align_of, size_of};
use core::ptr::NonNull;
use ricemath_sht::Error;

#[macro_use]
mod bindings;
#[macro_use]
mod extra;

/// Checked scalar number forms.
pub mod number_forms;

/// Single precision exports.
pub mod f32_api;
/// Double precision exports.
pub mod f64_api;

/// A read-only buffer. Length counts elements.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Input<T> {
    /// First element, or null for an empty buffer.
    pub ptr: *const T,
    /// Number of elements.
    pub len: usize,
}

/// A writable buffer. Length counts initialized elements.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Output<T> {
    /// First element, or null for an empty buffer.
    pub ptr: *mut T,
    /// Number of elements.
    pub len: usize,
}

impl<T> Input<T> {
    unsafe fn slice<'a>(self) -> &'a [T] {
        let ptr = if self.len == 0 {
            NonNull::dangling().as_ptr()
        } else {
            self.ptr
        };
        // SAFETY: The export checked the range; the caller guarantees live initialized storage.
        unsafe { core::slice::from_raw_parts(ptr, self.len) }
    }
}

impl<T> Output<T> {
    unsafe fn slice_mut<'a>(self) -> &'a mut [T] {
        let ptr = if self.len == 0 {
            NonNull::dangling().as_ptr()
        } else {
            self.ptr
        };
        // SAFETY: The export checked the range and exclusive access.
        unsafe { core::slice::from_raw_parts_mut(ptr, self.len) }
    }
}

/// Ring grid. Kind: 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Grid {
    /// Ring family code.
    pub kind: i32,
    /// Number of rings.
    pub count: usize,
    /// Number of longitudes. Ignored by `ring_weights`.
    pub longitudes: usize,
}

impl Grid {
    fn convert(self) -> Result<ricemath_sht::Grid, Fault> {
        use ricemath_sht::Rings;
        let rings = match self.kind {
            0 => Rings::GaussLegendre(self.count),
            1 => Rings::ClenshawCurtis(self.count),
            2 => Rings::Fejer(self.count),
            3 => Rings::DriscollHealy(self.count),
            _ => {
                return Err(Fault {
                    kind: 1,
                    name: "grid",
                    reason: "unknown ring kind".into(),
                });
            }
        };
        Ok(ricemath_sht::Grid {
            rings,
            longitudes: self.longitudes,
        })
    }
}

/// Optional error detail. Text is UTF-8 with a trailing zero.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Detail {
    /// Status code.
    pub kind: i32,
    /// Argument name.
    pub argument: [u8; 32],
    /// Error rule.
    pub reason: [u8; 128],
}

impl Default for Detail {
    fn default() -> Self {
        Self {
            kind: 0,
            argument: [0; 32],
            reason: [0; 128],
        }
    }
}

#[derive(Debug)]
struct Fault {
    kind: i32,
    name: &'static str,
    reason: std::borrow::Cow<'static, str>,
}

impl Fault {
    fn length(name: &'static str, expected: usize, found: usize) -> Self {
        Self {
            kind: 2,
            name,
            reason: format!("length {found}, expected {expected}").into(),
        }
    }
    fn overflow(name: &'static str) -> Self {
        Self {
            kind: 3,
            name,
            reason: "the value does not fit".into(),
        }
    }
}

impl From<Error> for Fault {
    fn from(error: Error) -> Self {
        match error {
            Error::InvalidInput { name, reason } => Self {
                kind: 1,
                name,
                reason: reason.into(),
            },
            Error::Length {
                name,
                expected,
                found,
            } => Self::length(name, expected, found),
            Error::Overflow { function } => Self::overflow(function),
            _ => Self {
                kind: 5,
                name: "",
                reason: "internal error".into(),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Region {
    start: usize,
    end: usize,
    mutable: bool,
}

fn region<T>(
    ptr: *const T,
    len: usize,
    name: &'static str,
    mutable: bool,
) -> Result<Region, Fault> {
    let start = ptr.addr();
    if len != 0 && ptr.is_null() {
        return Err(Fault {
            kind: 4,
            name,
            reason: "must not be null".into(),
        });
    }
    if len != 0 && start & (align_of::<T>() - 1) != 0 {
        return Err(Fault {
            kind: 1,
            name,
            reason: "pointer must be aligned".into(),
        });
    }
    let bytes = len
        .checked_mul(size_of::<T>())
        .filter(|n| isize::try_from(*n).is_ok())
        .ok_or_else(|| Fault::overflow(name))?;
    let end = start
        .checked_add(bytes)
        .ok_or_else(|| Fault::overflow(name))?;
    Ok(Region {
        start,
        end,
        mutable,
    })
}

fn disjoint(regions: &[Region]) -> Result<(), Fault> {
    for (i, a) in regions.iter().enumerate() {
        for b in regions.iter().skip(i + 1) {
            if (a.mutable || b.mutable)
                && a.start < a.end
                && b.start < b.end
                && a.start < b.end
                && b.start < a.end
            {
                return Err(Fault {
                    kind: 1,
                    name: "buffers",
                    reason: "mutable buffers must not overlap".into(),
                });
            }
        }
    }
    Ok(())
}

unsafe fn finish(run: impl FnOnce() -> Result<(), Fault>, detail: *mut Detail) -> i32 {
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(run)).unwrap_or(Err(Fault {
            kind: 5,
            name: "",
            reason: "internal panic".into(),
        }));
    let Err(fault) = outcome else {
        return 0;
    };
    // Invalid detail storage cannot receive an error report.
    if !detail.is_null() && region(detail, 1, "detail", true).is_ok() {
        let mut report = Detail {
            kind: fault.kind,
            ..Detail::default()
        };
        for (slot, byte) in report.argument.iter_mut().zip(fault.name.bytes()) {
            *slot = byte;
        }
        for (slot, byte) in report.reason.iter_mut().zip(fault.reason.bytes()) {
            *slot = byte;
        }
        // SAFETY: The caller supplies live detail storage. Its address and alignment were checked.
        unsafe { detail.write(report) };
    }
    fault.kind
}

fn report_pointer(detail: *mut Detail, buffers: &[Result<Region, Fault>]) -> *mut Detail {
    let Ok(report) = region(detail, usize::from(!detail.is_null()), "detail", true) else {
        return core::ptr::null_mut();
    };
    for buffer in buffers.iter().filter_map(|r| r.as_ref().ok()) {
        if report.start < buffer.end && buffer.start < report.end && buffer.start < buffer.end {
            return core::ptr::null_mut();
        }
    }
    detail
}

/// Exact input ratio for C number forms. A zero denominator is an input error.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Ratio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator.
    pub den: i64,
}

impl Ratio {
    fn real(self, name: &'static str) -> Result<f64, Fault> {
        use ricemath_sht::ExactNumber;
        let invalid = || Fault {
            kind: 1,
            name,
            reason: "denominator must be nonzero; integral input must fit f64 exactly".into(),
        };
        if self.den == 0 {
            return Err(invalid());
        }
        let num = i128::from(self.num);
        let den = i128::from(self.den);
        if num % den == 0 {
            let magnitude = (num / den).unsigned_abs();
            let bits = 128 - magnitude.leading_zeros();
            if bits > 53 + magnitude.trailing_zeros() {
                return Err(invalid());
            }
        }
        (self.num, self.den).to_f64().ok_or_else(invalid)
    }
}
