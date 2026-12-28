// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_sht.h.

import CRiceMathSht

/// A complex number.
public struct Complex<T: BinaryFloatingPoint & Sendable>: Sendable, Equatable {
    /// The real part.
    public var re: T
    /// The imaginary part.
    public var im: T

    /// Make a complex number.
    public init(re: T, im: T) {
        self.re = re
        self.im = im
    }
}

/// The variance of the real part, the variance of the imaginary part and the covariance.
public struct ComplexVariance<T: BinaryFloatingPoint & Sendable>: Sendable, Equatable {
    /// The variance of the real part.
    public var re: T
    /// The variance of the imaginary part.
    public var im: T
    /// The covariance of the real part and the imaginary part.
    public var covariance: T

    /// Make a variance.
    public init(re: T, im: T, covariance: T) {
        self.re = re
        self.im = im
        self.covariance = covariance
    }
}

/// The result of `polar`: an amplitude and a phase, each with a standard deviation.
public struct PolarResult<T: BinaryFloatingPoint & Sendable>: Sendable, Equatable {
    /// The amplitude.
    public var amplitude: T
    /// The standard deviation of the amplitude.
    public var amplitudeStdDev: T
    /// The phase in radians.
    public var phase: T
    /// The standard deviation of the phase in radians.
    public var phaseStdDev: T

    /// Make a result.
    public init(amplitude: T, amplitudeStdDev: T, phase: T, phaseStdDev: T) {
        self.amplitude = amplitude
        self.amplitudeStdDev = amplitudeStdDev
        self.phase = phase
        self.phaseStdDev = phaseStdDev
    }
}

/// A grid of rings on the sphere.
public struct Grid: Sendable, Equatable {
    /// The family of the rings.
    public enum Family: Int32, Sendable {
        /// Gauss-Legendre rings.
        case gaussLegendre = 0
        /// Clenshaw-Curtis rings.
        case clenshawCurtis = 1
        /// Fejer rings.
        case fejer = 2
        /// Driscoll-Healy rings.
        case driscollHealy = 3
    }

    /// The family of the rings.
    public var family: Family
    /// The number of rings.
    public var count: Int
    /// The number of samples on each ring.
    public var longitudes: Int

    /// Make a grid.
    public init(family: Family, count: Int, longitudes: Int) {
        self.family = family
        self.count = count
        self.longitudes = longitudes
    }
}

/// The kind of an error.
public enum ShtErrorKind: Int32, Sendable {
    /// The input is not valid.
    case invalid = 1
    /// A buffer has the wrong length.
    case length = 2
    /// A size or an address range overflows.
    case overflow = 3
    /// A buffer that is not empty is null.
    case nullBuffer = 4
    /// The library failed inside.
    case `internal` = 5
}

/// The error of a rejected call.
public struct ShtError: Error, Sendable, Equatable {
    /// The kind of the error.
    public var kind: ShtErrorKind
    /// The name of the argument that the library rejected.
    public var argument: String
    /// The reason.
    public var reason: String
}

func shtAlloc<C>(_ values: [C]) -> UnsafeMutablePointer<C> {
    let pointer = UnsafeMutablePointer<C>.allocate(capacity: max(values.count, 1))
    values.withUnsafeBufferPointer { buffer in
        if let start = buffer.baseAddress {
            pointer.initialize(from: start, count: buffer.count)
        }
    }
    return pointer
}

func shtRead<C>(_ pointer: UnsafeMutablePointer<C>, _ count: Int) -> [C] {
    Array(UnsafeBufferPointer(start: pointer, count: count))
}

private func shtText<B>(_ bytes: inout B) -> String {
    withUnsafeBytes(of: &bytes) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func shtCheck(_ status: Int32, _ detail: rm_sht_detail) throws {
    if status == 0 {
        return
    }
    var copy = detail
    let kind = ShtErrorKind(rawValue: status) ?? .internal
    throw ShtError(kind: kind, argument: shtText(&copy.argument), reason: shtText(&copy.reason))
}
