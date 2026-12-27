"""Write tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
It imports the oracle modules of tools/oracle/ (it does not change them) and draws the inputs
with a fixed seed. No route calls the crate. The file has the columns
function, a1..a6 (inputs; empty when unused), value (17 significant digits; a comma list for
a vector), scale (size for an error limit) and upstream (a value, or `-`).
"""

import importlib.util
import struct
import sys
from collections.abc import Sequence
from datetime import UTC, datetime
from pathlib import Path
from types import ModuleType

import mpmath as mp

try:
    import scipy
    import scipy.special as sp
except ImportError:
    scipy = None
    sp = None

ROOT = Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FIXTURES = ROOT / "tests" / "fixtures"


def load(name: str) -> ModuleType:
    """Import one oracle module from its file, without running its main."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def number(text: str) -> int | float | str:
    """Read an argument as an integer, a float or text."""
    for kind in (int, float):
        try:
            return kind(text)
        except ValueError:
            continue
    return text


def fixture_keys() -> set[tuple[object, ...]]:
    """Give every input row of tests/fixtures/*.tsv, rounded in both float types."""
    found: set[tuple[object, ...]] = set()
    for path in sorted(FIXTURES.glob("*.tsv")):
        for line in path.read_text(encoding="utf-8").splitlines()[2:]:
            c = line.split("\t")
            args = [number(a) for a in c[1].split(";")]
            found.add((c[0], *args))
            found.add((c[0], *(round32(a) for a in args)))
    return found


def round32(a: object) -> object:
    """Round a float to float32; keep other values."""
    if isinstance(a, float):
        return struct.unpack("f", struct.pack("f", a))[0]
    return a


def digits(v: object) -> str:
    """Give 17 significant digits."""
    return str(mp.nstr(v, 17, min_fixed=-30, max_fixed=30))


def joined(values: Sequence[object]) -> str:
    """Give a comma list of 17 digit values."""
    return ",".join(digits(v) for v in values)


def legendre_rows(
    gf: ModuleType,
) -> list[tuple[str, list[object], str, str, str]]:
    """Rows of legendre_value (m, degree, x): the main range, both ends of x, tiny values."""
    points = [
        (0, 37, 0.123),
        (5, 300, -0.31),
        (100, 2000, 0.77),
        (700, 3000, 0.0625),
        (4096, 4096, 0.5),
        (2, 4096, 0.9999990463256836),
        (0, 4096, -0.9999990463256836),
        (1500, 4096, 0.4),
        (3000, 4000, 0.3),
        (9, 12, 0.5),
    ]
    rows = []
    for m, top, x in points:
        col = gf.column(m, top, mp.mpf(x))
        up = "-"
        if sp is not None and top <= 40:
            norm = mp.sqrt(
                (2 * top + 1)
                / gf.FOUR_PI
                * mp.factorial(top - m)
                / mp.factorial(top + m)
            )
            up = repr(float(sp.lpmv(m, top, x)) * float(norm))
        rows.append(
            (
                "legendre_value",
                [m, top, x],
                digits(col[-1]),
                digits(mp.hypot(*(col[-2:] * 2)[:2])),
                up,
            )
        )
    return rows


def gauss_rows(gf: ModuleType) -> list[tuple[str, list[object], str, str, str]]:
    """Rows of gauss_legendre_rings (n): cosines north to south, then weights."""
    rows = []
    for n in (5, 11, 50, 129, 257):
        z = []
        for i in range(1, n + 1):
            x = mp.cos(mp.pi * (i - mp.mpf(1) / 4) / (n + mp.mpf(1) / 2))
            for _ in range(8):
                p, d = gf.legendre(n, x)
                x -= p / d
            z.append(x)
        w = [2 / ((1 - x * x) * gf.legendre(n, x)[1] ** 2) for x in z]
        rows.append(("gauss_legendre_rings", [n], joined([*z, *w]), "1.0", "-"))
    return rows


def ring_rows() -> list[tuple[str, list[object], str, str, str]]:
    """Rows of ring_weights (family, n): exact moments fix the weights."""
    rows = []
    for n in (4, 5, 10):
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
            rows.append(("ring_weights", [name, n], joined(list(w)), "1.0", "-"))
    return rows


def wigner_rows(gw: ModuleType) -> list[tuple[str, list[object], str, str, str]]:
    """Rows of wigner_3j: degrees above the fixtures, at the triangle ends."""
    state = 20261226

    def draw(low: int, high: int) -> int:
        """Give a number from low to high with a fixed linear congruential sequence."""
        nonlocal state
        state = (state * 6364136223846793005 + 1442695040888963407) % 2**64
        return low + (state >> 33) % (high - low + 1)

    rows = []
    while len(rows) < 30:
        j1, j2 = draw(9, 14), draw(0, 14)
        j3 = [abs(j1 - j2), j1 + j2, draw(abs(j1 - j2), j1 + j2)][draw(0, 2)]
        m1, m2 = draw(-j1, j1), draw(-j2, j2)
        key = (j1, j2, j3, m1, m2, -m1 - m2)
        if abs(key[5]) > j3 or not gw.allowed(key):
            continue
        sign, square = gw.exact(key)
        if sign != 0:
            val = sign * mp.sqrt(mp.mpf(square.numerator) / square.denominator)
            rows.append(("w3j", list(key), digits(val), "1.0", "-"))
    return rows


def rotation_rows(gf: ModuleType) -> list[tuple[str, list[object], str, str, str]]:
    """Rows of wigner_d (degree, beta), rotate (top, angles, a) and spin_value at new points."""
    rows: list[tuple[str, list[object], str, str, str]] = []
    for degree, beta in ((8, 0.9), (12, 1.7), (20, 3.0), (6, 0.3)):
        span = range(-degree, degree + 1)
        values = [gf.small_d(degree, a, b, mp.mpf(beta)) for a in span for b in span]
        rows.append(("wigner_d", [degree, beta], joined(values), "1.0", "-"))
    for top, (alpha, beta, gamma) in ((4, (1.1, 0.7, 2.3)), (6, (-0.4, 2.6, 0.9))):
        a = gf.coefficients(top, 70 + top)
        out = {}
        for degree, m in a:
            total = mp.mpc(0)
            for k in range(-degree, degree + 1):
                v = mp.mpc(a[degree, abs(k)])
                v = v if k >= 0 else (-1) ** k * mp.conj(v)
                turn = mp.expj(-(m * mp.mpf(alpha) + k * mp.mpf(gamma)))
                total += turn * gf.small_d(degree, m, k, mp.mpf(beta)) * v
            out[degree, m] = total
        flat_out = [p for v in out.values() for p in (v.real, v.imag)]
        size = repr(float(sum(abs(v) for v in a.values())))
        text = ",".join(repr(x) for x in gf.flat(a))
        rows.append(
            ("rotate", [top, alpha, beta, gamma, text], joined(flat_out), size, "-")
        )
    for spin, m, degree, theta in (
        (2, 1, 9, 1.3),
        (-2, -3, 11, 0.4),
        (1, 0, 6, 2.8),
        (-1, 5, 8, 1.9),
        (0, 2, 13, 0.6),
    ):
        v = gf.small_d(degree, m, -spin, mp.mpf(theta))
        v *= (-1) ** spin * mp.sqrt((2 * degree + 1) / gf.FOUR_PI)
        rows.append(("spin_value", [spin, m, degree, theta], digits(v), "1.0", "-"))
    return rows


def coupling_rows(gw: ModuleType) -> list[tuple[str, list[object], str, str, str]]:
    """Rows of clebsch_gordan and gaunt at new arguments (exact 3j symbols)."""

    def w3j(key: tuple[int, ...]) -> object:
        """Give the exact 3j symbol."""
        if not gw.allowed(key):
            return mp.mpf(0)
        sign, square = gw.exact(key)
        return sign * mp.sqrt(mp.mpf(square.numerator) / square.denominator)

    rows: list[tuple[str, list[object], str, str, str]] = []
    for j1, m1, j2, m2, j in (
        (9, 3, 7, -2, 12),
        (10, -4, 11, 6, 15),
        (8, 8, 9, -5, 10),
    ):
        m = m1 + m2
        v = (
            (-1) ** ((j1 - j2 + m) % 2)
            * mp.sqrt(2 * j + 1)
            * w3j((j1, j2, j, m1, m2, -m))
        )
        rows.append(("cg", [j1, m1, j2, m2, j, m], digits(v), "1.0", "-"))
    for l1, l2, l3, m1, m2 in ((9, 10, 11, 3, -5), (12, 7, 9, -4, 6), (8, 8, 8, 2, 1)):
        m3 = -m1 - m2
        key = (l1, l2, l3, m1, m2, m3)
        root = mp.sqrt(mp.mpf((2 * l1 + 1) * (2 * l2 + 1) * (2 * l3 + 1)) / (4 * mp.pi))
        v = root * w3j((l1, l2, l3, 0, 0, 0)) * w3j(key)
        rows.append(("gaunt", list(key), digits(v), "1.0", "-"))
    return rows


def remaining_rows(gf: ModuleType) -> list[tuple[str, list[object], str, str, str]]:
    """Fresh D2 points from the existing oracle methods and high precision calculus."""
    rows = []
    for top in (3, 7):
        a = gf.coefficients(top, 193 + top)
        text = joined([mp.mpf(p) for v in a.values() for p in (v.real, v.imag)])
        power = [
            sum(
                (1 if m == 0 else 2) * abs(mp.mpc(a[degree, m])) ** 2
                for m in range(degree + 1)
            )
            / (2 * degree + 1)
            for degree in range(top + 1)
        ]
        rows.append(("power_spectrum", [top, text], joined(power), "1.0", "-"))
        x, phi = mp.mpf("0.3125"), mp.mpf("1.1875")
        total = mp.mpf(0)
        for (degree, m), v in a.items():
            y = gf.column(m, degree, x)[-1] * mp.expj(m * phi)
            total += (1 if m == 0 else 2) * mp.re(mp.mpc(v) * y)
        rows.append(("synthesis_at", [top, text, x, phi], digits(total), "10.0", "-"))
    return rows


def remaining_masked_rows() -> list[tuple[str, list[object], str, str, str]]:
    """Fresh ring, mask and diagonal points from the oracle."""
    gm = load("gen_masked")
    rows = []
    for n in (3, 5):
        z = []
        for i in range(1, 4 * n):
            near = min(i, 4 * n - i)
            v = (
                1 - mp.mpf(near**2) / (3 * n * n)
                if near < n
                else (mp.mpf(4) / 3 - mp.mpf(2 * near) / (3 * n))
            )
            z.append(v if i <= 2 * n else -v)
        rows.append(("equal_area_rings", [n], joined(z), "1.0", "-"))
    for top in (2, 4):
        w = [mp.mpf((k * 17 + 11) % 29 + 1) / 31 for k in range(2 * top + 1)]
        rows.append(
            ("mask_coupling", [top, joined(w)], joined(gm.coupling(w, top)), "1.0", "-")
        )
    for radius, width in (
        (mp.mpf("1.13"), mp.mpf("0.27")),
        (mp.mpf("2.17"), mp.mpf("0.63")),
    ):
        rows.append(
            (
                "cap_spectrum",
                [radius, width, 7],
                joined(gm.cap_w(radius, width, 7)),
                "1.0",
                "-",
            )
        )
        rows.extend(
            (
                "cap",
                [theta, radius, width],
                digits(gm.mask(theta, radius, width)),
                "1.0",
                "-",
            )
            for theta in (radius - width, radius - width / 3, radius, radius + width)
        )
    for degree, radius, sigma in (
        (7, mp.mpf("1.75"), mp.mpf("0.13")),
        (13, mp.mpf("2.25"), mp.mpf("0.37")),
    ):
        lap = -degree * (degree + 1) / radius**2
        rows.append(
            (
                "diagonal",
                [degree, radius, sigma],
                joined([lap, 1 / lap, mp.exp(lap * sigma**2 / 2)]),
                "1.0",
                "-",
            )
        )
    return rows


def remaining_polar_vector_rows(
    gf: ModuleType,
) -> list[tuple[str, list[object], str, str, str]]:
    """Fresh polar and vector points from high precision calculus."""
    rows = []
    for re, im, vr, vi, cov in (
        (mp.mpf("2.3"), mp.mpf("-1.7"), mp.mpf("0.03"), mp.mpf("0.07"), mp.mpf("0.01")),
        (
            mp.mpf("-4.1"),
            mp.mpf("3.2"),
            mp.mpf("0.04"),
            mp.mpf("0.02"),
            mp.mpf("-0.01"),
        ),
    ):
        r2 = re**2 + im**2
        u = mp.sqrt((re**2 * vr + im**2 * vi + 2 * re * im * cov) / r2)
        phase_u = mp.sqrt((im**2 * vr + re**2 * vi - 2 * re * im * cov) / r2**2)
        rows.append(
            (
                "polar",
                [re, im, vr, vi, cov],
                joined([mp.sqrt(r2), u, mp.atan2(im, re), phase_u]),
                "1.0",
                "-",
            )
        )
    # Differentiate the oracle scalar harmonics on fresh equal-area pixels.
    degree, m, n, radius = 4, 2, 3, mp.mpf("1.75")
    f = gf.real_ylm(degree, m)
    north, east = [], []
    for theta, phi in gf.equal_area_pixels(n):
        north.append(-mp.diff(f, (theta, phi), (1, 0)) / radius)
        east.append(mp.diff(f, (theta, phi), (0, 1)) / (radius * mp.sin(theta)))
    rows.append(("gradient", [degree, m, n, radius], joined(north + east), "1.0", "-"))
    return rows


def main() -> None:
    """Draw the points and write the file."""
    if "--upstream-src" in sys.argv:
        sys.path.insert(0, sys.argv[sys.argv.index("--upstream-src") + 1])
    upstream = scipy.__version__ if scipy is not None else "none"
    gf, gw = load("gen_fixtures"), load("gen_wigner")
    mp.mp.dps = 50
    seen = fixture_keys()
    rows: list[str] = []
    drawn = [
        *legendre_rows(gf),
        *gauss_rows(gf),
        *ring_rows(),
        *wigner_rows(gw),
        *rotation_rows(gf),
        *coupling_rows(gw),
        *remaining_rows(gf),
        *remaining_masked_rows(),
        *remaining_polar_vector_rows(gf),
    ]
    for function, args, value, scale, up in drawn:
        if (function, *args) in seen or (function, *map(round32, args)) in seen:
            continue
        pad = [str(a) for a in args] + [""] * (6 - len(args))
        rows.append("\t".join([function, *pad, value, scale, up]))
    today = datetime.now(tz=UTC).date().isoformat()
    made = f"{today} mpmath {mp.__version__} upstream {upstream}"
    head = f"# generator: tools/sverif/fresh_points.py {made}"
    cols = "function\ta1\ta2\ta3\ta4\ta5\ta6\tvalue\tscale\tupstream"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join([head, cols, *rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
