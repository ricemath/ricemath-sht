"""Fixture, uncertainty and concurrency checks through the Python API."""

from __future__ import annotations

import csv
import doctest
import math
import random
import statistics
import struct
import unittest
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from pathlib import Path
from threading import Barrier
from typing import cast

from test_package import rejected

import pyrmathsht as sht
from pyrmathsht._ffi import call

ROOT = Path(__file__).resolve().parents[2]
RUST_ONLY = {"vector_gradient", "vector_curl", "laplacian_scalar", "smooth_factor"}


def numbers(text: str) -> list[float]:
    """Read numbers from a generated fixture row."""
    return [float(v) for v in text.split(",")]


def complexes(text: str) -> list[complex]:
    """Read interleaved complex fixture values."""
    values = numbers(text)
    return [complex(values[i], values[i + 1]) for i in range(0, len(values), 2)]


def flatten(values: object) -> list[float]:
    """Flatten public results for fixture and binary comparison."""
    if isinstance(values, complex):
        return [values.real, values.imag]
    if isinstance(values, (int, float)):
        return [values]
    assert isinstance(values, (list, tuple))
    return [v for item in values for v in flatten(item)]


def bits(values: object) -> bytes:
    """Preserve signed zeros in value comparisons."""
    values = flatten(values)
    return struct.pack(f"{len(values)}d", *values)


def replay(row: list[str]) -> str:
    """Evaluate one fixture through the public package."""
    name, args, error, value, scale = row
    assert not error
    a = args.split(";")
    if name == "gauss_legendre_rings":
        got = sht.gauss_legendre_rings(int(a[0]))
    elif name == "legendre_column":
        got = sht.legendre_column(int(a[0]), float(a[2]), int(a[1]) - int(a[0]) + 1)
    elif name == "legendre_value":
        got = sht.legendre_value(int(a[0]), int(a[1]), float(a[2]))
    elif name == "ring_weights":
        got = sht.ring_weights(sht.Grid(a[0], int(a[1])))[1]
    elif name == "synthesis_at":
        got = sht.synthesis_at(complexes(a[3]), int(a[0]), float(a[1]), float(a[2]))
    else:
        got = replay_rotation_and_spin(name, a)
    got = flatten(got)
    want = numbers(value)
    assert len(got) == len(want), name
    # Use the Rust tolerance from tests/legendre.rs for Legendre rows.
    tolerance = 32768 * math.ulp(1.0) if name.startswith("legendre_") else 1e-12
    assert all(
        abs(x - y) <= tolerance * max(1, float(scale or "1"))
        for x, y in zip(got, want, strict=False)
    ), name
    return name


def replay_rotation_and_spin(name: str, a: list[str]) -> object:
    """Evaluate the remaining fixture families."""
    if name == "wigner_d":
        got = sht.wigner_d(int(a[0]), float(a[1]))
    elif name == "rotate":
        got = sht.rotate(complexes(a[4]), int(a[0]), *[float(x) for x in a[1:4]])
    elif name == "power_spectrum":
        got = sht.power_spectrum(complexes(a[1]), int(a[0]))
    elif name == "spin_value":
        got = sht.spin_value(int(a[0]), int(a[1]), int(a[2]), float(a[3]))
    elif name == "equal_area_rings":
        got = sht.equal_area_rings(int(a[0]))
    elif name == "polar":
        got = sht.polar(complex(float(a[0]), float(a[1])), [float(x) for x in a[2:]])
    else:
        raise AssertionError(name)
    return got


class NumericTests(unittest.TestCase):
    """Prove numeric acceptance criteria."""

    def test_fixtures_four_threads(self) -> None:
        """Given generated fixtures, four callers reproduce their values."""
        with (ROOT / "tests/fixtures/values.tsv").open() as source:
            rows = list(
                csv.reader(
                    (line for line in source if not line.startswith("#")),
                    delimiter="\t",
                )
            )[1:]
        barrier = Barrier(4)

        def worker() -> set[str]:
            barrier.wait(timeout=10)
            # Rust-only families: the Python binding comes in a later task.
            return {replay(row) for row in rows if row[0] not in RUST_ONLY}

        with ThreadPoolExecutor(max_workers=4) as pool:
            results = list(pool.map(lambda _: worker(), range(4)))
        assert all(len(result) == 11 for result in results)

    def test_documented_examples(self) -> None:
        """Given each public example, its output is correct."""
        result = doctest.testmod(sht)
        assert result.failed == 0
        assert result.attempted >= 28

    def test_uncertainty_bits_and_errors(self) -> None:
        """Given each uncertainty path, values and variances match the Rust C export."""
        grid = sht.Grid("gauss_legendre", 3, 5)
        top = 1
        coefficients = [complex(1, 0), complex(2, 0), complex(3, -0.5)]
        samples = cast("list[float]", sht.synthesis(coefficients, top, grid))
        spin_coefficients = [complex(i, -i / 3) for i in range(4)]
        spin_map = cast("list[complex]", sht.spin_synthesis(1, spin_coefficients, 1, 1))
        cases = [
            (
                "synthesis",
                lambda u: sht.synthesis(coefficients, top, grid, u),
                {
                    "coefficients": coefficients,
                    "top": top,
                    "grid": grid,
                    "map": 15,
                    "uncertainty": 15,
                    "scratch": sht.grid_scratch_len(grid, top),
                },
                ["map", "uncertainty"],
                6,
            ),
            (
                "analysis",
                lambda u: sht.analysis(samples, grid, top, u),
                {
                    "map": samples,
                    "grid": grid,
                    "top": top,
                    "coefficients": 3,
                    "variance": 3,
                    "scratch": sht.grid_scratch_len(grid, top),
                },
                ["coefficients", "variance"],
                15,
            ),
            (
                "rotate",
                lambda u: sht.rotate(coefficients, top, 0.1, 0.2, 0.3, u),
                {
                    "coefficients": 3,
                    "coefficients_init": coefficients,
                    "top": top,
                    "alpha": 0.1,
                    "beta": 0.2,
                    "gamma": 0.3,
                    "uncertainty": 3,
                    "scratch": 13,
                },
                ["coefficients", "uncertainty"],
                6,
            ),
            (
                "power_spectrum",
                lambda u: sht.power_spectrum(coefficients, top, u),
                {
                    "coefficients": coefficients,
                    "top": top,
                    "out": 2,
                    "uncertainty": 2,
                    "noise_bias": 2,
                },
                ["out", "uncertainty", "noise_bias"],
                6,
            ),
            (
                "spin_synthesis",
                lambda u: sht.spin_synthesis(1, spin_coefficients, 1, 1, u),
                {
                    "spin": 1,
                    "coefficients": spin_coefficients,
                    "top": 1,
                    "n_side": 1,
                    "map": 12,
                    "variance": 12,
                    "scratch": 8,
                },
                ["map", "variance"],
                8,
            ),
            (
                "spin_analysis",
                lambda u: sht.spin_analysis(1, spin_map, 1, 1, u),
                {
                    "spin": 1,
                    "map": spin_map,
                    "n_side": 1,
                    "top": 1,
                    "coefficients": 4,
                    "variance": 4,
                    "scratch": 8,
                },
                ["coefficients", "variance"],
                24,
            ),
        ]
        for name, function, fields, outputs, count in cases:
            with self.subTest(name=name):
                plain = function(None)
                for std in (0.0, 0.25, [0.1 + i / 100 for i in range(count)]):
                    got = function(std)
                    raw = call(
                        name + "_u",
                        **fields,
                        std_dev=[std] if isinstance(std, float) else std,
                    )
                    assert bits(got) == bits([raw[key] for key in outputs])
                    assert bits(got[0]) == bits(plain)
                    if std == 0.0:
                        assert all(v == 0 for v in flatten(got[1:]))
                for bad in (-1.0, math.nan, math.inf, [], [0.1, 0.2]):
                    error = rejected(partial(function, bad))
                    assert error.name == "std_dev"
                    assert error.kind in ("invalid", "length")
                    assert error.reason

    def test_exact_linear_variance(self) -> None:
        """Given independent input deviations, synthesis matches the direct kernel sum."""
        grid = sht.Grid("gauss_legendre", 3, 5)
        coefficients = [1 + 0j, 2 + 0j, 3 - 0.5j]
        std = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6]
        got = cast("list[list[float]]", sht.synthesis(coefficients, 1, grid, std))[1]
        variance = [0.0] * 15
        for i, sigma in enumerate(std):
            if i in (1, 3):
                continue
            basis = [0j] * 3
            basis[i // 2] = 1j if i % 2 else 1 + 0j
            kernel = cast("list[float]", sht.synthesis(basis, 1, grid))
            variance = [v + (k * sigma) ** 2 for v, k in zip(variance, kernel, strict=False)]
        for uncertainty, expected in zip(got, variance, strict=False):
            assert math.isclose(uncertainty**2, expected, rel_tol=1e-12, abs_tol=1e-15)

    def test_limits_and_copy(self) -> None:
        """Given rejected sizes or rotation, no wrap or input mutation occurs."""
        for value in (-1, 2**100):
            error = rejected(partial(sht.equal_area_pixels, value))
            assert isinstance(error, OverflowError)
            assert error.name == "n_side"
        original = [1 + 0j, 2 + 0j, 3 + 4j]
        before = original.copy()
        sht.rotate(original, 1, 0.1, 0.2, 0.3)
        assert original == before
        sht.spin_analysis_refined(1, [0j] * 12, 1, 1, 2)

    def test_nonlinear_uncertainty_monte_carlo(self) -> None:
        """Given small Gaussian errors, first derivatives match seeded Monte Carlo."""
        rng = random.Random(74931)
        value = 3 + 4j
        sigma_re, sigma_im = 0.005, 0.007
        predicted = sht.polar(value, [sigma_re**2, sigma_im**2, 0.0])
        amplitudes = []
        phases = []
        powers = []
        power_sigma = 0.01
        power = cast("list[list[float]]", sht.power_spectrum([3 + 0j], 0, power_sigma))
        for _ in range(6000):
            noisy = value + complex(rng.gauss(0, sigma_re), rng.gauss(0, sigma_im))
            amplitudes.append(abs(noisy))
            phases.append(math.atan2(noisy.imag, noisy.real))
            sample = 3 + rng.gauss(0, power_sigma)
            powers.append(sht.power_spectrum([complex(sample, 0)], 0)[0])
        assert math.isclose(statistics.stdev(amplitudes), predicted[1], rel_tol=0.05)
        assert math.isclose(statistics.stdev(phases), predicted[3], rel_tol=0.05)
        assert math.isclose(statistics.stdev(powers), power[1][0], rel_tol=0.05)
        expected_mean = power[0][0] + power[2][0]
        mean_error = abs(statistics.mean(powers) - expected_mean)
        assert mean_error < 5 * power[1][0] / math.sqrt(len(powers))
