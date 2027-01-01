"""Spherical harmonic transforms with independent sample uncertainties.

Angles are in radians. Complex coefficients use order first, then degree.
Calculations use the Rust f64, f32 or checked ratio form through the C library.
Scalar degrees are at most 16384. Spin degrees and n_side are at most 4096.
Wigner matrices and rotations have degrees at most 1024.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass
from typing import TYPE_CHECKING, cast

from ._ffi import ShtError, ShtOverflowError, bounded, call
from ._number_forms import EXPLICIT as _EXPLICIT
from ._numbers import Real
from ._numbers import explicit_f32 as _explicit_f32

__version__ = "0.1.0"
MAX_DEGREE = 16384
_MAX_SPIN_DEGREE = 4096
StdDev = Real | Sequence[Real]
Result = list[float] | list[complex] | list[list[float]] | list[list[complex] | list[list[float]]]


@dataclass(frozen=True)
class Grid:
    """Ring family, ring count and number of longitudes per ring.

    Families: gauss_legendre, clenshaw_curtis, fejer and driscoll_healy.
    """

    rings: str
    count: int
    longitudes: int = 0


def _std(std_dev: StdDev) -> list[Real]:
    return (
        list(cast("Sequence[Real]", std_dev))
        if hasattr(std_dev, "__iter__")
        else [cast("Real", std_dev)]
    )


def gauss_legendre_rings(count: int) -> list[list[float]]:
    """Return dimensionless cosines and weights. Invalid counts raise ShtError.

    >>> gauss_legendre_rings(1)
    [[0.0], [2.0]]
    """
    bounded(count, "count", 65535)
    r = call("gauss_legendre_rings", cosines=count, weights=count)
    return [r["cosines"], r["weights"]]


def legendre_column(m: int, cosine: Real, count: int) -> list[float]:
    """Return dimensionless degrees m through m+count-1, at most 16384.

    Invalid inputs raise ShtError.

    >>> len(legendre_column(0, 0.5, 3))
    3
    """
    bounded(m, "m", MAX_DEGREE)
    bounded(count, "count", MAX_DEGREE + 1)
    return call("legendre_column", m=m, cosine=cosine, out=count)["out"]


def legendre_value(m: int, degree: int, x: Real) -> float:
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
    coefficients: Sequence[complex], top: int, longitude: Real, cosine: Real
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


def analysis(map: Sequence[Real], grid: Grid, top: int, std_dev: StdDev | None = None) -> Result:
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


def wigner_d(l: int, beta: Real) -> list[float]:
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
    alpha: Real,
    beta: Real,
    gamma: Real,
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


def spin_column(spin: int, m: int, theta: Real, count: int) -> list[float]:
    """Return dimensionless spin values from degree max(abs(m), abs(spin)).

    The last degree is at most 4096. Theta is in radians.

    Invalid inputs raise ShtError.
    >>> len(spin_column(0, 0, 0.5, 3))
    3
    """
    bounded(count, "count", _MAX_SPIN_DEGREE + 1)
    return call("spin_column", spin=spin, m=m, theta=theta, out=count)["out"]


def spin_value(spin: int, m: int, degree: int, theta: Real) -> float:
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


def polar(value: complex, variance: Sequence[Real]) -> list[float]:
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


def analysis_u(map: Sequence[Real], std_dev: StdDev, grid: Grid, top: int) -> Result:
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
    alpha: Real,
    beta: Real,
    gamma: Real,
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


_MAX_VECTOR_DEGREE = 1023


def vector_work_len(top: int, n_side: int) -> int:
    """Return the number of complex work slots of the vector functions.

    >>> vector_work_len(1, 1)
    32
    """
    return call("vector_work_len", top=top, n_side=n_side, out=1)["out"][0]


def _vector_fields(top: int, n_side: int) -> dict[str, object]:
    bounded(top, "top", _MAX_SPIN_DEGREE)
    bounded(n_side, "n_side", _MAX_SPIN_DEGREE)
    return {
        "work": vector_work_len(top, n_side),
        "scratch": spin_scratch_len(top),
    }


def vector_synthesis(
    gradient: Sequence[complex],
    curl: Sequence[complex],
    top: int,
    radius: Real,
    n_side: int,
) -> list[list[float]]:
    """Return [north, east] wind parts on the equal-area pixels, in field units per radius unit.

    Radius is the sphere radius. Invalid inputs raise ShtError.
    >>> north, east = vector_synthesis([0j] * 3, [0j] * 3, 1, 1.0, 1)
    >>> len(north), len(east)
    (12, 12)
    """
    f = _vector_fields(top, n_side)
    r = call(
        "vector_synthesis",
        gradient=gradient,
        curl=curl,
        top=top,
        radius=radius,
        n_side=n_side,
        north=12 * n_side * n_side,
        east=12 * n_side * n_side,
        **f,
    )
    return [r["north"], r["east"]]


def gradient_field(
    coefficients: Sequence[complex], top: int, radius: Real, n_side: int
) -> list[list[float]]:
    """Return [north, east] of the gradient of a scalar field. Invalid inputs raise ShtError.

    >>> gradient_field([0j] * 3, 1, 1.0, 1)[0][0]
    0.0
    """
    f = _vector_fields(top, n_side)
    r = call(
        "gradient_field",
        coefficients=coefficients,
        top=top,
        radius=radius,
        n_side=n_side,
        north=12 * n_side * n_side,
        east=12 * n_side * n_side,
        **f,
    )
    return [r["north"], r["east"]]


def vector_analysis(
    north: Sequence[Real],
    east: Sequence[Real],
    n_side: int,
    top: int,
    radius: Real,
    iterations: int = 0,
) -> list[list[complex]]:
    """Return [gradient, curl] coefficients of a wind map. Plain call first, refinement after.

    Invalid inputs raise ShtError.
    >>> vector_analysis([0.0] * 12, [0.0] * 12, 1, 1, 1.0)[0][0]
    0j
    """
    f = _vector_fields(top, n_side)
    n = (top + 1) * (top + 2) // 2
    r = call(
        "vector_analysis",
        north=north,
        east=east,
        n_side=n_side,
        top=top,
        radius=radius,
        iterations=iterations,
        gradient=n,
        curl=n,
        **f,
    )
    return [r["gradient"], r["curl"]]


def _scalar_of_wind(
    name: str,
    north: Sequence[Real],
    east: Sequence[Real],
    n_side: int,
    top: int,
    radius: Real,
    iterations: int,
) -> list[complex]:
    f = _vector_fields(top, n_side)
    return call(
        name,
        north=north,
        east=east,
        n_side=n_side,
        top=top,
        radius=radius,
        iterations=iterations,
        out=(top + 1) * (top + 2) // 2,
        **f,
    )["out"]


def divergence(
    north: Sequence[Real],
    east: Sequence[Real],
    n_side: int,
    top: int,
    radius: Real,
    iterations: int = 0,
) -> list[complex]:
    """Return the coefficients of the divergence of a wind map. Invalid inputs raise ShtError.

    >>> abs(divergence([0.0] * 12, [0.0] * 12, 1, 1, 1.0)[0])
    0.0
    """
    return _scalar_of_wind("divergence", north, east, n_side, top, radius, iterations)


def vertical_curl(
    north: Sequence[Real],
    east: Sequence[Real],
    n_side: int,
    top: int,
    radius: Real,
    iterations: int = 0,
) -> list[complex]:
    """Return the coefficients of the vertical curl of a wind map. Invalid inputs raise ShtError.

    >>> abs(vertical_curl([0.0] * 12, [0.0] * 12, 1, 1, 1.0)[0])
    0.0
    """
    return _scalar_of_wind("vertical_curl", north, east, n_side, top, radius, iterations)


def _diagonal(
    name: str,
    coefficients: Sequence[complex],
    top: int,
    radius: Real,
    std_dev: StdDev | None,
    extra: dict[str, Real],
) -> Result:
    bounded(top, "top", _MAX_SPIN_DEGREE)
    fields = {
        "coefficients": len(coefficients),
        "coefficients_init": coefficients,
        "top": top,
        "radius": radius,
    } | extra
    if std_dev is None:
        return call(name, **fields)["coefficients"]
    r = call(name + "_u", **fields, std_dev=_std(std_dev), uncertainty=len(coefficients))
    return [r["coefficients"], r["uncertainty"]]


def laplacian(
    coefficients: Sequence[complex], top: int, radius: Real, std_dev: StdDev | None = None
) -> Result:
    """Return the Laplacian of a field, or [coefficients, variance triples] with std_dev.

    Each coefficient is multiplied by -l(l+1)/radius^2. The input list is unchanged.
    >>> abs(laplacian([0j, 1 + 0j, 0j], 1, 1.0)[1] + 2) < 1e-12
    True
    """
    return _diagonal("laplacian", coefficients, top, radius, std_dev, {})


def inverse_laplacian(
    coefficients: Sequence[complex], top: int, radius: Real, std_dev: StdDev | None = None
) -> Result:
    """Return the inverse Laplacian; degree 0 becomes zero. With std_dev the variances follow.

    >>> inverse_laplacian([1 + 0j, 2 + 0j, 0j], 1, 1.0)[0]
    0j
    """
    return _diagonal("inverse_laplacian", coefficients, top, radius, std_dev, {})


def gaussian_smooth(
    coefficients: Sequence[complex],
    top: int,
    radius: Real,
    sigma: Real,
    std_dev: StdDev | None = None,
) -> Result:
    """Return the field smoothed by a Gaussian of angular width sigma, in radians.

    >>> gaussian_smooth([1 + 0j, 0j, 0j], 1, 1.0, 0.0)[0]
    (1+0j)
    """
    return _diagonal("gaussian_smooth", coefficients, top, radius, std_dev, {"sigma": sigma})


def wigner_3j(j1: int, j2: int, j3: int, m1: int, m2: int, m3: int) -> float:
    """Return one Wigner 3j symbol. Forbidden combinations give 0; degrees may reach 2046.

    Invalid inputs raise ShtError.
    >>> round(wigner_3j(1, 1, 0, 0, 0, 0), 12)
    -0.57735026919
    """
    out = call("wigner_3j", j1=j1, j2=j2, j3=j3, m1=m1, m2=m2, m3=m3, out=1)
    return out["out"][0]


def wigner_3j_range(j1: int, j2: int, m1: int, m2: int) -> tuple[int, int]:
    """Return (smallest j3, number of j3 values) of the family.

    >>> wigner_3j_range(1, 1, 0, 0)
    (0, 3)
    """
    low, count = call("wigner_3j_range", j1=j1, j2=j2, m1=m1, m2=m2, out=2)["out"]
    return int(low), int(count)


def wigner_3j_all(j1: int, j2: int, m1: int, m2: int) -> tuple[int, list[float]]:
    """Return (smallest j3, symbols for every j3) with m3 = -m1 - m2.

    >>> wigner_3j_all(1, 1, 0, 0)[0]
    0
    """
    _, count = wigner_3j_range(j1, j2, m1, m2)
    r = call("wigner_3j_all", j1=j1, j2=j2, m1=m1, m2=m2, out=count, first=1)
    return int(r["first"][0]), r["out"]


def clebsch_gordan(j1: int, m1: int, j2: int, m2: int, j: int, m: int) -> float:
    """Return one Clebsch-Gordan coefficient. Invalid inputs raise ShtError.

    >>> round(clebsch_gordan(1, 0, 1, 0, 0, 0), 12)
    -0.57735026919
    """
    out = call("clebsch_gordan", j1=j1, m1=m1, j2=j2, m2=m2, j=j, m=m, out=1)
    return out["out"][0]


def gaunt(l1: int, l2: int, l3: int, m1: int, m2: int, m3: int) -> float:
    """Return the integral of three spherical harmonics. Odd l1+l2+l3 gives 0.

    >>> round(gaunt(0, 0, 0, 0, 0, 0), 12)
    0.282094791774
    """
    out = call("gaunt", l1=l1, l2=l2, l3=l3, m1=m1, m2=m2, m3=m3, out=1)
    return out["out"][0]


def mask_coupling(w: Sequence[Real], top: int) -> list[float]:
    """Return the (top+1)^2 coupling matrix, row l1 and column l2, of a mask spectrum w.

    Top is at most 1023. Invalid inputs raise ShtError.
    >>> mask_coupling([1.0, 0.0], 1)[0]
    0.07957747154594767
    """
    bounded(top, "top", 1023)
    return call("mask_coupling", w=w, top=top, out=(top + 1) ** 2)["out"]


def bin_matrix(m: Sequence[Real], top: int, edges: Sequence[int]) -> list[float]:
    """Return the binned matrix, one row and column for each bin between edges.

    >>> bin_matrix([1.0, 0.0, 0.0, 1.0], 1, [0, 1, 2])
    [1.0, 0.0, 0.0, 1.0]
    """
    bounded(top, "top", 1023)
    n = max(len(edges) - 1, 0)
    return call("bin_matrix", m=m, top=top, edges=edges, out=n * n)["out"]


def bin_spectrum(c: Sequence[Real], edges: Sequence[int]) -> list[float]:
    """Return the mean of c in each bin between edges.

    >>> bin_spectrum([1.0, 3.0], [0, 2])
    [2.0]
    """
    return call("bin_spectrum", c=c, edges=edges, out=max(len(edges) - 1, 0))["out"]


def decouple_work_len(n: int) -> int:
    """Return the number of f64 work slots of decouple.

    >>> decouple_work_len(3)
    18
    """
    return call("decouple_work_len", n=n, out=1)["out"][0]


def decouple(
    k: Sequence[Real], n: int, c: Sequence[Real], std_dev: StdDev | None = None
) -> Result:
    """Return the sky spectrum from binned matrix k and measured spectrum c.

    With std_dev the result is [spectrum, standard deviations]. A matrix that cannot be solved
    raises ShtError naming k; use wider bins.
    >>> decouple([2.0, 0.0, 0.0, 4.0], 2, [2.0, 4.0])
    [1.0, 1.0]
    """
    bounded(n, "n", 1023)
    work = decouple_work_len(n)
    if std_dev is None:
        return call("decouple", k=k, n=n, c=c, work=work, out=n)["out"]
    r = call(
        "decouple_u", k=k, n=n, c=c, std_dev=_std(std_dev), work=work, out=n, uncertainty=n
    )
    return [r["out"], r["uncertainty"]]


def apodised_cap(theta: Real, radius: Real, width: Real) -> float:
    """Return the cap mask at colatitude theta. Radius and width are in radians.

    >>> apodised_cap(0.0, 1.0, 0.2)
    1.0
    """
    return call("apodised_cap", theta=theta, radius=radius, width=width, out=1)["out"][0]


def apodised_cap_work_len(top: int) -> int:
    """Return the number of f64 work slots of apodised_cap_spectrum.

    >>> apodised_cap_work_len(0)
    66
    """
    return call("apodised_cap_work_len", top=top, out=1)["out"][0]


def apodised_cap_spectrum(radius: Real, width: Real, top: int) -> list[float]:
    """Return the power spectrum W(l), l = 0 through top (at most 2046), of a cap mask.

    >>> len(apodised_cap_spectrum(1.0, 0.2, 2))
    3
    """
    bounded(top, "top", 2046)
    work = apodised_cap_work_len(top)
    return call(
        "apodised_cap_spectrum", radius=radius, width=width, top=top, work=work, out=top + 1
    )["out"]


__all__ = [
    "MAX_DEGREE",
    "Grid",
    "ShtError",
    "ShtOverflowError",
    "analysis",
    "analysis_f32",
    "analysis_u",
    "apodised_cap",
    "apodised_cap_spectrum",
    "apodised_cap_work_len",
    "bin_matrix",
    "bin_matrix_f32",
    "bin_spectrum",
    "bin_spectrum_f32",
    "clebsch_gordan",
    "clebsch_gordan_f32",
    "coefficient_index",
    "decouple",
    "decouple_f32",
    "decouple_work_len",
    "divergence",
    "equal_area_pixels",
    "equal_area_rings",
    "equal_area_rings_f32",
    "gaunt",
    "gaunt_f32",
    "gauss_legendre_rings",
    "gauss_legendre_rings_f32",
    "gaussian_smooth",
    "gradient_field",
    "grid_scratch_len",
    "inverse_laplacian",
    "laplacian",
    "legendre_column",
    "legendre_value",
    "mask_coupling",
    "mask_coupling_f32",
    "polar",
    "polar_f32",
    "power_spectrum",
    "power_spectrum_f32",
    "power_spectrum_u",
    "ring_weights",
    "ring_weights_f32",
    "rotate",
    "rotate_u",
    "spin_analysis",
    "spin_analysis_f32",
    "spin_analysis_refined",
    "spin_analysis_refined_f32",
    "spin_analysis_u",
    "spin_coefficient_index",
    "spin_column",
    "spin_scratch_len",
    "spin_synthesis",
    "spin_synthesis_f32",
    "spin_synthesis_u",
    "spin_value",
    "synthesis",
    "synthesis_at",
    "synthesis_f32",
    "synthesis_u",
    "vector_analysis",
    "vector_synthesis",
    "vector_work_len",
    "vertical_curl",
    "wigner_3j",
    "wigner_3j_all",
    "wigner_3j_all_f32",
    "wigner_3j_f32",
    "wigner_3j_range",
    "wigner_d",
]


# The generated stub has the same signatures for the native f32 forms.
if TYPE_CHECKING:
    mask_coupling_f32 = mask_coupling
    bin_matrix_f32 = bin_matrix
    bin_spectrum_f32 = bin_spectrum
    decouple_f32 = decouple
    gauss_legendre_rings_f32 = gauss_legendre_rings
    ring_weights_f32 = ring_weights
    power_spectrum_f32 = power_spectrum
    equal_area_rings_f32 = equal_area_rings
    spin_synthesis_f32 = spin_synthesis
    spin_analysis_f32 = spin_analysis
    spin_analysis_refined_f32 = spin_analysis_refined
    synthesis_f32 = synthesis
    analysis_f32 = analysis
    polar_f32 = polar
    wigner_3j_f32 = wigner_3j
    wigner_3j_all_f32 = wigner_3j_all
    clebsch_gordan_f32 = clebsch_gordan
    gaunt_f32 = gaunt
else:
    for _name in _EXPLICIT:
        globals()[_name + "_f32"] = _explicit_f32(globals()[_name])
