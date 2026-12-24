"""Spherical harmonic transforms with independent sample uncertainties.

Angles are in radians. Complex coefficients use order first, then degree.
All calculations use the Rust f64 implementation through the C library.
Scalar degrees are at most 16384. Spin degrees and n_side are at most 4096.
Wigner matrices and rotations have degrees at most 1024.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass

from ._ffi import ShtError, ShtOverflowError, bounded, call

__version__ = "0.1.0"
MAX_DEGREE = 16384
_MAX_SPIN_DEGREE = 4096
StdDev = float | Sequence[float]
Result = list[float] | list[complex] | list[list[float]] | list[list[complex] | list[list[float]]]


@dataclass(frozen=True)
class Grid:
    """Ring family, ring count and number of longitudes per ring.

    Families: gauss_legendre, clenshaw_curtis, fejer and driscoll_healy.
    """

    rings: str
    count: int
    longitudes: int = 0


def _std(std_dev: StdDev) -> list[float]:
    return [float(std_dev)] if isinstance(std_dev, (int, float)) else list(std_dev)


def gauss_legendre_rings(count: int) -> list[list[float]]:
    """Return dimensionless cosines and weights. Invalid counts raise ShtError.

    >>> gauss_legendre_rings(1)
    [[0.0], [2.0]]
    """
    bounded(count, "count", 65535)
    r = call("gauss_legendre_rings", cosines=count, weights=count)
    return [r["cosines"], r["weights"]]


def legendre_column(m: int, cosine: float, count: int) -> list[float]:
    """Return dimensionless degrees m through m+count-1, at most 16384.

    Invalid inputs raise ShtError.

    >>> len(legendre_column(0, 0.5, 3))
    3
    """
    bounded(m, "m", MAX_DEGREE)
    bounded(count, "count", MAX_DEGREE + 1)
    return call("legendre_column", m=m, cosine=cosine, out=count)["out"]


def legendre_value(m: int, degree: int, x: float) -> float:
    """Return one dimensionless Legendre value at degree at most 16384.

    Invalid degrees or x raise ShtError.

    >>> round(legendre_value(0, 0, 0.0), 6)
    0.282095
    """
    return call("legendre_value", m=m, degree=degree, x=x, out=1)["out"][0]


def ring_weights(rings: Grid) -> list[list[float]]:
    """Return dimensionless cosines and weights. Invalid rings raise ShtError.

    >>> ring_weights(Grid('gauss_legendre', 1))
    [[0.0], [2.0]]
    """
    bounded(rings.count, "count", 65535)
    r = call("ring_weights", rings=rings, cosines=rings.count, weights=rings.count)
    return [r["cosines"], r["weights"]]


def coefficient_index(top: int, l: int, m: int) -> int:
    """Return the integer index in order-first storage, with top at most 16384.

    Invalid degrees raise ShtError.

    >>> coefficient_index(2, 2, 1)
    4
    """
    return call("coefficient_index", top=top, l=l, m=m, out=1)["out"][0]


def grid_scratch_len(grid: Grid, top: int) -> int:
    """Return the number of f64 work slots, with top at most 16384.

    Invalid grids or degrees raise ShtError.

    >>> grid_scratch_len(Grid('gauss_legendre', 1, 1), 0)
    26
    """
    return call("grid_scratch_len", grid=grid, top=top, out=1)["out"][0]


def synthesis_at(
    coefficients: Sequence[complex], top: int, longitude: float, cosine: float
) -> float:
    """Return one real sample, in coefficient units. Longitude is in radians.

    The top degree is at most 16384. Invalid inputs raise ShtError.
    >>> synthesis_at([0j], 0, 0.0, 0.5)
    0.0
    """
    return call(
        "synthesis_at",
        coefficients=coefficients,
        top=top,
        longitude=longitude,
        cosine=cosine,
        out=1,
    )["out"][0]


def synthesis(
    coefficients: Sequence[complex], top: int, grid: Grid, std_dev: StdDev | None = None
) -> Result:
    """Return a real map in coefficient units, or [map, standard uncertainties].

    The top degree is at most 16384.
    Independent input errors give exact linear variances. Invalid inputs raise ShtError.
    >>> synthesis([0j], 0, Grid('gauss_legendre', 1, 1))
    [0.0]
    """
    n = grid.count * grid.longitudes
    fields = {
        "coefficients": coefficients,
        "top": top,
        "grid": grid,
        "map": n,
        "scratch": grid_scratch_len(grid, top),
    }
    if std_dev is None:
        return call("synthesis", **fields)["map"]
    r = call("synthesis_u", **fields, std_dev=_std(std_dev), uncertainty=n)
    return [r["map"], r["uncertainty"]]


def analysis(map: Sequence[float], grid: Grid, top: int, std_dev: StdDev | None = None) -> Result:
    """Return complex coefficients in map units, or [coefficients, variance triples].

    The top degree is at most 16384.
    Triples are var(Re), var(Im), covariance. Independent errors give exact variances.
    Invalid inputs raise ShtError.
    >>> analysis([0.0], Grid('gauss_legendre', 1, 1), 0)
    [0j]
    """
    scratch = grid_scratch_len(grid, top)
    n = (top + 1) * (top + 2) // 2
    fields = {
        "map": map,
        "grid": grid,
        "top": top,
        "coefficients": n,
        "scratch": scratch,
    }
    if std_dev is None:
        return call("analysis", **fields)["coefficients"]
    r = call("analysis_u", **fields, std_dev=_std(std_dev), variance=n)
    return [r["coefficients"], r["variance"]]


def wigner_d(l: int, beta: float) -> list[float]:
    """Return a dimensionless row-major Wigner matrix. Beta is in radians.

    The degree is at most 1024. Invalid degree or angle raises ShtError.
    >>> wigner_d(0, 0.0)
    [1.0]
    """
    bounded(l, "l", 1024)
    return call("wigner_d", l=l, beta=beta, out=(2 * l + 1) ** 2)["out"]


def rotate(
    coefficients: Sequence[complex],
    top: int,
    alpha: float,
    beta: float,
    gamma: float,
    std_dev: StdDev | None = None,
) -> Result:
    """Return rotated coefficients, or [coefficients, variance triples]. Angles are radians.

    The top degree is at most 1024.
    Units are unchanged. Errors of samples are independent; variances are exact.
    Invalid inputs raise ShtError. The input list is unchanged.
    >>> rotate([1+0j], 0, 0.0, 0.0, 0.0)
    [(1+0j)]
    """
    bounded(top, "top", 1024)
    fields = {
        "coefficients": len(coefficients),
        "coefficients_init": coefficients,
        "top": top,
        "alpha": alpha,
        "beta": beta,
        "gamma": gamma,
        "scratch": (2 * top + 1) ** 2 + 2 * (top + 1),
    }
    if std_dev is None:
        return call("rotate", **fields)["coefficients"]
    r = call("rotate_u", **fields, std_dev=_std(std_dev), uncertainty=len(coefficients))
    return [r["coefficients"], r["uncertainty"]]


def power_spectrum(
    coefficients: Sequence[complex], top: int, std_dev: StdDev | None = None
) -> Result:
    """Return power in squared coefficient units, or [power, uncertainty, noise bias].

    The top degree is at most 16384.
    Uses first derivatives for uncertainty and exact additive noise bias.
    Invalid inputs raise ShtError.
    >>> power_spectrum([1+0j], 0)
    [1.0]
    """
    bounded(top, "top", MAX_DEGREE)
    fields = {"coefficients": coefficients, "top": top, "out": top + 1}
    if std_dev is None:
        return call("power_spectrum", **fields)["out"]
    r = call(
        "power_spectrum_u",
        **fields,
        std_dev=_std(std_dev),
        uncertainty=top + 1,
        noise_bias=top + 1,
    )
    return [r["out"], r["uncertainty"], r["noise_bias"]]


def spin_column(spin: int, m: int, theta: float, count: int) -> list[float]:
    """Return dimensionless spin values from degree max(abs(m), abs(spin)).

    The last degree is at most 4096. Theta is in radians.

    Invalid inputs raise ShtError.
    >>> len(spin_column(0, 0, 0.5, 3))
    3
    """
    bounded(count, "count", _MAX_SPIN_DEGREE + 1)
    return call("spin_column", spin=spin, m=m, theta=theta, out=count)["out"]


def spin_value(spin: int, m: int, degree: int, theta: float) -> float:
    """Return a dimensionless spin value without longitude. Theta is in radians.

    The degree is from max(abs(m), abs(spin)) through 4096.

    Invalid inputs raise ShtError.
    >>> round(spin_value(0, 0, 0, 0.5), 6)
    0.282095
    """
    return call("spin_value", spin=spin, m=m, degree=degree, theta=theta, out=1)["out"][0]


def equal_area_rings(n_side: int) -> list[float]:
    """Return flat triples of cosine, pixel count and first longitude (radians).

    n_side is from 1 through 4096. Invalid n_side raises ShtError.
    >>> len(equal_area_rings(1))
    9
    """
    equal_area_pixels(n_side)
    return call("equal_area_rings", n_side=n_side, out=3 * (4 * n_side - 1))["out"]


def equal_area_pixels(n_side: int) -> int:
    """Return the integer pixel count 12*n_side**2, with n_side from 1 through 4096.

    Invalid n_side raises ShtError.

    >>> equal_area_pixels(1)
    12
    """
    return call("equal_area_pixels", n_side=n_side, out=1)["out"][0]


def spin_scratch_len(top: int) -> int:
    """Return the integer number of spin work slots. Overflow raises ShtOverflowError.

    >>> spin_scratch_len(1)
    8
    """
    return call("spin_scratch_len", top=top, out=1)["out"][0]


def spin_coefficient_index(top: int, l: int, m: int) -> int:
    """Return the integer index for signed order m, with top at most 4096.

    Invalid degrees raise ShtError.

    >>> spin_coefficient_index(1, 0, 0)
    1
    """
    return call("spin_coefficient_index", top=top, l=l, m=m, out=1)["out"][0]


def spin_synthesis(
    spin: int,
    coefficients: Sequence[complex],
    top: int,
    n_side: int,
    std_dev: StdDev | None = None,
) -> Result:
    """Return complex pixels in coefficient units, or [pixels, variance triples].

    The top degree is at most 4096. n_side is from 1 through 4096.
    Independent errors give exact linear variances. Invalid inputs raise ShtError.
    >>> len(spin_synthesis(0, [0j], 0, 1))
    12
    """
    bounded(top, "top", _MAX_SPIN_DEGREE)
    n = equal_area_pixels(n_side)
    fields = {
        "spin": spin,
        "coefficients": coefficients,
        "top": top,
        "n_side": n_side,
        "map": n,
        "scratch": spin_scratch_len(top),
    }
    if std_dev is None:
        return call("spin_synthesis", **fields)["map"]
    r = call("spin_synthesis_u", **fields, std_dev=_std(std_dev), variance=n)
    return [r["map"], r["variance"]]


def spin_analysis(
    spin: int,
    map: Sequence[complex],
    n_side: int,
    top: int,
    std_dev: StdDev | None = None,
) -> Result:
    """Return complex coefficients in map units, or [coefficients, variance triples].

    The top degree is at most 4096. n_side is from 1 through 4096.
    Independent errors give exact linear variances. Invalid inputs raise ShtError.
    >>> spin_analysis(0, [0j]*12, 1, 0)
    [0j]
    """
    bounded(top, "top", _MAX_SPIN_DEGREE)
    equal_area_pixels(n_side)
    n = (top + 1) ** 2
    fields = {
        "spin": spin,
        "map": map,
        "n_side": n_side,
        "top": top,
        "coefficients": n,
        "scratch": spin_scratch_len(top),
    }
    if std_dev is None:
        return call("spin_analysis", **fields)["coefficients"]
    r = call("spin_analysis_u", **fields, std_dev=_std(std_dev), variance=n)
    return [r["coefficients"], r["variance"]]


def spin_analysis_refined(
    spin: int, map: Sequence[complex], n_side: int, top: int, iterations: int
) -> list[complex]:
    """Return coefficients after residual correction, in map units.

    The top degree is at most 4096. n_side is from 1 through 4096.
    Invalid inputs raise ShtError. No uncertainty path is defined in Rust.
    >>> spin_analysis_refined(0, [0j]*12, 1, 0, 1)
    [0j]
    """
    bounded(top, "top", _MAX_SPIN_DEGREE)
    n = equal_area_pixels(n_side)
    return call(
        "spin_analysis_refined",
        spin=spin,
        map=map,
        n_side=n_side,
        top=top,
        iterations=iterations,
        coefficients=(top + 1) ** 2,
        residual=n,
        delta=(top + 1) ** 2,
        scratch=spin_scratch_len(top),
    )["coefficients"]


def polar(value: complex, variance: Sequence[float]) -> list[float]:
    """Return amplitude, its uncertainty, phase and its uncertainty (angles in radians).

    Uses first derivatives. Invalid variance or a value zero within its uncertainty
    raises ShtError. Variance is [var(Re), var(Im), covariance], in squared input units.
    >>> polar(3+4j, [0.01, 0.01, 0.0])[:2]
    [5.0, 0.1]
    """
    if len(variance) != 3:
        msg = "length"
        raise ShtError(msg, "variance", "must have three values")
    return call("polar", value=value, variance=variance, out=1)["out"][0]


def synthesis_u(coefficients: Sequence[complex], std_dev: StdDev, top: int, grid: Grid) -> Result:
    """Return [real map, standard uncertainty], in coefficient units.

    This is synthesis with required std_dev. The top degree is at most 16384.
    Invalid inputs raise ShtError.
    >>> synthesis_u([0j], 0.0, 0, Grid('gauss_legendre', 1, 1))
    [[0.0], [0.0]]
    """
    return synthesis(coefficients, top, grid, std_dev)


def analysis_u(map: Sequence[float], std_dev: StdDev, grid: Grid, top: int) -> Result:
    """Return [coefficients, variance triples], in map units and squared map units.

    This is analysis with required std_dev. The top degree is at most 16384.
    Invalid inputs raise ShtError.
    >>> analysis_u([0.0], 0.0, Grid('gauss_legendre', 1, 1), 0)
    [[0j], [[0.0, 0.0, 0.0]]]
    """
    return analysis(map, grid, top, std_dev)


def rotate_u(
    coefficients: Sequence[complex],
    std_dev: StdDev,
    top: int,
    alpha: float,
    beta: float,
    gamma: float,
) -> Result:
    """Return [coefficients, variance triples]. Angles are radians; units are unchanged.

    This is rotate with required std_dev. The top degree is at most 1024.
    Invalid inputs raise ShtError.
    >>> rotate_u([1+0j], 0.0, 0, 0.0, 0.0, 0.0)[0]
    [(1+0j)]
    """
    return rotate(coefficients, top, alpha, beta, gamma, std_dev)


def power_spectrum_u(coefficients: Sequence[complex], std_dev: StdDev, top: int) -> Result:
    """Return [power, uncertainty, noise bias], all in squared coefficient units.

    This is power_spectrum with required std_dev. The top degree is at most 16384.
    Invalid inputs raise ShtError.
    >>> power_spectrum_u([1+0j], 0.0, 0)
    [[1.0], [0.0], [0.0]]
    """
    return power_spectrum(coefficients, top, std_dev)


def spin_synthesis_u(
    spin: int, coefficients: Sequence[complex], std_dev: StdDev, top: int, n_side: int
) -> Result:
    """Return [complex pixels, variance triples], in input units and squared units.

    This is spin_synthesis with required std_dev. The top degree is at most 4096.
    Invalid inputs raise ShtError.
    >>> len(spin_synthesis_u(0, [0j], 0.0, 0, 1)[0])
    12
    """
    return spin_synthesis(spin, coefficients, top, n_side, std_dev)


def spin_analysis_u(
    spin: int, map: Sequence[complex], std_dev: StdDev, n_side: int, top: int
) -> Result:
    """Return [coefficients, variance triples], in map units and squared map units.

    This is spin_analysis with required std_dev. The top degree is at most 4096.
    Invalid inputs raise ShtError.
    >>> spin_analysis_u(0, [0j]*12, 0.0, 1, 0)
    [[0j], [[0.0, 0.0, 0.0]]]
    """
    return spin_analysis(spin, map, n_side, top, std_dev)


__all__ = [
    "MAX_DEGREE",
    "Grid",
    "ShtError",
    "ShtOverflowError",
    "analysis",
    "analysis_u",
    "coefficient_index",
    "equal_area_pixels",
    "equal_area_rings",
    "gauss_legendre_rings",
    "grid_scratch_len",
    "legendre_column",
    "legendre_value",
    "polar",
    "power_spectrum",
    "power_spectrum_u",
    "ring_weights",
    "rotate",
    "rotate_u",
    "spin_analysis",
    "spin_analysis_refined",
    "spin_analysis_u",
    "spin_coefficient_index",
    "spin_column",
    "spin_scratch_len",
    "spin_synthesis",
    "spin_synthesis_u",
    "spin_value",
    "synthesis",
    "synthesis_at",
    "synthesis_u",
    "wigner_d",
]
