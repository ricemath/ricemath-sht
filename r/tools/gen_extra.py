"""Write r/src/bridge_extra.h and r/src/bridge_extra_methods.h from the C header.

The files hold the R boundary of the vector, Wigner and mask functions.
Usage: gen_extra.py [--check]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_sht.h"
NAMES = """vector_work_len vector_synthesis gradient_field vector_analysis divergence vertical_curl
laplacian inverse_laplacian gaussian_smooth laplacian_u inverse_laplacian_u gaussian_smooth_u
wigner_3j wigner_3j_range wigner_3j_all clebsch_gordan gaunt mask_coupling bin_matrix
bin_spectrum decouple_work_len decouple decouple_u apodised_cap apodised_cap_work_len
apodised_cap_spectrum""".split()
IN_PLACE = {"coefficients"}
HIDDEN = {"work", "scratch"}


def fields_of(text: str, struct: str) -> list[tuple[str, str]]:
    """Return the (type, name) pairs of one argument struct."""
    body = re.search(r"typedef struct \{([^{}]*)\} " + struct + ";", text, re.DOTALL)
    if body is None:
        raise SystemExit(f"missing {struct}")
    out = []
    for decl in body.group(1).split(";"):
        decl = decl.strip()
        if decl:
            kind, name = decl.rsplit(None, 1)
            out.append((kind, name))
    return out


def function(text: str, name: str, suffix: str) -> str:
    """Return the C text of one boundary function."""
    ct = "float" if suffix else "double"
    cx = f"rm_sht_complex{suffix}"
    cv = f"rm_sht_complexvariance{suffix}"
    full = name + suffix
    lines = [f"static SEXP call_{full}(SEXP args) {{",
             f"    rm_sht_{full}_args a;", "    rm_sht_detail detail = {0};"]
    protect = 0
    outs: list[tuple[str, str, str]] = []
    in_place = "laplacian" in name or "gaussian" in name
    for kind, fname in fields_of(text, f"rm_sht_{full}_args"):
        base = kind.removesuffix(suffix) if suffix and kind.endswith(suffix) else kind
        n, p = f"n_{fname}", f"p_{fname}"
        if kind == "size_t":
            lines.append(f'    a.{fname} = natural(field(args, "{fname}"), "{fname}");')
        elif kind == "ptrdiff_t":
            lines.append(f'    a.{fname} = signed_size(field(args, "{fname}"), "{fname}");')
        elif kind == ct:
            lines.append(f'    a.{fname} = ({ct})scalar(field(args, "{fname}"), "{fname}");')
        elif base == "rm_sht_input_real":
            lines += [f'    SEXP in_{fname} = PROTECT(Rf_coerceVector(field(args, "{fname}"), REALSXP));',
                      f"    size_t {n} = (size_t)XLENGTH(in_{fname});",
                      f"    {ct} *{p} = ({ct} *)R_alloc({n}, sizeof({ct}));",
                      f"    for (size_t i = 0; i < {n}; ++i) {p}[i] = ({ct})REAL(in_{fname})[i];",
                      f"    a.{fname} = (rm_sht_input_real{suffix}){{{p}, {n}}};"]
            protect += 1
        elif base == "rm_sht_input_size":
            lines += [f'    SEXP in_{fname} = PROTECT(Rf_coerceVector(field(args, "{fname}"), REALSXP));',
                      f"    size_t {n} = (size_t)XLENGTH(in_{fname});",
                      f"    size_t *{p} = (size_t *)R_alloc({n}, sizeof(size_t));",
                      f'    for (size_t i = 0; i < {n}; ++i) {p}[i] = natural(Rf_ScalarReal(REAL(in_{fname})[i]), "{fname}");',
                      f"    a.{fname} = (rm_sht_input_size){{{p}, {n}}};"]
            protect += 1
        elif base == "rm_sht_input_complex" or (base == "rm_sht_output_complex" and in_place and fname in IN_PLACE):
            lines += [f'    SEXP in_{fname} = PROTECT(Rf_coerceVector(field(args, "{fname}"), CPLXSXP));',
                      f"    size_t {n} = (size_t)XLENGTH(in_{fname});",
                      f"    {cx} *{p} = ({cx} *)R_alloc({n}, sizeof({cx}));",
                      f"    for (size_t i = 0; i < {n}; ++i) {{ {p}[i].re = ({ct})COMPLEX(in_{fname})[i].r; {p}[i].im = ({ct})COMPLEX(in_{fname})[i].i; }}"]
            if base == "rm_sht_input_complex":
                lines.append(f"    a.{fname} = (rm_sht_input_complex{suffix}){{{p}, {n}}};")
            else:
                lines.append(f"    a.{fname} = (rm_sht_output_complex{suffix}){{{p}, {n}}};")
                outs.append((fname, "complex", cx))
            protect += 1
        elif base.startswith("rm_sht_output_"):
            what = base.removeprefix("rm_sht_output_")
            elem = {"real": ct, "wide": "double", "size": "size_t", "complex": cx,
                    "complexvariance": cv}[what]
            tname = base + (suffix if what != "wide" and what != "size" else "")
            lines += [f'    size_t {n} = natural(field(args, "{fname}"), "{fname}");',
                      f"    {elem} *{p} = ({elem} *)R_alloc({n}, sizeof({elem}));",
                      f"    memset({p}, 0, {n} * sizeof({elem}));",
                      f"    a.{fname} = ({tname}){{{p}, {n}}};"]
            if fname not in HIDDEN:
                outs.append((fname, what, elem))
        else:
            raise SystemExit(f"unknown field type {kind}")
    lines.append(f"    status_error(rm_sht_{full}(a, &detail), &detail);")
    k = len(outs)
    lines += [f"    SEXP result = PROTECT(Rf_allocVector(VECSXP, {k}));",
              f"    SEXP names = PROTECT(Rf_allocVector(STRSXP, {k}));"]
    for i, (fname, what, elem) in enumerate(outs):
        n, p = f"n_{fname}", f"p_{fname}"
        if what == "complex":
            lines += [f"    SEXP out_{fname} = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t){n}));",
                      f"    for (size_t i = 0; i < {n}; ++i) {{ COMPLEX(out_{fname})[i].r = {p}[i].re; COMPLEX(out_{fname})[i].i = {p}[i].im; }}"]
        elif what == "complexvariance":
            lines += [f"    SEXP out_{fname} = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t){n} * 3));",
                      f"    for (size_t i = 0; i < {n}; ++i) {{ REAL(out_{fname})[3*i+0] = {p}[i].re; REAL(out_{fname})[3*i+1] = {p}[i].im; REAL(out_{fname})[3*i+2] = {p}[i].covariance; }}"]
        else:
            lines += [f"    SEXP out_{fname} = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t){n}));",
                      f"    for (size_t i = 0; i < {n}; ++i) REAL(out_{fname})[i] = (double){p}[i];"]
        lines += [f"    SET_VECTOR_ELT(result, {i}, out_{fname});",
                  f'    SET_STRING_ELT(names, {i}, Rf_mkChar("{fname}"));']
    lines += ["    Rf_setAttrib(result, R_NamesSymbol, names);",
              f"    UNPROTECT({protect + 2 + k});", "    return result;", "}", ""]
    return "\n".join(lines)


def build() -> tuple[str, str]:
    """Return the text of the two generated files."""
    text = HEADER.read_text()
    head = "/* Made by r/tools/gen_extra.py from capi/include/ricemath_sht.h. Do not edit. */\n"
    body = head + "static ptrdiff_t signed_size(SEXP x, const char *name) {\n" \
        "    double v = scalar(x, name);\n" \
        "    if (!R_FINITE(v) || v != floor(v) || fabs(v) > 9007199254740991.0)\n" \
        '        Rf_error("%s must be an exact integer", name);\n' \
        "    return (ptrdiff_t)v;\n}\n"
    table = head
    for name in NAMES:
        for suffix in ("", "_f32"):
            body += function(text, name, suffix)
            table += f'    {{"sht_{name}{suffix}", (DL_FUNC)&call_{name}{suffix}, 1}},\n'
    return body, table


def main() -> None:
    """Write or check the files."""
    body, table = build()
    targets = {ROOT / "r/src/bridge_extra.h": body, ROOT / "r/src/bridge_extra_methods.h": table}
    for path, want in targets.items():
        if "--check" in sys.argv:
            if path.read_text() != want:
                raise SystemExit(f"{path} is not up to date")
        else:
            path.write_text(want)


if __name__ == "__main__":
    main()
