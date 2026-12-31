"""Write the Swift wrapper of the C library and the function table of the Swift page."""

import argparse
import pathlib
import re
import sys
from dataclasses import dataclass
from itertools import starmap

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_kotlin import camel

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_sht.h"
OUT = ROOT / "swift" / "Sources" / "RiceMathSht"
PAGE = ROOT / "swift" / "README.md"
FUNCTIONS = ROOT / "docs" / "pages" / "functions.md"
START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
BANNER = (
    "// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_sht.h.\n"
)

ELEM = {
    "real": "{T}",
    "complex": "Complex<{T}>",
    "complexvariance": "ComplexVariance<{T}>",
    "polar": "PolarResult<{T}>",
    "size": "Int",
    "wide": "Double",
}
CONVERTED = ("complex", "complexvariance", "polar")
INTS = {"size_t": "Int", "ptrdiff_t": "Int", "int32_t": "Int32"}


@dataclass
class Field:
    """One field of an argument structure."""

    ctype: str
    name: str


@dataclass
class Func:
    """One C function with the fields of its argument structure."""

    name: str
    fields: list[Field]

    @property
    def f32(self) -> bool:
        """Return true for the float form."""
        return self.name.endswith("_f32")

    @property
    def base(self) -> str:
        """Return the name without the prefix and the float suffix."""
        return re.sub(r"_f32$", "", self.name[len("rm_sht_") :])


@dataclass
class Param:
    """One Swift parameter with its pieces of code."""

    label: str
    decl: str
    prep: list[str]
    value: str
    after: list[str]


def parse_header(text: str) -> list[Func]:
    """Return the functions of the header in the order of the header."""
    structs: dict[str, list[Field]] = {}
    pattern = r"typedef struct \{\n((?:    .*\n)+?)\} (\w+_args);"
    for match in re.finditer(pattern, text):
        fields = re.findall(r"^\s+(\w+) (\w+);$", match.group(1), re.MULTILINE)
        structs[match.group(2)] = list(starmap(Field, fields))
    found = re.finditer(r"^int32_t (rm_sht_\w+)\((\w+_args) args", text, re.MULTILINE)
    return [
        Func(m.group(1), structs[m.group(2)])
        for m in found
        if not m[1].endswith(("_ratio", "_i64"))
    ]


def classify(ctype: str) -> tuple[str, str]:
    """Return the class of a C field type and its detail."""
    base = re.sub(r"_f32$", "", ctype)
    if ctype in INTS:
        return "int", INTS[ctype]
    if ctype in ("double", "float"):
        return "float", ""
    simple = {
        "rm_sht_grid": "grid",
        "rm_sht_complex": "cx",
        "rm_sht_complexvariance": "cv",
    }
    if base in simple:
        return simple[base], ""
    match = re.match(r"rm_sht_(input|output)_(\w+)$", base)
    if match is None:
        message = f"unknown C type {ctype}"
        raise ValueError(message)
    return match.group(1), match.group(2)


def array_param(field: Field, kind: str, which: str, flt: str) -> Param:
    """Return the parameter for an input or output array."""
    name = camel(field.name)
    elem = ELEM[kind].format(T=flt)
    convert = kind in CONVERTED
    source = f"toC({name})" if convert else name
    prep = [f"let {name}P = shtAlloc({source})", f"defer {{ {name}P.deallocate() }}"]
    if which == "input":
        decl = f"{name}: [{elem}]"
        value = f"{field.ctype}(ptr: UnsafePointer({name}P), len: {name}.count)"
        return Param(name, decl, prep, value, [])
    value = f"{field.ctype}(ptr: {name}P, len: {name}.count)"
    read = f"shtRead({name}P, {name}.count)"
    after = [f"{name} = {'fromC(' + read + ')' if convert else read}"]
    return Param(name, f"{name}: inout [{elem}]", prep, value, after)


def scalar_param(field: Field, kind: str, detail: str, flt: str) -> Param:
    """Return the parameter for a scalar field."""
    name = camel(field.name)
    sfx = "_f32" if flt == "Float" else ""
    if kind == "int":
        return Param(name, f"{name}: {detail}", [], name, [])
    if kind == "float":
        return Param(name, f"{name}: {flt}", [], name, [])
    if kind == "grid":
        value = f"rm_sht_grid(kind: {name}.family.rawValue, count: {name}.count, "
        value += f"longitudes: {name}.longitudes)"
        return Param(name, f"{name}: Grid", [], value, [])
    if kind == "cx":
        value = f"rm_sht_complex{sfx}(re: {name}.re, im: {name}.im)"
        return Param(name, f"{name}: Complex<{flt}>", [], value, [])
    value = f"rm_sht_complexvariance{sfx}(re: {name}.re, im: {name}.im, "
    value += f"covariance: {name}.covariance)"
    return Param(name, f"{name}: ComplexVariance<{flt}>", [], value, [])


def build_params(fn: Func) -> tuple[list[Param], bool]:
    """Return the parameters of a function and whether it returns one size."""
    flt = "Float" if fn.f32 else "Double"
    outs = [f for f in fn.fields if classify(f.ctype)[0] == "output"]
    sole = (
        len(outs) == 1
        and outs[0].name == "out"
        and classify(outs[0].ctype)[1] == "size"
    )
    params = []
    for field in fn.fields:
        kind, detail = classify(field.ctype)
        if kind in ("input", "output"):
            if sole and field.name == "out":
                value = f"{field.ctype}(ptr: outP, len: 1)"
                prep = ["let outP = shtAlloc([0])", "defer { outP.deallocate() }"]
                params.append(Param("out", "", prep, value, []))
            else:
                params.append(array_param(field, detail, kind, flt))
        else:
            params.append(scalar_param(field, kind, detail, flt))
    return params, sole


def signature(fn: Func) -> tuple[str, list[Param], bool]:
    """Return the Swift name, its parameters and the single size result flag."""
    params, sole = build_params(fn)
    return camel(fn.base), params, sole


def has_float(params: list[Param]) -> bool:
    """Return true when a parameter type names Float."""
    return any("Float" in p.decl for p in params)


def emit(fn: Func, name: str, params: list[Param], *, sole: bool) -> str:
    """Return the Swift source of one wrapper."""
    shown = [p for p in params if p.decl]
    head = ", ".join(p.decl for p in shown)
    ret = " -> Int" if sole else ""
    lines = [
        f"/// Call the C function `{fn.name}`.",
        "/// - Throws: ``ShtError`` when the C library rejects an input.",
    ]
    pad = "    "
    lines.append(f"public func {name}({head}) throws{ret} {{")
    for p in params:
        lines += [pad + line for line in p.prep]
    call_args = ", ".join(
        f"{f.name}: {p.value}" for f, p in zip(fn.fields, params, strict=True)
    )
    lines.extend(
        (
            pad + "var detail = rm_sht_detail()",
            pad + f"let status = {fn.name}({fn.name}_args({call_args}), &detail)",
        )
    )
    lines.append(pad + "try shtCheck(status, detail)")
    for p in params:
        lines += [pad + line for line in p.after]
    if sole:
        lines.append(pad + "return shtRead(outP, 1)[0]")
    lines.append("}")
    return "\n".join(lines) + "\n"


def functions_source(
    funcs: list[Func],
) -> tuple[str, dict[str, tuple[str, list[Param], bool]]]:
    """Return the source of the function file and the Swift signature of each C function."""
    infos: dict[str, tuple[str, list[Param], bool]] = {}
    seen: set[tuple[str, tuple[str, ...]]] = set()
    parts = [BANNER, "import CRiceMathSht\n"]
    for fn in sorted(funcs, key=lambda f: f.f32):
        name, params, sole = signature(fn)
        key = (name, tuple(p.decl.split(": ", 1)[-1] for p in params if p.decl))
        if fn.f32 and (key in seen or not has_float(params)):
            name += "F32"
            key = (name, key[1])
        seen.add(key)
        infos[fn.name] = (name, params, sole)
    for fn in funcs:
        name, params, sole = infos[fn.name]
        parts.append(emit(fn, name, params, sole=sole))
    return "\n".join(parts), infos


SUPPORT = (
    BANNER
    + """
import CRiceMathSht

/// A complex number.
public struct Complex<T: BinaryFloatingPoint & Sendable>: Sendable, Equatable {
    /// The real part.
    public var re: T
    /// The imaginary part.
    public var im: T

    /// Make a complex number.
    public init(re: T, im: T) {
        self.re = re
        self.im = im
    }
}

/// The variance of the real part, the variance of the imaginary part and the covariance.
public struct ComplexVariance<T: BinaryFloatingPoint & Sendable>: Sendable, Equatable {
    /// The variance of the real part.
    public var re: T
    /// The variance of the imaginary part.
    public var im: T
    /// The covariance of the real part and the imaginary part.
    public var covariance: T

    /// Make a variance.
    public init(re: T, im: T, covariance: T) {
        self.re = re
        self.im = im
        self.covariance = covariance
    }
}

/// The result of `polar`: an amplitude and a phase, each with a standard deviation.
public struct PolarResult<T: BinaryFloatingPoint & Sendable>: Sendable, Equatable {
    /// The amplitude.
    public var amplitude: T
    /// The standard deviation of the amplitude.
    public var amplitudeStdDev: T
    /// The phase in radians.
    public var phase: T
    /// The standard deviation of the phase in radians.
    public var phaseStdDev: T

    /// Make a result.
    public init(amplitude: T, amplitudeStdDev: T, phase: T, phaseStdDev: T) {
        self.amplitude = amplitude
        self.amplitudeStdDev = amplitudeStdDev
        self.phase = phase
        self.phaseStdDev = phaseStdDev
    }
}

/// A grid of rings on the sphere.
public struct Grid: Sendable, Equatable {
    /// The family of the rings.
    public enum Family: Int32, Sendable {
        /// Gauss-Legendre rings.
        case gaussLegendre = 0
        /// Clenshaw-Curtis rings.
        case clenshawCurtis = 1
        /// Fejer rings.
        case fejer = 2
        /// Driscoll-Healy rings.
        case driscollHealy = 3
    }

    /// The family of the rings.
    public var family: Family
    /// The number of rings.
    public var count: Int
    /// The number of samples on each ring.
    public var longitudes: Int

    /// Make a grid.
    public init(family: Family, count: Int, longitudes: Int) {
        self.family = family
        self.count = count
        self.longitudes = longitudes
    }
}

/// The kind of an error.
public enum ShtErrorKind: Int32, Sendable {
    /// The input is not valid.
    case invalid = 1
    /// A buffer has the wrong length.
    case length = 2
    /// A size or an address range overflows.
    case overflow = 3
    /// A buffer that is not empty is null.
    case nullBuffer = 4
    /// The library failed inside.
    case `internal` = 5
}

/// The error of a rejected call.
public struct ShtError: Error, Sendable, Equatable {
    /// The kind of the error.
    public var kind: ShtErrorKind
    /// The name of the argument that the library rejected.
    public var argument: String
    /// The reason.
    public var reason: String
}

func shtAlloc<C>(_ values: [C]) -> UnsafeMutablePointer<C> {
    let pointer = UnsafeMutablePointer<C>.allocate(capacity: max(values.count, 1))
    values.withUnsafeBufferPointer { buffer in
        if let start = buffer.baseAddress {
            pointer.initialize(from: start, count: buffer.count)
        }
    }
    return pointer
}

func shtRead<C>(_ pointer: UnsafeMutablePointer<C>, _ count: Int) -> [C] {
    Array(UnsafeBufferPointer(start: pointer, count: count))
}

private func shtText<B>(_ bytes: inout B) -> String {
    withUnsafeBytes(of: &bytes) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func shtCheck(_ status: Int32, _ detail: rm_sht_detail) throws {
    if status == 0 {
        return
    }
    var copy = detail
    let kind = ShtErrorKind(rawValue: status) ?? .internal
    throw ShtError(kind: kind, argument: shtText(&copy.argument), reason: shtText(&copy.reason))
}
"""
)


def bridge_source() -> str:
    """Return the source of the conversions between Swift values and C values."""
    parts = [BANNER, "import CRiceMathSht\n"]
    shapes = {
        "complex": ("Complex", "rm_sht_complex", ("re", "im")),
        "complexvariance": (
            "ComplexVariance",
            "rm_sht_complexvariance",
            ("re", "im", "covariance"),
        ),
        "polar": (
            "PolarResult",
            "rm_sht_polar_result",
            ("amplitude", "amplitude_std_dev", "phase", "phase_std_dev"),
        ),
    }
    for flt, sfx in (("Double", ""), ("Float", "_f32")):
        for kind in CONVERTED:
            swift, cname, fields = shapes[kind]
            c_swift = ", ".join(f"{camel(f)}: $0.{f}" for f in fields)
            s_args = ", ".join(f"{f}: $0.{camel(f)}" for f in fields)
            to_c = (
                f"func toC(_ values: [{swift}<{flt}>]) -> [{cname}{sfx}] {{\n"
                f"    values.map {{ {cname}{sfx}({s_args}) }}\n}}\n"
            )
            from_c = (
                f"func fromC(_ values: [{cname}{sfx}]) -> [{swift}<{flt}>] {{\n"
                f"    values.map {{ {swift}<{flt}>({c_swift}) }}\n}}\n"
            )
            parts.extend((to_c, from_c))
    return "\n".join(parts)


def doc_sections(text: str) -> dict[str, tuple[str, str]]:
    """Return the Inputs line and the Result line of each function of functions.md."""
    text = text.partition("\n## Fortran")[0]
    found: dict[str, tuple[str, str]] = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        names, _, body = block.partition("\n")
        ins = re.search(r"^\*\*Inputs:\*\* (.*)$", body, re.MULTILINE)
        res = re.search(r"^\*\*Result:\*\* (.*)$", body, re.MULTILINE)
        pair = (
            ins.group(1) if ins else "none",
            res.group(1) if res else "see the C page",
        )
        for name in names.split(","):
            found[name.strip()] = pair
    return found


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return text.replace("|", "\\|").replace("\n", " ")


def table(funcs: list[Func], infos: dict[str, tuple[str, list[Param], bool]]) -> str:
    """Return the function table of the page."""
    docs = doc_sections(FUNCTIONS.read_text(encoding="utf-8"))
    rows = [
        "| C name | Swift call | Inputs | Result |",
        "| --- | --- | --- | --- |",
    ]
    for fn in funcs:
        if fn.f32:
            continue
        name, params, _ = infos[fn.name]
        labels = "".join(f"{p.label}:" for p in params if p.decl)
        twin = infos.get(fn.name + "_f32")
        form = ""
        if twin is not None:
            alt = twin[0]
            form = (
                f" The `Float` form is `{alt}`."
                if alt != name
                else " It has a `Float` form."
            )
        ins, res = docs.get(fn.base, ("none", "see the C page"))
        args = ", ".join(camel(f.name) for f in fn.fields)
        rows.append(
            f"| `{fn.base}({args})` | `{name}({labels})` | {cell(ins)} | {cell(res)}{form} |"
        )
    return "\n".join(rows)


def render_page(current: str, rows: str) -> str:
    """Return the page with the table between the markers replaced."""
    if START not in current or END not in current:
        message = f"swift/README.md has no {START} and {END}"
        raise ValueError(message)
    head, _, rest = current.partition(START)
    _, _, tail = rest.partition(END)
    return f"{head}{START}\n{rows}\n{END}{tail}"


def outputs() -> dict[pathlib.Path, str]:
    """Return each generated file with its text."""
    funcs = parse_header(HEADER.read_text(encoding="utf-8"))
    source, infos = functions_source(funcs)
    files = {
        ROOT / "swift/not-in-this-package.tsv": "".join(
            f"{name}\tThe forms of this language come with its own task.\n"
            for name in re.findall(
                r"int32_t (rm_sht_\w+)\(", HEADER.read_text(encoding="utf-8")
            )
            if name.endswith(("_ratio", "_i64"))
        ),
        OUT / "Support.swift": SUPPORT,
        OUT / "Bridge.swift": bridge_source(),
        OUT / "Functions.swift": source,
    }
    if PAGE.is_file():
        files[PAGE] = render_page(PAGE.read_text(encoding="utf-8"), table(funcs, infos))
    return files


def main() -> int:
    """Run the generator."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    status = 0
    for path, text in outputs().items():
        name = path.relative_to(ROOT)
        if args.check:
            same = path.is_file() and path.read_text(encoding="utf-8") == text
            if not same:
                sys.stderr.write(f"{name}: differs from the generator output\n")
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main())
