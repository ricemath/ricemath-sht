"""Write tests/fixtures/masked.tsv and refresh the MANIFEST: python3 -I tools/oracle/gen_masked.py.

Run it after tools/oracle/gen_fixtures.py. It makes the reference values for the power spectrum of a
masked field. The generator shares no code with the crate and uses mpmath at 40 digits.

Rows (columns: function, args, error, value, scale; semicolon between arguments, comma between
list items):
- mask_w: radius;width;top and W(0..top) of the apodised cap, from the integral
  W(l) = pi (integral of mask(theta) P_l(cos theta) sin theta d theta)^2 over the smooth pieces.
- mask_m: top;W(0..2 top) and the matrix M(l1, l2) row by row, from the direct quadrature of the
  triple Legendre integral M = (2 l2 + 1) / 2 times the integral over [-1, 1] of
  F(x) P_l1(x) P_l2(x) with F(x) = sum_l3 (2 l3 + 1) W(l3) P_l3(x) / (4 pi). No 3j symbol is used.
- mask_solve: n;K row by row;c and the solution of K x = c (mpmath LU solve), K from a seeded RNG.
"""

import hashlib
import platform
import random
from pathlib import Path
from typing import Any

import mpmath as mp

Num = Any  # an mpmath number (mpmath has no usable type for pyright)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "masked.tsv"
MANIFEST = ROOT / "tests" / "fixtures" / "MANIFEST"
ROWS: list[str] = []


def flat(values: list[Num]) -> str:
    """Write a list of numbers as comma-separated floats."""
    return ",".join(repr(float(v)) for v in values)


def mask(theta: Num, radius: Num, width: Num) -> Num:
    """Give the apodised cap: 1 inside, a raised cosine over the width, 0 outside."""
    if theta <= radius - width:
        return mp.mpf(1)
    if theta >= radius:
        return mp.mpf(0)
    return (1 + mp.cos(mp.pi * (theta - (radius - width)) / width)) / 2


def cap_w(radius: Num, width: Num, top: int) -> list[Num]:
    """W(l) of the cap for l = 0..top."""
    result = []
    pieces = [(mp.mpf(0), radius - width), (radius - width, radius)]
    for degree in range(top + 1):
        total = mp.mpf(0)
        for lo, hi in pieces:
            if hi > lo:
                total += mp.quad(
                    lambda t, d=degree: (
                        mask(t, radius, width) * mp.legendre(d, mp.cos(t)) * mp.sin(t)
                    ),
                    mp.linspace(lo, hi, 5),
                )
        result.append(mp.pi * total * total)
    return result


def coupling(w: list[Num], top: int) -> list[Num]:
    """M(l1, l2) from the quadrature of the triple Legendre integral."""

    def field(x: Num) -> Num:
        return sum((2 * k + 1) * w[k] * mp.legendre(k, x) for k in range(len(w))) / (
            4 * mp.pi
        )

    result = []
    for l1 in range(top + 1):
        for l2 in range(top + 1):
            integral: Num = mp.quad(
                lambda x, a=l1, b=l2: field(x) * mp.legendre(a, x) * mp.legendre(b, x),
                [-1, 0, 1],
            )
            result.append((2 * l2 + 1) * integral / 2)
    return result


def main() -> None:
    """Make the rows, write the file and refresh the lines of the MANIFEST."""
    rng = random.Random(20261224)
    with mp.workdps(40):
        for radius, width, top in (
            (1.0, 0.3, 6),
            (0.8, 0.0, 5),
            (2.0, 1.0, 8),
            (3.0, 0.5, 10),
        ):
            w = cap_w(mp.mpf(radius), mp.mpf(width), top)
            ROWS.append(f"mask_w\t{radius};{width};{top}\t\t{flat(w)}\t1.0")
        for top in (3, 5):
            w = [mp.mpf(1) / (k + 1) ** 2 for k in range(2 * top + 1)]
            ROWS.append(f"mask_m\t{top};{flat(w)}\t\t{flat(coupling(w, top))}\t1.0")
        w = cap_w(mp.mpf("1.2"), mp.mpf("0.4"), 8)
        ROWS.append(f"mask_m\t4;{flat(w)}\t\t{flat(coupling(w, 4))}\t1.0")
        for n in (2, 4, 6):
            k = mp.matrix(n, n)
            for i in range(n):
                for j in range(n):
                    k[i, j] = mp.mpf(rng.uniform(-1, 1)) + (4 if i == j else 0)
            c = mp.matrix([mp.mpf(rng.uniform(-1, 1)) for _ in range(n)])
            x = mp.lu_solve(k, c)
            kl = [k[i, j] for i in range(n) for j in range(n)]
            ROWS.append(
                f"mask_solve\t{n};{flat(kl)};{flat(list(c))}\t\t{flat(list(x))}\t1.0"
            )
    made_with = f"Python {platform.python_version()}, mpmath {mp.__version__}"
    head = [
        f"# generator: tools/oracle/gen_masked.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = []
    for line in MANIFEST.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            lines.append(line)
            continue
        _, count, name = line.split(None, 2)
        if name.endswith(("masked.tsv", "gen_masked.py")):
            continue
        digest = hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {name}")
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    MANIFEST.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
