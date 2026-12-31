"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator uses mpmath at 50 digits: recurrences, sums over factorials for the Wigner
functions, and exact integrals for the ring weights.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import platform
import random
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from typing import Any

import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
OUT_VECTOR = ROOT / "tests" / "fixtures" / "vector.tsv"
# Rust-only families: other language bindings replay values.tsv and do not know these yet.
VECTOR_FUNCTIONS = ("vector_gradient", "vector_curl", "laplacian_scalar", "smooth_factor")
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 50
FOUR_PI = 4 * mp.pi


def nodes() -> None:
    """Rows of the Gauss-Legendre rings: count; cosines from north to south, then weights."""
    for n in (1, 2, 3, 4, 7, 16, 33, 64):
        z = []
        for guess in sorted(np.polynomial.legendre.leggauss(n)[0], reverse=True):
            x = mp.mpf(float(guess))
            for _ in range(5):
                x -= legendre(n, x)[0] / legendre(n, x)[1]
            z.append(x)
        w = [2 / ((1 - x * x) * legendre(n, x)[1] ** 2) for x in z]
        row("gauss_legendre_rings", [n], [float(v) for v in [*z, *w]], scale="1.0")


def legendre(n: int, x: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Give P_n(x) and its derivative."""
    a, b = mp.mpf(1), x
    for k in range(2, n + 1):
        a, b = b, ((2 * k - 1) * x * b - (k - 1) * a) / k
    return b, n * (a - x * b) / (1 - x * x)


def column(m: int, top: int, x: mp.mpf) -> list[mp.mpf]:
    """Give the orthonormal functions for l = m to top at one x, with the sign (-1)^m."""
    start = mp.sqrt((2 * m + 1) / FOUR_PI)
    for k in range(1, m + 1):
        start *= -mp.sqrt(mp.mpf(2 * k - 1) / (2 * k)) * mp.sqrt(1 - x * x)
    out = [start, mp.sqrt(2 * m + 3) * x * start]
    for k in range(m + 2, top + 1):
        a = mp.sqrt(mp.mpf(4 * k * k - 1) / (k * k - m * m))
        b = mp.sqrt(mp.mpf((k - 1) ** 2 - m * m) / (4 * (k - 1) ** 2 - 1))
        out.append(a * (x * out[-1] - b * out[-2]))
    return out[: top - m + 1]


def functions() -> None:
    """Rows of legendre_column (m, top, x) and legendre_value (m, degree, x)."""
    for x in (0.0, 0.25, -0.75, 0.9990234375, 1.0):
        for m in (0, 1, 2, 5):
            values = [float(v) for v in column(m, 12, mp.mpf(x))]
            row("legendre_column", [m, 12, x], values, scale="1.0")
        for m, top in ((0, 1024), (1000, 1024), (0, 4096), (1, 4096), (1000, 4096), (3000, 4096)):
            if abs(x) == 1.0 and m:
                continue
            last = column(m, top, mp.mpf(x))[-2:]
            if abs(last[-1]) > mp.mpf(10) ** -290:
                size = repr(float(mp.hypot(*last)))
                row("legendre_value", [m, top, x], float(last[-1]), scale=size)


def coefficients(top: int, seed: int) -> dict[tuple[int, int], complex]:
    """Give coefficients of a real map: for m = 0 they are real."""
    chance = random.Random(seed)
    out = {}
    for m in range(top + 1):
        for degree in range(m, top + 1):
            re, im = chance.randint(-64, 64) / 32, chance.randint(-64, 64) / 32
            out[degree, m] = complex(re, im if m else 0.0)
    return out


def flat(a: dict[tuple[int, int], complex]) -> list[float]:
    """Give the parts in the order of the library: m by m, l rises."""
    return [float(p) for v in a.values() for p in (v.real, v.imag)]


def maps() -> None:
    """Rows of synthesis_at: top degree, longitude, cosine of colatitude, a_lm; the value."""
    for top in (0, 1, 4, 9):
        a = coefficients(top, top)
        for x in (0.5, -0.875, 1.0):
            columns = [column(m, top, mp.mpf(x)) for m in range(top + 1)]
            for phi in (0.0, 1.25, -2.5):
                total = mp.mpf(0)
                for (degree, m), v in a.items():
                    term = mp.re(mp.mpc(v) * mp.expj(m * mp.mpf(phi))) * columns[m][degree - m]
                    total += term * (2 if m else 1)
                size = repr(max(1.0, float(sum(abs(v) for v in a.values()))))
                row("synthesis_at", [top, phi, x, flat(a)], float(total), scale=size)
        power = [
            float(
                sum(abs(v) ** 2 * (2 if m else 1) for (k, m), v in a.items() if k == degree)
                / (2 * degree + 1)
            )
            for degree in range(top + 1)
        ]
        row("power_spectrum", [top, flat(a)], power, scale=repr(max(1.0, *power)))


def rings() -> None:
    """Rows of ring_weights: grid, count. Exact integrals of P_0, P_1, ... fix the weights."""
    for n in (2, 3, 8, 13):
        angles = {
            "clenshaw_curtis": [mp.mpf(j) / (n - 1) for j in range(n)],
            "fejer": [(2 * mp.mpf(j) + 1) / (2 * n) for j in range(n)],
            "driscoll_healy": [mp.mpf(j) / n for j in range(n)],
        }
        for name, turns in angles.items():
            a = mp.matrix(n, n)
            for k in range(n):
                for j, t in enumerate(turns):
                    a[k, j] = mp.legendre(k, mp.cospi(t))
            w = mp.lu_solve(a, mp.matrix([2] + [0] * (n - 1)))
            row("ring_weights", [name, n], [float(v) for v in w], scale="1.0")


def small_d(degree: int, a: int, b: int, beta: mp.mpf) -> mp.mpf:
    """Give the Wigner function d^l_(a b)(beta) from the sum over factorials."""
    f, total = mp.factorial, mp.mpf(0)
    for s in range(max(0, b - a), min(degree + b, degree - a) + 1):
        under = f(degree + b - s) * f(s) * f(a - b + s) * f(degree - a - s)
        wave = mp.cos(beta / 2) ** (2 * degree + b - a - 2 * s) * mp.sin(beta / 2) ** (
            a - b + 2 * s
        )
        total += (-1) ** (a - b + s) * wave / under
    return total * mp.sqrt(f(degree + a) * f(degree - a) * f(degree + b) * f(degree - b))


def rotations() -> None:
    """Rows of wigner_d (degree, beta; row a from -l to l, then b) and rotate (top, angles, a)."""
    for degree in (0, 1, 2, 5):
        for beta in (0.0, 0.5, 2.25):
            span = range(-degree, degree + 1)
            values = [float(small_d(degree, a, b, mp.mpf(beta))) for a in span for b in span]
            row("wigner_d", [degree, beta], values, scale="1.0")
    for top, (alpha, beta, gamma) in ((3, (0.5, 1.25, -0.75)), (5, (0.0, 2.0, 1.0))):
        a = coefficients(top, 20 + top)
        out = {}
        for degree, m in a:
            total = mp.mpc(0)
            for k in range(-degree, degree + 1):
                v = mp.mpc(a[degree, abs(k)])
                v = v if k >= 0 else (-1) ** k * mp.conj(v)
                turn = mp.expj(-(m * mp.mpf(alpha) + k * mp.mpf(gamma)))
                total += turn * small_d(degree, m, k, mp.mpf(beta)) * v
            out[degree, m] = total
        size = repr(float(sum(abs(v) for v in a.values())))
        row("rotate", [top, alpha, beta, gamma, flat(a)], flat(out), scale=size)


def spins() -> None:
    """Rows of spin_value (spin, m, degree, theta) and equal_area_rings (n_side)."""
    for spin in (-2, -1, 0, 1, 2):
        for degree in (2, 3, 7):
            for m in (-2, 0, 1, 2):
                for theta in (0.0, 0.75, 2.5):
                    v = small_d(degree, m, -spin, mp.mpf(theta))
                    v *= (-1) ** spin * mp.sqrt((2 * degree + 1) / FOUR_PI)
                    row("spin_value", [spin, m, degree, theta], float(v), scale="1.0")
    for n in (1, 2, 4):
        found = []
        for i in range(1, 4 * n):
            near = min(i, 4 * n - i)
            if near < n:
                z, count, shift = 1 - Fraction(near**2, 3 * n * n), 4 * near, Fraction(1, 2)
            else:
                z, count = Fraction(4, 3) - Fraction(2 * near, 3 * n), 4 * n
                shift = Fraction((near - n + 1) % 2, 2)
            z = z if near == i else -z
            found += [float(z), count, float(2 * mp.pi * float(shift) / count)]
        row("equal_area_rings", [n], found, scale="1.0")


def polar() -> None:
    """Rows of polar: re, im, var re, var im, covariance; amplitude, u, phase, u."""
    for re, im in ((3.0, 4.0), (-2.0, 0.5), (0.0, -7.0), (-1.5, -1.5)):
        for a, b, c in ((0.25, 0.25, 0.0), (0.5, 0.125, 0.125), (0.0, 0.0625, 0.0)):
            size = mp.sqrt(mp.mpf(re) ** 2 + mp.mpf(im) ** 2)
            spreads = []
            for f in (lambda x, y: mp.sqrt(x * x + y * y), lambda x, y: mp.arg(mp.mpc(x, y))):
                dx, dy = mp.diff(f, (re, im), (1, 0)), mp.diff(f, (re, im), (0, 1))
                spreads.append(float(mp.sqrt(a * dx**2 + b * dy**2 + 2 * c * dx * dy)))
            value = [float(size), spreads[0], float(mp.arg(mp.mpc(re, im))), spreads[1]]
            row("polar", [re, im, a, b, c], value)


def equal_area_pixels(n: int) -> list[tuple[Any, Any]]:
    """Give the (theta, phi) of each pixel of the equal-area grid, from the north."""
    out = []
    for i in range(1, 4 * n):
        near = min(i, 4 * n - i)
        if near < n:
            z, count, shift = 1 - Fraction(near**2, 3 * n * n), 4 * near, Fraction(1, 2)
        else:
            z, count = Fraction(4, 3) - Fraction(2 * near, 3 * n), 4 * n
            shift = Fraction((near - n + 1) % 2, 2)
        z = z if near == i else -z
        for j in range(count):
            phi = 2 * mp.pi * (mp.mpf(shift.numerator) / shift.denominator + j) / count
            out.append((mp.acos(mp.mpf(z.numerator) / z.denominator), phi))
    return out


def real_ylm(degree: int, m: int) -> Callable[[Any, Any], Any]:
    """Give the real field of one coefficient 1: Y_l0, or 2 Re Y_lm for m > 0."""
    if m == 0:
        return lambda t, p: mp.re(mp.spherharm(degree, 0, t, p))
    return lambda t, p: 2 * mp.re(mp.spherharm(degree, m, t, p))


def _sin_times_dtheta(f: Callable[[Any, Any], Any]) -> Callable[[Any, Any], Any]:
    """Give sin(theta) times the theta derivative of f, with f bound."""
    return lambda x, y: mp.sin(x) * mp.diff(f, (x, y), (1, 0))


def vectors() -> None:
    """Make rows of the vector, Laplacian and smoothing functions.

    Rows are vector_gradient, vector_curl, laplacian_scalar (l, m, n_side, radius) and
    smooth_factor (l, radius, sigma). They use derivatives of mpmath harmonics only.
    """
    radius = mp.mpf("1.5")
    for degree, m in ((1, 0), (1, 1), (2, 1), (3, 2), (3, 0)):
        f = real_ylm(degree, m)
        north, east, curl_n, curl_e, lap = [], [], [], [], []
        for t, p in equal_area_pixels(2):
            d_t = mp.diff(f, (t, p), (1, 0))
            d_p = mp.diff(f, (t, p), (0, 1)) / mp.sin(t)
            north.append(float(-d_t / radius))
            east.append(float(d_p / radius))
            curl_n.append(float(d_p / radius))
            curl_e.append(float(d_t / radius))
            sin_t = mp.sin(t)
            inner = _sin_times_dtheta(f)
            lap_t = mp.diff(inner, (t, p), (1, 0)) / sin_t
            lap.append(float((lap_t + mp.diff(f, (t, p), (0, 2)) / sin_t**2) / radius**2))
        args = [degree, m, 2, "1.5"]
        row("vector_gradient", args, north + east, scale="1.0")
        row("vector_curl", args, curl_n + curl_e, scale="1.0")
        row("laplacian_scalar", args, lap, scale="1.0")
    for degree in (0, 1, 4, 9):
        for sigma in (0.0, 0.25, 0.75):
            factor = mp.exp(-degree * (degree + 1) * mp.mpf(sigma) ** 2 / (2 * radius**2))
            row("smooth_factor", [degree, "1.5", sigma], float(factor), scale="1.0")


GROUPS = (nodes, functions, maps, rings, rotations, spins, polar, vectors)


def write_errors() -> None:
    """Write domain errors from the published argument rules, without calling the crate."""
    path = OUT.parent / "errors.tsv"
    cases = [
        ("legendre_value", "2;1;0.25", "degree"),
        ("legendre_value", "0;2;2.0", "cosine"),
        ("legendre_value", "0;2;-2.0", "cosine"),
        ("legendre_value", "0;2;nan", "cosine"),
        ("spin_value", "3;0;2;0.5", "spin"),
        ("spin_value", "0;3;2;0.5", "m"),
    ]
    lines = [
        "# generator: tools/oracle/gen_fixtures.py; spec/legendre.yaml and spec/spin_value.yaml input rules",
        "function\targs\terror\tvalue\tscale",
        *(f"{name}\t{args}\tInvalidInput:{argument}\t\t" for name, args, argument in cases),
    ]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    manifest = OUT.parent / "MANIFEST"
    replaced = {path.relative_to(ROOT).as_posix(), Path(__file__).relative_to(ROOT).as_posix()}
    kept = [line for line in manifest.read_text(encoding="utf-8").splitlines()
            if line.startswith("#") or line.split()[-1] not in replaced]
    for source, count in ((path, len(cases)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(source.read_bytes()).hexdigest()
        kept.append(f"{digest} {count} {source.relative_to(ROOT)}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = (
        f"Python {platform.python_version()}, mpmath {mp.__version__}, numpy {np.__version__}"
    )
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    extra = [r for r in ROWS if r.split("\t")[0] in VECTOR_FUNCTIONS]
    base = [r for r in ROWS if r.split("\t")[0] not in VECTOR_FUNCTIONS]
    OUT.write_text("\n".join(head + base) + "\n", encoding="utf-8")
    OUT_VECTOR.write_text("\n".join(head + extra) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in (
        (OUT, len(base)),
        (OUT_VECTOR, len(extra)),
        (Path(__file__).resolve(), 0),
    ):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    if "--errors-only" not in sys.argv:
        main()
    write_errors()
