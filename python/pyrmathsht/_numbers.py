"""Private number selection without an optional dependency import."""

from __future__ import annotations

import ctypes as ct
import math
from contextvars import ContextVar
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING, ParamSpec, SupportsFloat, TypeVar, cast

from ._number_forms import FORMS

if TYPE_CHECKING:
    from collections.abc import Callable

P = ParamSpec("P")
T = TypeVar("T")

Real = float | int | Fraction | SupportsFloat
FORCE_F32: ContextVar[bool] = ContextVar("force_f32", default=False)


class Ratio(ct.Structure):
    """The checked C ratio record."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def checked(value: object, name: str) -> float:
    """Reject bools and integral values which would lose bits in f64."""
    from ._ffi import ShtError  # noqa: PLC0415

    if isinstance(value, bool):
        msg = "invalid"
        raise ShtError(msg, name, "bool is not a real number")
    number = Fraction(value) if isinstance(value, (int, Fraction)) else None
    try:
        result = float(cast("SupportsFloat", value))
    except OverflowError as error:
        msg = "invalid"
        raise ShtError(msg, name, "input is outside the f64 range") from error
    if (
        number is not None
        and number.denominator == 1
        and (not math.isfinite(result) or int(result) != number)
    ):
        msg = "invalid"
        raise ShtError(msg, name, "integral input must fit f64 exactly")
    return result


def ratio(value: object, name: str) -> Ratio:
    """Convert reduced ratios, checking both signed 64-bit fields."""
    from ._ffi import ShtOverflowError  # noqa: PLC0415

    checked(value, name)
    number = Fraction(cast("int | Fraction", value))
    if any(not -(2**63) <= v < 2**63 for v in (number.numerator, number.denominator)):
        msg = "overflow"
        raise ShtOverflowError(msg, name, "ratio fields must fit signed 64 bits")
    return Ratio(number.numerator, number.denominator)


def is_f32(value: object) -> bool:
    """Recognize numpy's scalar without importing numpy."""
    kind = type(value)
    return kind.__module__ == "numpy" and kind.__name__ == "float32"


def select(function: str, spec: str, fields: dict[str, object]) -> str:
    """Choose a declared ABI from real scalars or real input buffer values."""
    scalars = [fields[name] for kind, name in (p.split(":") for p in spec.split()) if kind == "d"]
    values = list(scalars)
    if not values:
        for part in spec.split():
            kind, name = part.split(":")
            if kind == "ir":
                values.extend(fields[name])  # type: ignore[arg-type]
    if FORCE_F32.get() or (values and all(is_f32(v) for v in values)):
        form = "f32"
    elif scalars and all(isinstance(v, (int, Fraction)) for v in scalars):
        form = "ratio"
    else:
        form = ""
    export = function + "_" + form
    return export if form and export in FORMS else function


def explicit_f32(function: Callable[P, T]) -> Callable[P, T]:
    """Make an explicit form for functions with no real scalar arguments."""

    @wraps(function)
    def run(*args: P.args, **kwargs: P.kwargs) -> T:
        token = FORCE_F32.set(True)
        try:
            return function(*args, **kwargs)
        finally:
            FORCE_F32.reset(token)

    return run
