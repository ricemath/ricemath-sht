"""Write tests/fixtures/wigner.tsv and refresh the MANIFEST: python3 -I tools/oracle/gen_wigner.py.

Run it after tools/oracle/gen_fixtures.py. It makes the reference values of the Wigner 3j symbols,
the Clebsch-Gordan coefficients and the Gaunt coefficients.

Method: the Racah sum, the closed form that follows from the definition of the symbol as the
coupling of three angular momenta. Small degrees use exact integers and rationals (the value is
a sign times the square root of a rational). Large degrees use mpmath with enough digits for the
cancellation in the alternating sum. The Gaunt rows are also checked against a numerical integral
of three spherical harmonics. No route calls the crate and the file shares no code with it.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list items
by a comma.

Rows:
- w3j_exact: j1;j2;j3;m1;m2;m3 and the value `+n/d` or `-n/d`: sign times sqrt(n/d), exact.
- w3j_big: the same arguments and the value as a float (degrees up to 1000).
- w3j_all: j1;j2;m1;m2 and the values for every allowed j3, in order, as floats.
- cg: j1;m1;j2;m2;j;m and the Clebsch-Gordan coefficient.
- gaunt: l1;l2;l3;m1;m2;m3 and the integral of the three harmonics over the sphere.
"""

import hashlib
import platform
import random
from collections.abc import Callable, Iterator
from fractions import Fraction
from math import factorial
from pathlib import Path
from typing import Any

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "wigner.tsv"
MANIFEST = ROOT / "tests" / "fixtures" / "MANIFEST"
Key = tuple[int, int, int, int, int, int]
Num = Any  # an mpmath number (mpmath has no usable type for pyright)
ROWS: list[str] = []
DIGITS = 900


def row(function: str, args: list[object], value: Any, scale: str = "1.0") -> None:
    """Add one row."""
    text = ";".join(str(a) for a in args)
    if isinstance(value, list):
        value = ",".join(repr(float(v)) for v in value)
    elif not isinstance(value, str):
        value = repr(float(value))
    ROWS.append(f"{function}\t{text}\t\t{value}\t{scale}")


def allowed(key: Key) -> bool:
    """Tell if the triangle rule, the sum of orders and the order limits hold."""
    j1, j2, j3, m1, m2, m3 = key
    return (
        m1 + m2 + m3 == 0
        and abs(j1 - j2) <= j3 <= j1 + j2
        and abs(m1) <= j1
        and abs(m2) <= j2
        and abs(m3) <= j3
    )


def terms(key: Key, one: Any, fact: Callable[[int], Any]) -> Iterator[Any]:
    """Yield the terms of the Racah sum, from the first non-zero term."""
    j1, j2, j3, m1, m2, _ = key
    lo = max(0, j2 - j3 - m1, j1 - j3 + m2)
    hi = min(j1 + j2 - j3, j1 - m1, j2 + m2)
    k = lo
    denom = (
        fact(k)
        * fact(j3 - j2 + k + m1)
        * fact(j3 - j1 + k - m2)
        * fact(j1 + j2 - j3 - k)
        * fact(j1 - k - m1)
        * fact(j2 - k + m2)
    )
    term = (-1) ** k * one / denom
    while True:
        yield term
        if k >= hi:
            return
        up = (j1 + j2 - j3 - k) * (j1 - k - m1) * (j2 - k + m2)
        down = (k + 1) * (j3 - j2 + k + m1 + 1) * (j3 - j1 + k - m2 + 1)
        term = -term * up / down
        k += 1


def exact(key: Key) -> tuple[int, Fraction]:
    """Return the sign and the square of the symbol as exact integers and rationals."""
    j1, j2, j3, m1, m2, m3 = key
    if not allowed(key):
        return 0, Fraction(0)
    total = sum(terms(key, Fraction(1), factorial), Fraction(0))
    delta = Fraction(
        factorial(j1 + j2 - j3) * factorial(j1 - j2 + j3) * factorial(-j1 + j2 + j3),
        factorial(j1 + j2 + j3 + 1),
    )
    prod = 1
    for j, m in ((j1, m1), (j2, m2), (j3, m3)):
        prod *= factorial(j + m) * factorial(j - m)
    sign = (-1) ** ((j1 - j2 - m3) % 2) * (1 if total > 0 else -1 if total < 0 else 0)
    return sign, delta * prod * total * total


class Big:
    """Racah sums with mpmath: factorials are cached as floats of high precision."""

    def __init__(self) -> None:
        """Start an empty cache; the caller sets the precision."""
        self.cache: dict[int, Num] = {}

    def fact(self, n: int) -> Num:
        """Give the factorial n! with DIGITS digits."""
        if n not in self.cache:
            self.cache[n] = mp.factorial(n)
        return self.cache[n]

    def w3j(self, key: Key) -> Num:
        """Give the symbol as an mpmath number; 0 for a forbidden combination."""
        j1, j2, j3, m1, m2, m3 = key
        if not allowed(key):
            return mp.mpf(0)
        total = mp.fsum(terms(key, mp.mpf(1), self.fact))
        f = self.fact
        delta = (
            f(j1 + j2 - j3) * f(j1 - j2 + j3) * f(-j1 + j2 + j3) / f(j1 + j2 + j3 + 1)
        )
        prod = mp.mpf(1)
        for j, m in ((j1, m1), (j2, m2), (j3, m3)):
            prod *= f(j + m) * f(j - m)
        return (-1) ** ((j1 - j2 - m3) % 2) * mp.sqrt(delta * prod) * total


def exact_rows(rng: random.Random) -> None:
    """Rows of exact values: random allowed combinations with degrees up to 8."""
    seen: set[tuple[int, ...]] = set()
    while len(seen) < 240:
        j1, j2 = rng.randint(0, 8), rng.randint(0, 8)
        j3 = rng.randint(abs(j1 - j2), j1 + j2)
        m1, m2 = rng.randint(-j1, j1), rng.randint(-j2, j2)
        key = (j1, j2, j3, m1, m2, -m1 - m2)
        if abs(key[5]) > j3 or key in seen:
            continue
        sign, square = exact(key)
        seen.add(key)
        if sign == 0:
            continue
        sym = "+" if sign > 0 else "-"
        row("w3j_exact", list(key), f"{sym}{square.numerator}/{square.denominator}")


def big_rows(big: Big, rng: random.Random) -> None:
    """Rows of single values at large degrees, and the rows that fill every j3."""
    singles = [
        (1000, 1000, 1000, 0, 0, 0),
        (1000, 1000, 1998, 3, -3, 0),
        (1000, 900, 150, 400, -250, -150),
        (700, 400, 500, -120, 90, 30),
        (512, 512, 512, 100, -37, -63),
        (1000, 1, 1000, 999, 0, -999),
        (300, 300, 300, 0, 0, 0),
        (1000, 1000, 2000, 1000, 1000, -2000),
        (1000, 1000, 1000, 600, -700, 100),
    ]
    for key in singles:
        row("w3j_big", list(key), big.w3j(key))
    for _ in range(12):
        j1, j2 = rng.randint(20, 400), rng.randint(20, 400)
        j3 = rng.randint(abs(j1 - j2), j1 + j2)
        m1, m2 = rng.randint(-j1, j1), rng.randint(-j2, j2)
        if abs(m1 + m2) <= j3:
            row(
                "w3j_big",
                [j1, j2, j3, m1, m2, -m1 - m2],
                big.w3j((j1, j2, j3, m1, m2, -m1 - m2)),
            )
    fills = [
        (3, 3, 1, -1),
        (5, 5, 2, -2),
        (6, 2, 6, -1),
        (12, 7, 0, 0),
        (40, 40, 12, -30),
        (300, 120, 17, -90),
        (600, 600, 5, 140),
        (1000, 20, 300, -10),
        (1000, 1000, 0, 0),
    ]
    for j1, j2, m1, m2 in fills:
        lo, hi = max(abs(j1 - j2), abs(m1 + m2)), j1 + j2
        values = [big.w3j((j1, j2, j3, m1, m2, -m1 - m2)) for j3 in range(lo, hi + 1)]
        row("w3j_all", [j1, j2, m1, m2], values)


def cg_value(big: Big, key: Key) -> Num:
    """Give the Clebsch-Gordan coefficient (j1, m1, j2, m2, j, m) with the 3j symbol."""
    j1, m1, j2, m2, j, m = key
    if m1 + m2 != m:
        return mp.mpf(0)
    return (
        (-1) ** ((j1 - j2 + m) % 2)
        * mp.sqrt(2 * j + 1)
        * big.w3j((j1, j2, j, m1, m2, -m))
    )


def cg_rows(big: Big, rng: random.Random) -> None:
    """Rows of Clebsch-Gordan coefficients, all with m = m1 + m2."""
    for _ in range(60):
        j1, j2 = rng.randint(0, 30), rng.randint(0, 30)
        j = rng.randint(abs(j1 - j2), j1 + j2)
        m1, m2 = rng.randint(-j1, j1), rng.randint(-j2, j2)
        if abs(m1 + m2) <= j:
            row(
                "cg",
                [j1, m1, j2, m2, j, m1 + m2],
                cg_value(big, (j1, m1, j2, m2, j, m1 + m2)),
            )
    for key in ((200, 17, 150, -40, 300, -23), (500, -250, 500, 100, 600, -150)):
        row("cg", list(key), cg_value(big, key))


def gaunt_value(big: Big, key: Key) -> Num:
    """Give the integral of Y(l1,m1) Y(l2,m2) Y(l3,m3) over the sphere, with 3j symbols."""
    l1, l2, l3, *_ = key
    if not allowed(key) or (l1 + l2 + l3) % 2:
        return mp.mpf(0)
    root = mp.sqrt(mp.mpf((2 * l1 + 1) * (2 * l2 + 1) * (2 * l3 + 1)) / (4 * mp.pi))
    return root * big.w3j((l1, l2, l3, 0, 0, 0)) * big.w3j(key)


def gaunt_integral(key: Key) -> Num:
    """Integrate the same product by quadrature of Legendre functions (no 3j symbol)."""
    l1, l2, l3, m1, m2, m3 = key
    if m1 + m2 + m3 != 0:
        return mp.mpf(0)

    def norm(deg: int, order: int) -> Num:
        ratio = mp.factorial(deg - order) / mp.factorial(deg + order)
        return mp.sqrt((2 * deg + 1) / (4 * mp.pi) * ratio)

    def f(x: Num) -> Num:
        value = 1
        for deg, order in ((l1, m1), (l2, m2), (l3, m3)):
            value *= norm(deg, abs(order)) * mp.legenp(deg, abs(order), x, type=2)
            if order < 0:
                value *= (-1) ** abs(order)
        return value

    return 2 * mp.pi * mp.quad(f, mp.linspace(-1, 1, 5))


def gaunt_rows(big: Big, rng: random.Random) -> None:
    """Rows of Gaunt coefficients; the small ones are checked against the integral."""
    count = 0
    while count < 70:
        l1, l2 = rng.randint(0, 40), rng.randint(0, 40)
        l3 = rng.randint(abs(l1 - l2), l1 + l2)
        m1, m2 = rng.randint(-l1, l1), rng.randint(-l2, l2)
        if abs(m1 + m2) > l3:
            continue
        key = (l1, l2, l3, m1, m2, -m1 - m2)
        value = gaunt_value(big, key)
        if max(l1, l2) <= 5:
            with mp.workdps(30):
                assert abs(gaunt_integral(key) - value) < mp.mpf(10) ** -20, key
        row("gaunt", list(key), value)
        count += 1
    for key in (
        (1000, 1000, 1000, 0, 0, 0),
        (1000, 1000, 1500, 40, -30, -10),
        (800, 300, 700, -500, 20, 480),
    ):
        row("gaunt", list(key), gaunt_value(big, key))


def main() -> None:
    """Make the rows, write the file and refresh the lines of the MANIFEST."""
    rng = random.Random(20261224)
    big = Big()
    exact_rows(rng)
    with mp.workdps(DIGITS):
        big_rows(big, rng)
        cg_rows(big, rng)
        gaunt_rows(big, rng)
    made_with = f"Python {platform.python_version()}, mpmath {mp.__version__}"
    head = [
        f"# generator: tools/oracle/gen_wigner.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = []
    for line in MANIFEST.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            lines.append(line)
            continue
        _, count, name = line.split(None, 2)
        if name.endswith(("wigner.tsv", "gen_wigner.py")):
            continue
        digest = hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {name}")
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    MANIFEST.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
