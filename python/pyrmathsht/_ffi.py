"""Private ctypes bridge to the C ABI. Each call owns all its buffers."""

from __future__ import annotations

import ctypes as ct
import sys
from pathlib import Path
from typing import Any, cast

from ._number_forms import FORMS
from ._numbers import Ratio, checked, ratio, select


class ShtError(ValueError):
    """A rejected input, with the C library's kind, name and reason."""

    def __init__(self, kind: str, name: str, reason: str) -> None:
        self.kind = kind
        self.name = name
        self.reason = reason
        super().__init__(f"{name}: {reason}")


class ShtOverflowError(ShtError, OverflowError):
    """An integer or result cannot fit in the target representation."""


class Detail(ct.Structure):
    _fields_ = [
        ("kind", ct.c_int32),
        ("argument", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


class CGrid(ct.Structure):
    _fields_ = [
        ("kind", ct.c_int32),
        ("count", ct.c_size_t),
        ("longitudes", ct.c_size_t),
    ]


class CComplex(ct.Structure):
    _fields_ = [("re", ct.c_double), ("im", ct.c_double)]


class Variance(ct.Structure):
    _fields_ = [("re", ct.c_double), ("im", ct.c_double), ("covariance", ct.c_double)]


class Polar(ct.Structure):
    _fields_ = [
        (name, ct.c_double) for name in ("amplitude", "amplitude_std_dev", "phase", "phase_std_dev")
    ]


ELEMENT: dict[str, Any] = {
    "r": ct.c_double,
    "c": CComplex,
    "v": Variance,
    "s": ct.c_size_t,
    "p": Polar,
}
SCALAR: dict[str, Any] = {
    "z": ct.c_size_t,
    "i": ct.c_int32,
    "n": ct.c_ssize_t,
    "d": ct.c_double,
    "g": CGrid,
    "c": CComplex,
    "v": Variance,
}
BUFFERS: dict[str, Any] = {
    key: type(
        "Buffer_" + key,
        (ct.Structure,),
        {
            "_fields_": [("ptr", ct.POINTER(element)), ("len", ct.c_size_t)],
        },
    )
    for key, element in ELEMENT.items()
}


# The native forms use the same layouts with narrower numeric fields.
for _code, _base in (("C", CComplex), ("V", Variance), ("P", Polar)):
    ELEMENT[_code] = type(
        "Float32_" + _code,
        (ct.Structure,),
        {"_fields_": [(name, ct.c_float) for name, _kind in _base._fields_]},
    )
ELEMENT["R"] = ct.c_float
SCALAR.update({"f": ct.c_float, "q": Ratio, "C": ELEMENT["C"], "V": ELEMENT["V"]})
for _code in ("R", "C", "V", "P"):
    BUFFERS[_code] = type(
        "Buffer_" + _code,
        (ct.Structure,),
        {"_fields_": [("ptr", ct.POINTER(ELEMENT[_code])), ("len", ct.c_size_t)]},
    )


def integer(value: int, name: str, *, signed: bool = False, wide: bool = False) -> int:
    """Check integer range before ctypes can truncate it."""
    if isinstance(value, bool) or not isinstance(value, int):
        msg = "invalid"
        raise ShtError(msg, name, "must be an integer")
    bits = 8 * ct.sizeof(ct.c_size_t) - 1
    low, high = (-(2**31), 2**31 - 1) if signed else (0, 2 ** (bits + 1) - 1)
    if wide:
        low, high = -(2**bits), 2**bits - 1
    if not low <= value <= high:
        msg = "overflow"
        raise ShtOverflowError(msg, name, "the value does not fit")
    return value


def bounded(value: int, name: str, maximum: int) -> int:
    """Reject unsupported sizes before allocating output storage."""
    integer(value, name)
    if value > maximum:
        msg = "invalid"
        raise ShtError(msg, name, f"must not exceed {maximum}")
    return value


def _library() -> ct.CDLL:
    suffix = ".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"
    prefix = "" if sys.platform == "win32" else "lib"
    name = prefix + "ricemath_sht_capi" + suffix
    here = Path(__file__).resolve().parent
    # The shared wheel workflow puts the library in _lib/; older layouts keep it beside the module.
    for path in (here / "_lib" / name, here / name):
        if path.is_file():
            return ct.CDLL(str(path))
    return ct.CDLL(str(here / "_lib" / name))


def _grid(value: object) -> CGrid:
    """Convert a public grid without exposing C storage."""
    grid = cast("Any", value)
    families = ["gauss_legendre", "clenshaw_curtis", "fejer", "driscoll_healy"]
    if grid.rings not in families:
        kind = "invalid"
        raise ShtError(kind, "rings", "unknown ring family")
    return CGrid(
        families.index(grid.rings),
        integer(grid.count, "count"),
        integer(grid.longitudes, "longitudes"),
    )


def _encode(kind: str, value: object) -> object:
    item = cast("Any", value)
    if isinstance(value, bool):
        checked(value, "value")
    if kind == "s":
        return integer(item, "value")
    if kind.lower() == "c":
        return ELEMENT[kind](checked(item.real, "real"), checked(item.imag, "imag"))
    if kind.lower() == "v":
        return ELEMENT[kind](*(checked(v, "variance") for v in item))
    if kind in ("r", "R"):
        result = checked(item, "value")
        if kind == "R" and abs(result) > float.fromhex("0x1.fffffep+127"):
            msg = "overflow"
            raise ShtOverflowError(msg, "value", "value is outside the f32 range")
        return result
    return value


def _decode(kind: str, value: object) -> object:
    item = cast("Any", value)
    if kind.lower() == "c":
        return complex(item.re, item.im)
    if kind.lower() == "v":
        return [item.re, item.im, item.covariance]
    if kind.lower() == "p":
        return [
            item.amplitude,
            item.amplitude_std_dev,
            item.phase,
            item.phase_std_dev,
        ]
    return value


# Field order and types follow capi/include/ricemath_sht.h.
SPECS = {
    "gauss_legendre_rings": "or:cosines or:weights",
    "legendre_column": "z:m d:cosine or:out",
    "legendre_value": "z:m z:degree d:x or:out",
    "ring_weights": "g:rings or:cosines or:weights",
    "coefficient_index": "z:top z:l z:m os:out",
    "synthesis_at": "ic:coefficients z:top d:longitude d:cosine or:out",
    "synthesis": "ic:coefficients z:top g:grid or:map or:scratch",
    "analysis": "ir:map g:grid z:top oc:coefficients or:scratch",
    "synthesis_u": "ic:coefficients ir:std_dev z:top g:grid or:map or:uncertainty or:scratch",
    "analysis_u": "ir:map ir:std_dev g:grid z:top oc:coefficients ov:variance or:scratch",
    "wigner_d": "z:l d:beta or:out",
    "rotate": "oc:coefficients z:top d:alpha d:beta d:gamma or:scratch",
    "rotate_u": "oc:coefficients ir:std_dev z:top d:alpha d:beta d:gamma ov:uncertainty or:scratch",
    "power_spectrum": "ic:coefficients z:top or:out",
    "power_spectrum_u": "ic:coefficients ir:std_dev z:top or:out or:uncertainty or:noise_bias",
    "spin_column": "i:spin i:m d:theta or:out",
    "spin_value": "i:spin i:m z:degree d:theta or:out",
    "equal_area_rings": "z:n_side or:out",
    "spin_scratch_len": "z:top os:out",
    "equal_area_pixels": "z:n_side os:out",
    "spin_coefficient_index": "z:top z:l i:m os:out",
    "spin_synthesis": "i:spin ic:coefficients z:top z:n_side oc:map or:scratch",
    "spin_analysis": "i:spin ic:map z:n_side z:top oc:coefficients or:scratch",
    "spin_analysis_refined": (
        "i:spin ic:map z:n_side z:top z:iterations oc:coefficients oc:residual oc:delta or:scratch"
    ),
    "spin_synthesis_u": (
        "i:spin ic:coefficients ir:std_dev z:top z:n_side oc:map ov:variance or:scratch"
    ),
    "spin_analysis_u": (
        "i:spin ic:map ir:std_dev z:n_side z:top oc:coefficients ov:variance or:scratch"
    ),
    "polar": "c:value v:variance op:out",
    "grid_scratch_len": "g:grid z:top os:out",
    "vector_work_len": "z:top z:n_side os:out",
    "vector_synthesis": (
        "ic:gradient ic:curl z:top d:radius z:n_side or:north or:east oc:work or:scratch"
    ),
    "gradient_field": (
        "ic:coefficients z:top d:radius z:n_side or:north or:east oc:work or:scratch"
    ),
    "vector_analysis": (
        "ir:north ir:east z:n_side z:top d:radius z:iterations oc:gradient oc:curl "
        "oc:work or:scratch"
    ),
    "divergence": "ir:north ir:east z:n_side z:top d:radius z:iterations oc:out oc:work or:scratch",
    "vertical_curl": (
        "ir:north ir:east z:n_side z:top d:radius z:iterations oc:out oc:work or:scratch"
    ),
    "laplacian": "oc:coefficients z:top d:radius",
    "inverse_laplacian": "oc:coefficients z:top d:radius",
    "gaussian_smooth": "oc:coefficients z:top d:radius d:sigma",
    "laplacian_u": "oc:coefficients ir:std_dev z:top d:radius ov:uncertainty",
    "inverse_laplacian_u": "oc:coefficients ir:std_dev z:top d:radius ov:uncertainty",
    "gaussian_smooth_u": "oc:coefficients ir:std_dev z:top d:radius d:sigma ov:uncertainty",
    "wigner_3j": "z:j1 z:j2 z:j3 n:m1 n:m2 n:m3 or:out",
    "wigner_3j_range": "z:j1 z:j2 n:m1 n:m2 os:out",
    "wigner_3j_all": "z:j1 z:j2 n:m1 n:m2 or:out os:first",
    "clebsch_gordan": "z:j1 n:m1 z:j2 n:m2 z:j n:m or:out",
    "gaunt": "z:l1 z:l2 z:l3 n:m1 n:m2 n:m3 or:out",
    "mask_coupling": "ir:w z:top or:out",
    "bin_matrix": "ir:m z:top is:edges or:out",
    "bin_spectrum": "ir:c is:edges or:out",
    "decouple_work_len": "z:n os:out",
    "decouple": "ir:k z:n ir:c or:work or:out",
    "decouple_u": "ir:k z:n ir:c ir:std_dev or:work or:out or:uncertainty",
    "apodised_cap": "d:theta d:radius d:width or:out",
    "apodised_cap_work_len": "z:top os:out",
    "apodised_cap_spectrum": "d:radius d:width z:top or:work or:out",
}
SPECS.update(FORMS)

ARGUMENTS = {
    name: type(
        name + "_args",
        (ct.Structure,),
        {
            "_fields_": [
                (field, SCALAR[kind] if len(kind) == 1 else BUFFERS[kind[1]])
                for kind, field in (part.split(":") for part in spec.split())
            ],
        },
    )
    for name, spec in SPECS.items()
}


def _scalar(kind: str, name: str, value: object) -> object:
    """Check scalar fields before ctypes stores them."""
    if kind in ("z", "i", "n"):
        return integer(cast("int", value), name, signed=kind == "i", wide=kind == "n")
    if kind == "q":
        return ratio(value, name)
    if kind in ("d", "f"):
        result = checked(value, name)
        return _encode("R", result) if kind == "f" else result
    if kind == "g":
        return _grid(value)
    return _encode(kind, value)


def call(function: str, **fields: object) -> dict[str, Any]:
    """Call one export with private storage and copy its results to Python."""
    function = select(function, SPECS[function], fields)
    args = ARGUMENTS[function]()
    buffers = {}
    outputs = {}
    for part in SPECS[function].split():
        kind, name = part.split(":")
        value = cast("Any", fields[name])
        if len(kind) == 1:
            setattr(args, name, _scalar(kind, name, value))
            continue
        element = ELEMENT[kind[1]]
        initial = fields.get(name + "_init")
        if kind[0] == "i" or initial is not None:
            values = cast("Any", value if initial is None else initial)
            buffer = (element * len(values))(*(_encode(kind[1], v) for v in values))
        else:
            if value < 0 or value * ct.sizeof(element) > 2**31 - 1:
                msg = "overflow"
                raise ShtOverflowError(msg, name, "the result is too large")
            buffer = (element * value)()
        buffers[name] = buffer
        setattr(args, name, BUFFERS[kind[1]](buffer, len(buffer)))
        if kind[0] == "o" and name not in ("scratch", "residual", "delta", "work"):
            outputs[name] = kind[1]
    detail = Detail()
    library = _library()
    prototype = ct.CFUNCTYPE(ct.c_int32, ARGUMENTS[function], ct.POINTER(Detail))
    export = prototype(("rm_sht_" + function, library))
    status = export(args, ct.byref(detail))
    if status:
        cls = ShtOverflowError if status == 3 else ShtError
        raise cls(
            ["ok", "invalid", "length", "overflow", "null", "internal"][status],
            detail.argument.decode(),
            detail.reason.decode(),
        )
    return {name: [_decode(kind, v) for v in buffers[name]] for name, kind in outputs.items()}
