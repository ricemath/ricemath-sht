"""Generate the MATLAB/Octave gateway table and wrappers from the C header.

Writes into matlab/generated/:
  ricemath_sht_mex_table.h        the gateway table (one call function per bound export)
  +ricemath/+sht/<name>.m         one wrapper per bound function, and version.m
  miss_hit.cfg                    turns the style tools off for generated files

A scalar function is bound when its documentation starts with "Returns" and every field of
its argument struct is a scalar, a small struct of scalars, or the one `out` result buffer.
A slice or buffer function is bound when BUFFERED names it: a slice argument is a real
vector, a caller buffer is sized by the length rule of docs/c-api.md and returned as a
column vector. --list-skipped names the functions that are still not bound.

Usage: gen_mex.py [--check | --list | --list-skipped]
"""

import argparse
import difflib
import re
import sys
import textwrap
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_sht.h"
DOC = ROOT / "docs/c-api.md"
CARGO = ROOT / "Cargo.toml"
LICENSE = ROOT / "LICENSE-MIT"
OUT = ROOT / "matlab/generated"
PKG = "+ricemath/+sht"

SCALARS = {
    "size_t": "usize",
    "ptrdiff_t": "isize",
    "int32_t": "i32",
    "double": "real",
    "float": "real",
}
ARG_MACRO = {"real": "RM_ARG_REAL", "usize": "RM_ARG_USIZE", "i32": "RM_ARG_I32"}
RESULT_TYPES = ("rm_sht_output_real", "rm_sht_output_size", "rm_sht_output_polar")
UNITS = {
    "theta": "radians",
    "beta": "radians",
    "alpha": "radians",
    "gamma": "radians",
    "longitude": "radians",
    "x": "dimensionless",
    "cosine": "dimensionless",
}
STATUS_NAMES = ("invalid", "length", "overflow", "null", "internal")
GRID_SCRATCH = "rm_len_grid_scratch(grid_kind, grid_count, grid_longitudes, top)"
SPIN_SCRATCH = "rm_len_spin_scratch(top)"
ROT_SCRATCH = "rm_len_rot_scratch(top)"
GRID_MAP = "rm_len_mul(grid_count, grid_longitudes)"
# Length rule of docs/c-api.md for each caller buffer, as a C expression over the inputs.
# "extra" lists the length inputs that the C header does not have; "inplace" names the
# buffers that are both input and result; "scratch" is the work buffer length.
VPIX = "rm_len_pixels(n_side)"
VINTERNAL = {"work": "rm_len_vector_work(top, n_side)", "scratch": SPIN_SCRATCH}
BUFFERED: dict[str, dict[str, Any]] = {
    "gauss_legendre_rings": {
        "extra": [("count", "usize")],
        "len": {"cosines": "rm_len_of(count)", "weights": "rm_len_of(count)"},
    },
    "legendre_column": {"extra": [("len", "usize")], "len": {"out": "rm_len_of(len)"}},
    "ring_weights": {
        "len": {"cosines": "rm_len_of(rings_count)", "weights": "rm_len_of(rings_count)"},
    },
    "synthesis_at": {"len": {"out": "1U"}},
    "synthesis": {"len": {"map": GRID_MAP}, "scratch": GRID_SCRATCH},
    "analysis": {"len": {"coefficients": "rm_len_tri(top)"}, "scratch": GRID_SCRATCH},
    "synthesis_u": {
        "len": {"map": GRID_MAP, "uncertainty": GRID_MAP},
        "scratch": GRID_SCRATCH,
    },
    "analysis_u": {
        "len": {"coefficients": "rm_len_tri(top)", "variance": "rm_len_tri(top)"},
        "scratch": GRID_SCRATCH,
    },
    "wigner_d": {"len": {"out": "rm_len_wigner(l)"}},
    "rotate": {"inplace": ["coefficients"], "len": {}, "scratch": ROT_SCRATCH},
    "rotate_u": {
        "inplace": ["coefficients"],
        "len": {"uncertainty": "coefficients_len"},
        "scratch": ROT_SCRATCH,
    },
    "power_spectrum": {"len": {"out": "rm_len_add(top, 1U)"}},
    "power_spectrum_u": {
        "len": {
            "out": "rm_len_add(top, 1U)",
            "uncertainty": "rm_len_add(top, 1U)",
            "noise_bias": "rm_len_add(top, 1U)",
        },
    },
    "spin_column": {"extra": [("len", "usize")], "len": {"out": "rm_len_of(len)"}},
    "equal_area_rings": {"len": {"out": "rm_len_rings3(n_side)"}},
    "spin_synthesis": {"len": {"map": "rm_len_pixels(n_side)"}, "scratch": SPIN_SCRATCH},
    "spin_analysis": {"len": {"coefficients": "rm_len_sq1(top)"}, "scratch": SPIN_SCRATCH},
    "spin_analysis_refined": {
        "len": {
            "coefficients": "rm_len_sq1(top)",
            "residual": "rm_len_pixels(n_side)",
            "delta": "rm_len_sq1(top)",
        },
        "scratch": SPIN_SCRATCH,
    },
    "spin_synthesis_u": {
        "len": {"map": "rm_len_pixels(n_side)", "variance": "rm_len_pixels(n_side)"},
        "scratch": SPIN_SCRATCH,
    },
    "spin_analysis_u": {
        "len": {"coefficients": "rm_len_sq1(top)", "variance": "rm_len_sq1(top)"},
        "scratch": SPIN_SCRATCH,
    },
    "vector_synthesis": {
        "len": {"north": VPIX, "east": VPIX},
        "internal": VINTERNAL,
    },
    "gradient_field": {"len": {"north": VPIX, "east": VPIX}, "internal": VINTERNAL},
    "vector_analysis": {
        "len": {"gradient": "rm_len_tri(top)", "curl": "rm_len_tri(top)"},
        "internal": VINTERNAL,
    },
    "divergence": {"len": {"out": "rm_len_tri(top)"}, "internal": VINTERNAL},
    "vertical_curl": {"len": {"out": "rm_len_tri(top)"}, "internal": VINTERNAL},
    "laplacian": {"inplace": ["coefficients"], "len": {}},
    "inverse_laplacian": {"inplace": ["coefficients"], "len": {}},
    "gaussian_smooth": {"inplace": ["coefficients"], "len": {}},
    "laplacian_u": {
        "inplace": ["coefficients"],
        "len": {"uncertainty": "coefficients_len"},
    },
    "inverse_laplacian_u": {
        "inplace": ["coefficients"],
        "len": {"uncertainty": "coefficients_len"},
    },
    "gaussian_smooth_u": {
        "inplace": ["coefficients"],
        "len": {"uncertainty": "coefficients_len"},
    },
    "wigner_3j": {"len": {"out": "1U"}},
    "wigner_3j_range": {"len": {"out": "2U"}},
    "wigner_3j_all": {"len": {"out": "rm_len_w3j(j1, j2, m1, m2)", "first": "1U"}},
    "clebsch_gordan": {"len": {"out": "1U"}},
    "gaunt": {"len": {"out": "1U"}},
    "mask_coupling": {"len": {"out": "rm_len_sq1(top)"}},
    "bin_matrix": {"len": {"out": "rm_len_sq(rm_len_bins(edges_len))"}},
    "bin_spectrum": {"len": {"out": "rm_len_bins(edges_len)"}},
    "decouple": {
        "len": {"out": "rm_len_of(n)"},
        "internal": {"work": "rm_len_decouple_work(n)"},
    },
    "decouple_u": {
        "len": {"out": "rm_len_of(n)", "uncertainty": "rm_len_of(n)"},
        "internal": {"work": "rm_len_decouple_work(n)"},
    },
    "apodised_cap_spectrum": {
        "len": {"out": "rm_len_add(top, 1U)"},
        "internal": {"work": "rm_len_cap_work(top)"},
    },
}
SLICE_IN = {"rm_sht_input_real": "vec", "rm_sht_input_complex": "cvec", "rm_sht_input_size": "svec"}
BUFFER_OUT = {
    "rm_sht_output_real": "real",
    "rm_sht_output_size": "size",
    "rm_sht_output_complex": "complex",
    "rm_sht_output_complexvariance": "triple",
}


def strip32(name: str) -> str:
    """Return a type name without its _f32 suffix."""
    return name.removesuffix("_f32")


def parse_fields(body: str) -> list[tuple[str, str]]:
    """Return the (type, name) pairs of a struct body."""
    fields = []
    for raw in body.split(";"):
        decl = raw.strip()
        if not decl:
            continue
        ctype, names = decl.split(None, 1)
        if ctype == "const":
            ctype, names = names.split(None, 1)
        fields.extend((ctype, n.strip()) for n in names.split(","))
    return fields


def parse_header(text: str) -> tuple[dict, dict]:
    """Return (small structs, argument structs) found in the header text."""
    small, args = {}, {}
    for body, name in re.findall(
        r"typedef struct \{(.*?)\} (rm_sht_\w+|rm_ratio);", text, re.DOTALL
    ):
        if name == "rm_ratio":
            continue
        fields = parse_fields(re.sub(r"\s+", " ", body))
        if name.endswith("_args"):
            args[name[: -len("_args")]] = fields
        else:
            small[name] = fields
    return small, args


def parse_docs(text: str) -> dict[str, str]:
    """Return {function: description} from docs/c-api.md."""
    out = {}
    for name, desc in re.findall(
        r"^### (rm_sht_\w+)\n\n(.*?)\n\nFields:", text, re.DOTALL | re.MULTILINE
    ):
        out[name] = " ".join(desc.split())
    return out


def classify(name: str, fields: list, small: dict, docs: dict) -> tuple[str, Any]:
    """Return ('bound', info) or ('skipped', reason) for one f64 function."""
    short = name[len("rm_sht_") :]
    if short in BUFFERED:
        return "bound", buffered_info(name, fields, small, docs)
    result = None
    for ctype, fname in fields:
        base = strip32(ctype)
        if ctype in SCALARS:
            continue
        if base in small and not base.startswith(("rm_sht_input", "rm_sht_output")):
            continue
        if fname == "out" and base in RESULT_TYPES:
            result = base
        else:
            return "skipped", f"{ctype} {fname}"
    if result is None:
        return "skipped", "no out"
    if not docs.get(name, "").startswith("Returns"):
        return "skipped", "buffer result"
    return "bound", {
        "name": name,
        "fields": fields,
        "result": result,
        "doc": docs[name],
    }


def buffered_info(name: str, fields: list, small: dict, docs: dict) -> dict:
    """Return the description of one slice or buffer function."""
    spec = BUFFERED[name[len("rm_sht_") :]]
    inputs: list[tuple[str, str]] = []
    outputs: list[tuple[str, str]] = []
    for ctype, fname in fields:
        base = strip32(ctype)
        if ctype in SCALARS:
            inputs.append((fname, SCALARS[ctype]))
        elif base in SLICE_IN:
            inputs.append((fname, SLICE_IN[base]))
        elif fname in spec.get("internal", {}) or (
            base in BUFFER_OUT and fname == "scratch"
        ):
            continue
        elif base == "rm_sht_output_wide":
            sys.exit(f"gen_mex: {name} field {fname} needs an internal length")
        elif base in BUFFER_OUT:
            if fname in spec.get("inplace", []):
                inputs.append((fname, "cvec"))
            outputs.append((fname, BUFFER_OUT[base]))
        elif base in small:
            inputs.extend((f"{fname}_{sub}", SCALARS[st]) for st, sub in small[base])
        else:
            sys.exit(f"gen_mex: {name} field {fname} has an unknown type {ctype}")
    inputs.extend(spec.get("extra", []))
    return {
        "name": name,
        "fields": fields,
        "buffered": True,
        "spec": spec,
        "inputs": inputs,
        "outputs": outputs,
        "doc": docs[name],
    }


def buffered_inputs(info: dict, *, f32: bool) -> list[str]:
    """Return the C lines that read the inputs of a slice or buffer function."""
    flt = "float" if f32 else "double"
    sfx = "_f32" if f32 else ""
    inplace = info["spec"].get("inplace", [])
    lines = []
    for k, (fname, kind) in enumerate(info["inputs"]):
        at = f'a[{k}], "{fname}"'
        if kind == "usize":
            lines.append(f"    const size_t {fname} = rm_usize_arg({at});")
        elif kind == "i32":
            lines.append(f"    const int32_t {fname} = rm_i32_arg({at});")
        elif kind == "isize":
            lines.append(f"    const ptrdiff_t {fname} = rm_isize_arg({at});")
        elif kind == "svec":
            lines.extend(
                (
                    f"    size_t {fname}_len = 0U;",
                    f"    const size_t *const {fname} = rm_in_size({at}, &{fname}_len);",
                )
            )
        elif kind == "real":
            value = cast("double", f"rm_real_arg({at})", f32=f32)
            lines.append(f"    const {flt} {fname} = {value};")
        else:
            helper = "rm_in_real" if kind == "vec" else "rm_in_complex"
            elt = flt if kind == "vec" else f"rm_sht_complex{sfx}"
            const = "" if fname in inplace else "const "
            call = f"{helper}({at}, {str(f32).lower()}, &{fname}_len)"
            lines.extend(
                (
                    f"    size_t {fname}_len = 0U;",
                    f"    {const}{elt} *const {fname} = {call};",
                )
            )
    return lines


def buffered_outputs(info: dict, *, f32: bool) -> list[str]:
    """Return the C lines that size and allocate the result and work buffers."""
    flt = "float" if f32 else "double"
    sfx = "_f32" if f32 else ""
    spec = info["spec"]
    elts = {
        "real": flt,
        "complex": f"rm_sht_complex{sfx}",
        "triple": f"rm_sht_complexvariance{sfx}",
        "size": "size_t",
    }
    lines = []
    for ctype, fname in info["fields"]:
        if fname in spec.get("internal", {}):
            base = strip32(ctype)
            elt = {
                "rm_sht_output_real": flt,
                "rm_sht_output_complex": f"rm_sht_complex{sfx}",
                "rm_sht_output_wide": "double",
            }[base]
            lines.extend(
                (
                    f"    const size_t {fname}_len = {spec['internal'][fname]};",
                    f"    {elt} *const {fname} = rm_alloc({fname}_len, sizeof({elt}));",
                )
            )
    for fname, kind in info["outputs"]:
        if fname in spec.get("inplace", []):
            continue
        elt = elts[kind]
        lines.extend(
            (
                f"    const size_t {fname}_len = {spec['len'][fname]};",
                f"    {elt} *const {fname} = rm_alloc({fname}_len, sizeof({elt}));",
            )
        )
    if "scratch" in spec:
        lines.extend(
            (
                f"    const size_t scratch_len = {spec['scratch']};",
                f"    {flt} *const scratch = rm_alloc(scratch_len, sizeof({flt}));",
            )
        )
    return lines


def buffered_call(info: dict, small: dict, *, f32: bool) -> str:
    """Return the C text of the call function of one slice or buffer export."""
    short = info["name"][len("rm_sht_") :]
    sfx = "_f32" if f32 else ""
    lines = [
        f"static void rm_bcall_{short}{sfx}(const mxArray *const *a, mxArray **r, size_t want)",
        "{",
        *buffered_inputs(info, f32=f32),
        *buffered_outputs(info, f32=f32),
    ]
    inits = []
    for ctype, fname in info["fields"]:
        base = strip32(ctype)
        if ctype in SCALARS:
            inits.append(fname)
        elif (
            base in small
            and base not in SLICE_IN
            and base not in BUFFER_OUT
            and base != "rm_sht_output_wide"
        ):
            inits.append("{ " + ", ".join(f"{fname}_{sub}" for _, sub in small[base]) + " }")
        else:
            inits.append(f"{{ {fname}, {fname}_len }}")
    lines += [
        f"    const rm_sht_{short}{sfx}_args args = {{ {', '.join(inits)} }};",
        "    rm_sht_detail detail;",
        "    (void)memset(&detail, 0, sizeof detail);",
        f"    const int32_t status = rm_sht_{short}{sfx}(args, &detail);",
        "    if (status != RM_SHT_OK) {",
        "        raise_status(status, &detail);",
        "    }",
    ]
    maker = {
        "real": "rm_out_real",
        "complex": "rm_out_complex",
        "triple": "rm_out_triples",
        "size": "rm_out_size",
    }
    for k, (fname, kind) in enumerate(info["outputs"]):
        lines += [
            f"    if (want > {k}U) {{",
            f"        r[{k}] = {maker[kind]}({fname}, {fname}_len, {str(f32).lower()});",
            "    }",
        ]
    lines += ["}", ""]
    return "\n".join(lines)


def cast(ctype: str, expr: str, *, f32: bool) -> str:
    """Return a C cast of a double expression to a scalar type."""
    if ctype == "double" and not f32:
        return expr
    if ctype in ("double", "float"):
        return f"(float){expr}"
    return f"({ctype}){expr}"


def call_function(info: dict, small: dict, *, f32: bool) -> str:
    """Return the C text of the call function of one export."""
    suffix = "_f32" if f32 else ""
    short = info["name"][len("rm_sht_") :]
    flt = "float" if f32 else "double"
    zero = "0.0F" if f32 else "0.0"
    index = 0
    inits = []
    for ctype, _ in info["fields"]:
        base = strip32(ctype)
        if ctype in SCALARS:
            inits.append(cast(ctype, f"in[{index}]", f32=f32))
            index += 1
        elif base in small and not base.startswith(("rm_sht_input", "rm_sht_output")):
            parts = []
            for st, _ in small[base]:
                parts.append(cast(st, f"in[{index}]", f32=f32))
                index += 1
            inits.append("{ " + ", ".join(parts) + " }")
        else:
            inits.append("{ &out_value, 1 }")
    result = info["result"]
    widen = "(double)" if f32 else ""
    if result == "rm_sht_output_real":
        decl, res = f"{flt} out_value = {zero};", [f"{widen}out_value"]
    elif result == "rm_sht_output_size":
        decl, res = "size_t out_value = 0;", ["(double)out_value"]
    else:
        names = [n for _, n in small["rm_sht_polar_result"]]
        decl = f"rm_sht_polar_result{suffix} out_value = {{ {', '.join([zero] * len(names))} }};"
        res = [f"{widen}out_value.{n}" for n in names]
    lines = [
        f"static int32_t rm_call_{short}{suffix}(const double *in, double *res,",
        "                                      rm_sht_detail *detail)",
        "{",
        f"    {decl}",
        f"    const rm_sht_{short}{suffix}_args args = {{ {', '.join(inits)} }};",
        f"    const int32_t status = rm_sht_{short}{suffix}(args, detail);",
    ]
    lines += [f"    res[{i}] = {r};" for i, r in enumerate(res)]
    lines += ["    return status;", "}", ""]
    return "\n".join(lines)


def collect() -> tuple[list, list, dict]:
    """Return (bound, skipped, small) from the header and the docs."""
    small, args = parse_header(HEADER.read_text())
    docs = parse_docs(DOC.read_text())
    bound, skipped = [], []
    for name, fields in args.items():
        # C number forms are covered by the separate language task.
        if name.endswith(("_f32", "_ratio", "_i64")):
            continue
        kind, info = classify(name, fields, small, docs)
        if kind == "bound":
            if f"{name}_f32" not in args:
                sys.exit(f"gen_mex: {name} has no _f32 export")
            if not info.get("buffered"):
                info["inputs"] = flat_inputs(fields, small)
            bound.append(info)
        else:
            skipped.append((name[len("rm_sht_") :], info))
    return bound, skipped, small


def flat_inputs(fields: list, small: dict) -> list[tuple[str, str]]:
    """Return the flat list of (matlab name, kind) of the scalar inputs."""
    out = []
    for ctype, fname in fields:
        base = strip32(ctype)
        if ctype in SCALARS:
            out.append((fname, SCALARS[ctype]))
        elif base in small and not base.startswith(("rm_sht_input", "rm_sht_output")):
            out.extend((f"{fname}_{sub}", SCALARS[st]) for st, sub in small[base])
    return out


def cargo_version() -> str:
    """Return the package version of Cargo.toml."""
    match = re.search(r'^version\s*=\s*"([^"]+)"', CARGO.read_text(), re.MULTILINE)
    if not match:
        sys.exit("gen_mex: no version in Cargo.toml")
    return match.group(1)


def table_text(bound_all: list, small: dict) -> str:
    """Return the text of the gateway table header."""
    bound = [b for b in bound_all if not b.get("buffered")]
    buffered = [b for b in bound_all if b.get("buffered")]
    polar = [n for _, n in small["rm_sht_polar_result"]]
    lines = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "#ifndef RICEMATH_SHT_MEX_TABLE_H",
        "#define RICEMATH_SHT_MEX_TABLE_H",
        '#include "ricemath_sht.h"',
        "#include <stddef.h>",
        "#include <stdint.h>",
        f'#define RM_MEX_VERSION "{cargo_version()}"',
        f"#define RM_MAX_IN {max(len(b['inputs']) for b in bound)}",
        f"#define RM_MAX_OUT {max(4, len(polar))}",
        "typedef int32_t (*rm_call_fn)(const double *in, double *res, rm_sht_detail *detail);",
        "typedef struct {",
        "    const char *name;",
        "    const char *const *in_names;",
        "    const unsigned char *in_kinds;",
        "    size_t n_in;",
        "    const char *const *out_names;",
        "    size_t n_out;",
        "    rm_call_fn call64;",
        "    rm_call_fn call32;",
        "} rm_entry;",
        "typedef void (*rm_bcall_fn)(const mxArray *const *a, mxArray **r, size_t want);",
        "typedef struct {",
        "    const char *name;",
        "    size_t n_in;",
        "    size_t n_out;",
        "    rm_bcall_fn call64;",
        "    rm_bcall_fn call32;",
        "} rm_bentry;",
        "",
    ]
    polar_names = ", ".join(f'"{n}"' for n in polar)
    lines.append(f"static const char *const rm_out_polar[] = {{ {polar_names} }};")
    for info in bound:
        short = info["name"][len("rm_sht_") :]
        lines.extend(call_function(info, small, f32=f32) for f32 in (False, True))
        names = ", ".join(f'"{n}"' for n, _ in info["inputs"])
        kinds = ", ".join(ARG_MACRO[k] for _, k in info["inputs"])
        lines.extend(
            (
                f"static const char *const rm_in_{short}[] = {{ {names} }};",
                f"static const unsigned char rm_kind_{short}[] = {{ {kinds} }};",
            )
        )
    lines += ["", "static const rm_entry rm_table[] = {"]
    for info in bound:
        short = info["name"][len("rm_sht_") :]
        polar_result = info["result"] == "rm_sht_output_polar"
        outs = "rm_out_polar" if polar_result else "NULL"
        n_out = len(polar) if polar_result else 1
        lines.extend(
            (
                (
                    f'    {{ "{short}", rm_in_{short}, rm_kind_{short}, '
                    f"{len(info['inputs'])}U, {outs}, {n_out}U,"
                ),
                f"      rm_call_{short}, rm_call_{short}_f32 }},",
            )
        )
    lines += ["};", f"#define RM_TABLE_COUNT {len(bound)}U", ""]
    for info in buffered:
        lines.extend(buffered_call(info, small, f32=f32) for f32 in (False, True))
    lines.append("static const rm_bentry rm_btable[] = {")
    for info in buffered:
        short = info["name"][len("rm_sht_") :]
        lines.append(
            f'    {{ "{short}", {len(info["inputs"])}U, {len(info["outputs"])}U, '
            f"rm_bcall_{short}, rm_bcall_{short}_f32 }},"
        )
    lines += [
        "};",
        f"#define RM_BTABLE_COUNT {len(buffered)}U",
        f"#define RM_BMAX_OUT {max(len(b['outputs']) for b in buffered)}U",
        "#endif",
        "",
    ]
    return "\n".join(lines)


def copyright_line() -> str:
    """Return the copyright line of LICENSE-MIT."""
    for line in LICENSE.read_text().splitlines():
        if line.startswith("Copyright"):
            return line.strip()
    sys.exit("gen_mex: no copyright line in LICENSE-MIT")


def buffered_wrapper_text(info: dict) -> str:
    """Return the text of one wrapper of a slice or buffer function."""
    short = info["name"][len("rm_sht_") :]
    args = [n for n, _ in info["inputs"]]
    outs = [n for n, _ in info["outputs"]]
    left = outs[0] if len(outs) == 1 else "[" + ", ".join(outs) + "]"
    head = textwrap.wrap(info["doc"], 88)
    lines = [f"function {left} = {short}({', '.join(args)})"]
    lines.append(f"%{short.upper()} {head[0]}")
    lines += [f"%   {line}" for line in head[1:]]
    lines += ["%", f"%   {left} = ricemath.sht.{short}({', '.join(args)})", "%", "%   Inputs:"]
    what = {
        "real": "real scalar",
        "usize": "nonnegative integer scalar",
        "i32": "integer scalar",
        "isize": "integer scalar (may be negative)",
        "svec": "vector of nonnegative integers (may be empty)",
        "vec": "real vector (may be empty)",
        "cvec": "complex vector (may be empty)",
    }
    for name, kind in info["inputs"]:
        unit = UNITS.get(name, "count" if kind in ("usize", "i32") else "sample units")
        lines.append(f"%     {name}: {what[kind]}, unit {unit}")
    lines += [
        "%   A single input calls the single-precision export and gives single.",
        "%",
        "%   Outputs:",
    ]
    kinds = {
        "real": "column vector",
        "size": "column vector of counts",
        "complex": "complex column vector",
        "triple": "n-by-3 array of variance of re, variance of im and covariance",
    }
    lines += [f"%     {name}: {kinds[kind]}" for name, kind in info["outputs"]]
    lines += [
        "%",
        "%   Errors:",
        "%     ricemath:sht:<kind> with the C detail text; kind is one of",
        "%     " + ", ".join(STATUS_NAMES) + ".",
        "%",
        f"%   {copyright_line()}",
        f"{left} = ricemath_sht_call('{short}'{''.join(', ' + a for a in args)});",
        "end",
        "",
    ]
    return "\n".join(lines)


def wrapper_text(info: dict) -> str:
    """Return the text of one wrapper function file."""
    if info.get("buffered"):
        return buffered_wrapper_text(info)
    short = info["name"][len("rm_sht_") :]
    upper = short.upper()
    args = [n for n, _ in info["inputs"]]
    polar = info["result"] == "rm_sht_output_polar"
    head = textwrap.wrap(info["doc"], 88)
    lines = [f"function out = {short}({', '.join(args)})"]
    lines.append(f"%{upper} {head[0]}")
    lines += [f"%   {line}" for line in head[1:]]
    lines += [
        "%",
        f"%   out = ricemath.sht.{short}({', '.join(args)})",
        "%",
        "%   Inputs:",
    ]
    for name, kind in info["inputs"]:
        what = {
            "real": "real array",
            "usize": "nonnegative integer array",
            "i32": "integer array",
        }[kind]
        unit = UNITS.get(name, "count" if kind != "real" else "sample units")
        lines.append(f"%     {name}: {what}, unit {unit}")
    lines += [
        "%   A scalar input is broadcast. The other inputs must share one size.",
        "%   A single input calls the single-precision export and gives single.",
        "%",
        "%   Outputs:",
    ]
    if polar:
        lines.extend(
            (
                "%     out: struct with fields amplitude, amplitude_std_dev, phase,",
                "%     phase_std_dev (phase in radians), each an array of the input size.",
            )
        )
    else:
        lines.append("%     out: array of the input size.")
    lines += [
        "%",
        "%   Errors:",
        "%     ricemath:sht:<kind> with the C detail text; kind is one of",
        "%     " + ", ".join(STATUS_NAMES) + ".",
        "%",
        f"%   {copyright_line()}",
        f"out = ricemath_sht_call('{short}'{''.join(', ' + a for a in args)});",
        "end",
        "",
    ]
    return "\n".join(lines)


def version_text() -> str:
    """Return the text of the version wrapper."""
    return "\n".join(
        [
            "function out = version()",
            "%VERSION Returns the version text of the ricemath.sht library.",
            "%",
            "%   out = ricemath.sht.version()",
            "%",
            "%   Outputs:",
            "%     out: character vector, the package version of Cargo.toml.",
            "%",
            "%   Errors: none.",
            "%",
            f"%   {copyright_line()}",
            "out = ricemath_sht_call('version');",
            "end",
            "",
        ]
    )


def expected_files() -> dict[str, str]:
    """Return {relative path: text} of every generated file."""
    bound, _, small = collect()
    files = {"ricemath_sht_mex_table.h": table_text(bound, small)}
    files["miss_hit.cfg"] = "enable: false\n"
    files[f"{PKG}/version.m"] = version_text()
    for info in bound:
        files[f"{PKG}/{info['name'][len('rm_sht_') :]}.m"] = wrapper_text(info)
    return files


def check(files: dict[str, str]) -> str:
    """Return the text of the diff between disk and memory, empty when equal."""
    diff = []
    disk = {str(p.relative_to(OUT)) for p in OUT.rglob("*") if p.is_file()}
    for rel in sorted(disk | set(files)):
        path = OUT / rel
        old = path.read_text().splitlines(keepends=True) if path.is_file() else []
        new = files.get(rel, "").splitlines(keepends=True)
        if rel not in files or not path.is_file() or old != new:
            diff += difflib.unified_diff(old, new, f"disk/{rel}", f"generated/{rel}")
            if rel not in files or not path.is_file():
                diff.append(
                    f"gen_mex: {rel} is {'stale' if rel not in files else 'missing'}\n"
                )
    return "".join(diff)


def main() -> int:
    """Run the generator."""
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--check", action="store_true", help="fail when files differ")
    group.add_argument("--list", action="store_true", help="print the bound functions")
    group.add_argument(
        "--list-skipped", action="store_true", help="print the skipped ones"
    )
    opts = parser.parse_args()
    if opts.list or opts.list_skipped:
        bound, skipped, _ = collect()
        if opts.list:
            print("\n".join(b["name"][len("rm_sht_") :] for b in bound))
        else:
            print("\n".join(f"{n}\t{why}" for n, why in skipped))
        return 0
    files = expected_files()
    if opts.check:
        diff = check(files)
        if diff:
            sys.stdout.write(diff)
            print(
                "gen_mex: matlab/generated/ is out of date; run tools/matlab/gen_mex.py"
            )
            return 1
        print(f"gen_mex: {len(files)} generated files match")
        return 0
    for rel, text in files.items():
        path = OUT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    for path in sorted(OUT.rglob("*")):
        if path.is_file() and str(path.relative_to(OUT)) not in files:
            sys.exit(f"gen_mex: stale file {path}; remove it by hand")
    return 0


if __name__ == "__main__":
    sys.exit(main())
