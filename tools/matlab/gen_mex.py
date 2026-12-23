"""Generate the MATLAB/Octave gateway table and wrappers from the C header.

Writes into matlab/generated/:
  ricemath_sht_mex_table.h        the gateway table (one call function per bound export)
  +ricemath/+sht/<name>.m         one wrapper per bound function, and version.m
  miss_hit.cfg                    turns the style tools off for generated files

A function is bound when its documentation starts with "Returns" and every field of its
argument struct is a scalar, a small struct of scalars, or the one `out` result buffer.
All other functions (slices, caller buffers) are skipped; --list-skipped names them.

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

SCALARS = {"size_t": "usize", "int32_t": "i32", "double": "real", "float": "real"}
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
        r"typedef struct \{(.*?)\} (rm_sht_\w+);", text, re.DOTALL
    ):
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
        if name.endswith("_f32"):
            continue
        kind, info = classify(name, fields, small, docs)
        if kind == "bound":
            if f"{name}_f32" not in args:
                sys.exit(f"gen_mex: {name} has no _f32 export")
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


def table_text(bound: list, small: dict) -> str:
    """Return the text of the gateway table header."""
    polar = [n for _, n in small["rm_sht_polar_result"]]
    lines = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "#ifndef RICEMATH_SHT_MEX_TABLE_H",
        "#define RICEMATH_SHT_MEX_TABLE_H",
        '#include "ricemath_sht.h"',
        "#include <stddef.h>",
        "#include <stdint.h>",
        f'#define RM_MEX_VERSION "{cargo_version()}"',
        "#define RM_ARG_REAL 0",
        "#define RM_ARG_USIZE 1",
        "#define RM_ARG_I32 2",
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
    lines += ["};", f"#define RM_TABLE_COUNT {len(bound)}U", "#endif", ""]
    return "\n".join(lines)


def copyright_line() -> str:
    """Return the copyright line of LICENSE-MIT."""
    for line in LICENSE.read_text().splitlines():
        if line.startswith("Copyright"):
            return line.strip()
    sys.exit("gen_mex: no copyright line in LICENSE-MIT")


def wrapper_text(info: dict) -> str:
    """Return the text of one wrapper function file."""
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
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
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
