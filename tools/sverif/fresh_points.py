"""Write tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
It imports the oracle modules of tools/oracle/ (it does not change them) and draws the inputs
with a fixed seed. No route calls the crate. The file has the columns
function, a1..a6 (inputs; empty when unused), value (17 significant digits; a comma list for
a vector), scale (size for an error limit) and upstream (a value, or `-`).
"""

import importlib.util
import random
import struct
import sys
from datetime import date
from pathlib import Path
from typing import Any

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FIXTURES = ROOT / "tests" / "fixtures"
RING_FAMILIES = ("clenshaw_curtis", "fejer", "driscoll_healy")


def load(name: str) -> Any:
    """Import one oracle module from its file, without running its main."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def f32(text: str) -> object:
    """Round a numeric text to float32; keep other text."""
    try:
        return struct.unpack("f", struct.pack("f", float(text)))[0]
    except (ValueError, OverflowError):
        return text


def keys(function: str, args: list[object]) -> set[tuple[object, ...]]:
    """Give the forms of an input row after rounding to f64 and to f32."""
    return {
        tuple(float(a) if isinstance(a, float) else a for a in args),
        tuple(f32(str(a)) if isinstance(a, float) else a for a in args),
    } | {(function,)}


def fixture_keys() -> set[tuple[object, ...]]:
    """Give every input row of tests/fixtures/*.tsv, rounded in both float types."""
    found: set[tuple[object, ...]] = set()
    for path in sorted(FIXTURES.glob("*.tsv")):
        for line in path.read_text(encoding="utf-8").splitlines()[2:]:
            c = line.split("\t")
            args: list[object] = []
            for a in c[1].split(";"):
                try:
                    args.append(int(a))
                except ValueError:
                    args.append(float(a) if a.replace(".", "", 1).lstrip("-").replace("e-", "").isdigit() else a)
            found.add((c[0], *(f32(str(a)) if isinstance(a, float) else a for a in args)))
            found.add((c[0], *args))
    return found


def digits(v: Any) -> str:
    """Give 17 significant digits."""
    return mp.nstr(v, 17, min_fixed=-30, max_fixed=30)


def main() -> None:
    """Draw the points and write the file."""
    upstream = "none"
    if "--upstream-src" in sys.argv:
        sys.path.insert(0, sys.argv[sys.argv.index("--upstream-src") + 1])
    try:
        import scipy.special as sp  # route X when the package is there

        upstream = __import__("scipy").__version__
    except ImportError:
        sp = None
    gf, gw = load("gen_fixtures"), load("gen_wigner")
    mp.mp.dps = 50
    rng = random.Random(20261226)
    seen = fixture_keys()
    rows: list[list[str]] = []

    def add(function: str, args: list[object], value: str, scale: str, up: str = "-") -> None:
        if (function, *args) in seen or any(k in seen for k in [(function, *[f32(str(a)) if isinstance(a, float) else a for a in args])]):
            return
        pad = [str(a) for a in args] + [""] * (6 - len(args))
        rows.append([function, *pad, value, scale, up])

    # legendre_value (m, degree, x): main range, near both ends of x, regime change at 2^-256 scale.
    points = [(0, 37, 0.123), (5, 300, -0.31), (100, 2000, 0.77), (700, 3000, 0.0625),
              (4096, 4096, 0.5), (2, 4096, 0.9999990463256836), (0, 4096, -0.9999990463256836),
              (1500, 4096, 0.4), (3000, 4000, 0.3), (9, 12, 0.5)]
    for m, top, x in points:
        col = gf.column(m, top, mp.mpf(x))
        last = col[-2:] if len(col) > 1 else col * 2
        val = col[-1]
        up = "-"
        if sp is not None and top <= 40:
            up = repr(float(sp.lpmv(m, top, x)) * float(mp.sqrt((2 * top + 1) / gf.FOUR_PI * mp.factorial(top - m) / mp.factorial(top + m))))
        add("legendre_value", [m, top, x], digits(val), digits(mp.hypot(*last)), up)
    # gauss_legendre_rings (n): cosines north to south, then weights.
    for n in (5, 11, 50, 129, 257):
        z = []
        for i in range(1, n + 1):
            x = mp.cos(mp.pi * (i - mp.mpf(1) / 4) / (n + mp.mpf(1) / 2))
            for _ in range(8):
                p, d = gf.legendre(n, x)
                x -= p / d
            z.append(x)
        w = [2 / ((1 - x * x) * gf.legendre(n, x)[1] ** 2) for x in z]
        add("gauss_legendre_rings", [n], ",".join(digits(v) for v in [*z, *w]), "1.0")
    # ring_weights (family, n): exact moments fix the weights.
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
            add("ring_weights", [name, n], ",".join(digits(v) for v in w), "1.0")
    # wigner_3j (j1 j2 j3 m1 m2 m3): beyond the fixture degree 8, at the triangle ends.
    made = 0
    while made < 30:
        j1, j2 = rng.randint(9, 14), rng.randint(0, 14)
        j3 = rng.choice([abs(j1 - j2), j1 + j2, rng.randint(abs(j1 - j2), j1 + j2)])
        m1, m2 = rng.randint(-j1, j1), rng.randint(-j2, j2)
        key = (j1, j2, j3, m1, m2, -m1 - m2)
        if abs(key[5]) > j3 or not gw.allowed(key):
            continue
        sign, square = gw.exact(key)
        if sign == 0:
            continue
        val = sign * mp.sqrt(mp.mpf(square.numerator) / square.denominator)
        before = len(rows)
        add("w3j", list(key), digits(val), "1.0")
        made += len(rows) - before
    head = (f"# generator: tools/sverif/fresh_points.py {date.today().isoformat()} "
            f"mpmath {mp.__version__} upstream {upstream}")
    cols = "function\ta1\ta2\ta3\ta4\ta5\ta6\tvalue\tscale\tupstream"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join([head, cols, *("\t".join(r) for r in rows)]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
