"""Add the vector, Wigner and mask functions to the C# binding. Run once from the repository root."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAMES = [
    "vector_work_len", "vector_synthesis", "gradient_field", "vector_analysis", "divergence",
    "vertical_curl", "laplacian", "inverse_laplacian", "gaussian_smooth", "laplacian_u",
    "inverse_laplacian_u", "gaussian_smooth_u", "wigner_3j", "wigner_3j_range", "wigner_3j_all",
    "clebsch_gordan", "gaunt", "mask_coupling", "bin_matrix", "bin_spectrum", "decouple_work_len",
    "decouple", "decouple_u", "apodised_cap", "apodised_cap_work_len", "apodised_cap_spectrum",
]  # fmt: skip


def pascal(snake: str) -> str:
    return "".join(w[0].upper() + w[1:] for w in snake.split("_"))


def native(header: str) -> str:
    out = []
    for suffix, real in (("", "double"), ("_f32", "float")):
        for name in NAMES:
            full = f"rm_sht_{name}{suffix}"
            m = re.search(r"typedef struct \{\n([^{}]*?)\} " + full + r"_args;", header, re.S)
            fields = re.findall(r"\s+(\S+) (\w+);", m[1])
            cls = pascal(name) + ("F32" if suffix else "")
            out.append("    [StructLayout(LayoutKind.Sequential)]")
            out.append(f"    internal struct {cls}Args\n    {{")
            for t, f in fields:
                ct = "Slice" if t.startswith("rm_sht_") else {"size_t": "nuint", "ptrdiff_t": "nint", "double": "double", "float": "float"}[t]
                out.append(f"        public {ct} {'@' if f == 'out' else ''}{f};")
            out.append("    }\n")
            out.append(f'    [LibraryImport(Library, EntryPoint = "{full}")]')
            out.append(f"    internal static partial int {cls}({cls}Args args, Detail* detail);\n")
    return "\n".join(out)


def sig(params):
    return ", ".join(f"{t} {n}" for t, n in params)


def method(real, name, ret, params, body, doc, f32_name=False):
    suffix = "F32" if real == "float" and f32_name else ""
    cls = pascal(name)
    native_cls = cls + ("F32" if real == "float" else "")
    lines = [f"    /// <summary>{doc}</summary>", f"    public static {ret} {cls}{suffix}({sig(params)})", "    {"]
    lines += ["        " + b if b else "" for b in body.replace("NATIVE", native_cls).replace("REAL", real).split("\n")]
    lines += ["    }", ""]
    return "\n".join(lines)


def run(real, v):  # v is "" or "32" for return types
    r = real
    m = []
    S = "Slice"
    # shared pieces
    work = lambda top, nside: (
        f"int workLen = (int)VectorWorkLen{'F32' if r == 'float' else ''}({top}, {nside});\n"
        f"var work = new {r}[2 * workLen];\nvar scratch = new {r}[SpinScratchLen{'F32' if r == 'float' else ''}({top})];"
    )
    return m


def build(real):
    r = real
    f = "F32" if r == "float" else ""
    v = "32" if r == "float" else ""
    cm = []
    fixedwork = "ps = scratch, pw = work"

    def vec_prep(top, nside, extra=""):
        return (
            f"Bounded({top}, \"top\", MaxSpin);\nBounded({nside}, \"n_side\", MaxSpin);\n"
            f"int workLen = (int)VectorWorkLen{f}({top}, {nside});\n"
            f"var work = new {r}[2 * workLen];\nvar scratch = new {r}[(int)SpinScratchLen({top})];"
        )

    cm.append(method(r, "vector_work_len", "long", [("int", "top"), ("int", "nSide")],
        f"Bounded(top, \"top\", MaxSpin);\nBounded(nSide, \"n_side\", MaxSpin);\nnuint o = 0;\nNative.Detail d = default;\nvar a = new Native.NATIVEArgs {{ top = U(top), n_side = U(nSide), @out = Out(&o, 1) }};\nCheck(Native.NATIVE(a, &d), &d);\nreturn (long)o;",
        "Return the number of complex work items of the vector functions.", True))
    wind = f"Wind{v}"
    cm.append(method(r, "vector_synthesis", wind, [(f"ReadOnlySpan<{r}>", "gradient"), (f"ReadOnlySpan<{r}>", "curl"), ("int", "top"), (r, "radius"), ("int", "nSide")],
        vec_prep("top", "nSide") + f"\nint n = Pixels(nSide);\nvar north = new {r}[n];\nvar east = new {r}[n];\nNative.Detail d = default;\nfixed ({r}* pg = gradient, pc = curl, pn = north, pe = east, pw = work, ps = scratch)\n{{\n    var a = new Native.NATIVEArgs {{ gradient = In(pg, gradient.Length / 2), curl = In(pc, curl.Length / 2), top = U(top), radius = radius, n_side = U(nSide), north = Out(pn, n), east = Out(pe, n), work = Out(pw, workLen), scratch = Out(ps, scratch.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn new {wind}(north, east);",
        "Return the north and east parts of a wind map from gradient and curl coefficients."))
    cm.append(method(r, "gradient_field", wind, [(f"ReadOnlySpan<{r}>", "coefficients"), ("int", "top"), (r, "radius"), ("int", "nSide")],
        vec_prep("top", "nSide") + f"\nint n = Pixels(nSide);\nvar north = new {r}[n];\nvar east = new {r}[n];\nNative.Detail d = default;\nfixed ({r}* pc = coefficients, pn = north, pe = east, pw = work, ps = scratch)\n{{\n    var a = new Native.NATIVEArgs {{ coefficients = In(pc, coefficients.Length / 2), top = U(top), radius = radius, n_side = U(nSide), north = Out(pn, n), east = Out(pe, n), work = Out(pw, workLen), scratch = Out(ps, scratch.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn new {wind}(north, east);",
        "Return the north and east parts of the gradient of a scalar field."))
    cm.append(method(r, "vector_analysis", f"VectorCoefficients{v}", [(f"ReadOnlySpan<{r}>", "north"), (f"ReadOnlySpan<{r}>", "east"), ("int", "nSide"), ("int", "top"), (r, "radius"), ("int", "iterations")],
        vec_prep("top", "nSide") + f"\nint n = 2 * Triangle(top);\nvar gradient = new {r}[n];\nvar curl = new {r}[n];\nNative.Detail d = default;\nfixed ({r}* pn = north, pe = east, pg = gradient, pc = curl, pw = work, ps = scratch)\n{{\n    var a = new Native.NATIVEArgs {{ north = In(pn, north.Length), east = In(pe, east.Length), n_side = U(nSide), top = U(top), radius = radius, iterations = U(iterations), gradient = Out(pg, n / 2), curl = Out(pc, n / 2), work = Out(pw, workLen), scratch = Out(ps, scratch.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn new VectorCoefficients{v}(gradient, curl);",
        "Return the gradient and curl coefficients of a wind map."))
    for nm, doc in (("divergence", "Return the coefficients of the divergence of a wind map."), ("vertical_curl", "Return the coefficients of the vertical curl of a wind map.")):
        cm.append(method(r, nm, f"{r}[]", [(f"ReadOnlySpan<{r}>", "north"), (f"ReadOnlySpan<{r}>", "east"), ("int", "nSide"), ("int", "top"), (r, "radius"), ("int", "iterations")],
            vec_prep("top", "nSide") + f"\nint n = 2 * Triangle(top);\nvar o = new {r}[n];\nNative.Detail d = default;\nfixed ({r}* pn = north, pe = east, po = o, pw = work, ps = scratch)\n{{\n    var a = new Native.NATIVEArgs {{ north = In(pn, north.Length), east = In(pe, east.Length), n_side = U(nSide), top = U(top), radius = radius, iterations = U(iterations), @out = Out(po, n / 2), work = Out(pw, workLen), scratch = Out(ps, scratch.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn o;", doc))
    for nm, extra, doc in (("laplacian", False, "Return the Laplacian of a field: each coefficient times the eigenvalue."), ("inverse_laplacian", False, "Return the inverse Laplacian of a field. Degree 0 becomes zero."), ("gaussian_smooth", True, "Return the field smoothed by a Gaussian of width sigma in radians.")):
        p = [(f"ReadOnlySpan<{r}>", "coefficients"), ("int", "top"), (r, "radius")] + ([(r, "sigma")] if extra else [])
        cm.append(method(r, nm, f"{r}[]", p,
            f"Bounded(top, \"top\", MaxSpin);\nvar c = coefficients.ToArray();\nNative.Detail d = default;\nfixed ({r}* pc = c)\n{{\n    var a = new Native.NATIVEArgs {{ coefficients = Out(pc, c.Length / 2), top = U(top), radius = radius{', sigma = sigma' if extra else ''} }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn c;", doc))
        cm.append(method(r, nm + "_u", f"Uncertain{v}", p[:1] + [(f"ReadOnlySpan<{r}>", "stdDev")] + p[1:],
            f"Bounded(top, \"top\", MaxSpin);\nvar c = coefficients.ToArray();\nvar variance = new {r}[3 * (c.Length / 2)];\nNative.Detail d = default;\nfixed ({r}* pc = c, psd = stdDev, pv = variance)\n{{\n    var a = new Native.NATIVEArgs {{ coefficients = Out(pc, c.Length / 2), std_dev = In(psd, stdDev.Length), top = U(top), radius = radius{', sigma = sigma' if extra else ''}, uncertainty = Out(pv, variance.Length / 3) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn new Uncertain{v}(c, variance);",
            doc + " The result carries the variance of each coefficient."))
    i6 = [("int", "j1"), ("int", "j2"), ("int", "j3"), ("int", "m1"), ("int", "m2"), ("int", "m3")]
    scalar = lambda args: f"{r} o = 0;\nNative.Detail d = default;\nvar a = new Native.NATIVEArgs {{ {args}, @out = Out(&o, 1) }};\nCheck(Native.NATIVE(a, &d), &d);\nreturn o;"
    cm.append(method(r, "wigner_3j", r, i6, scalar("j1 = U(j1), j2 = U(j2), j3 = U(j3), m1 = m1, m2 = m2, m3 = m3"), "Return one Wigner 3j symbol. A forbidden combination gives 0.", True))
    cm.append(method(r, "wigner_3j_range", "(int Low, int Count)", [("int", "j1"), ("int", "j2"), ("int", "m1"), ("int", "m2")],
        "var o = new nuint[2];\nNative.Detail d = default;\nfixed (nuint* po = o)\n{\n    var a = new Native.NATIVEArgs { j1 = U(j1), j2 = U(j2), m1 = m1, m2 = m2, @out = Out(po, 2) };\n    Check(Native.NATIVE(a, &d), &d);\n}\n\nreturn ((int)o[0], (int)o[1]);",
        "Return the smallest j3 and the number of j3 values of a family.", True))
    cm.append(method(r, "wigner_3j_all", f"Wigner3jFamily{v}", [("int", "j1"), ("int", "j2"), ("int", "m1"), ("int", "m2")],
        f"var (_, count) = Wigner3jRange{f}(j1, j2, m1, m2);\nvar o = new {r}[count];\nnuint first = 0;\nNative.Detail d = default;\nfixed ({r}* po = o)\n{{\n    var a = new Native.NATIVEArgs {{ j1 = U(j1), j2 = U(j2), m1 = m1, m2 = m2, @out = Out(po, count), first = Out(&first, 1) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn new Wigner3jFamily{v}((int)first, o);",
        "Return the symbols of every j3 for fixed j1, j2, m1 and m2, with the smallest j3.", True))
    cm.append(method(r, "clebsch_gordan", r, [("int", "j1"), ("int", "m1"), ("int", "j2"), ("int", "m2"), ("int", "j"), ("int", "m")],
        scalar("j1 = U(j1), m1 = m1, j2 = U(j2), m2 = m2, j = U(j), m = m"), "Return one Clebsch-Gordan coefficient.", True))
    cm.append(method(r, "gaunt", r, [("int", "l1"), ("int", "l2"), ("int", "l3"), ("int", "m1"), ("int", "m2"), ("int", "m3")],
        scalar("l1 = U(l1), l2 = U(l2), l3 = U(l3), m1 = m1, m2 = m2, m3 = m3"), "Return the integral of three spherical harmonics.", True))
    cm.append(method(r, "mask_coupling", f"{r}[]", [(f"ReadOnlySpan<{r}>", "w"), ("int", "top")],
        f"Bounded(top, \"top\", 1023);\nvar o = new {r}[(top + 1) * (top + 1)];\nNative.Detail d = default;\nfixed ({r}* pw = w, po = o)\n{{\n    var a = new Native.NATIVEArgs {{ w = In(pw, w.Length), top = U(top), @out = Out(po, o.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn o;",
        "Return the coupling matrix of a mask spectrum, row by row."))
    cm.append(method(r, "bin_matrix", f"{r}[]", [(f"ReadOnlySpan<{r}>", "m"), ("int", "top"), ("ReadOnlySpan<int>", "edges")],
        f"Bounded(top, \"top\", 1023);\nvar e = Edges(edges);\nint n = Math.Max(e.Length - 1, 0);\nvar o = new {r}[n * n];\nNative.Detail d = default;\nfixed ({r}* pm = m, po = o)\nfixed (nuint* pe = e)\n{{\n    var a = new Native.NATIVEArgs {{ m = In(pm, m.Length), top = U(top), edges = In(pe, e.Length), @out = Out(po, o.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn o;",
        "Return the coupling matrix averaged over the degree bins between edges."))
    cm.append(method(r, "bin_spectrum", f"{r}[]", [(f"ReadOnlySpan<{r}>", "c"), ("ReadOnlySpan<int>", "edges")],
        f"var e = Edges(edges);\nvar o = new {r}[Math.Max(e.Length - 1, 0)];\nNative.Detail d = default;\nfixed ({r}* pc = c, po = o)\nfixed (nuint* pe = e)\n{{\n    var a = new Native.NATIVEArgs {{ c = In(pc, c.Length), edges = In(pe, e.Length), @out = Out(po, o.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn o;",
        "Return the mean of a spectrum in each degree bin between edges."))
    cm.append(method(r, "decouple_work_len", "long", [("int", "n")],
        "Bounded(n, \"n\", 1023);\nnuint o = 0;\nNative.Detail d = default;\nvar a = new Native.NATIVEArgs { n = U(n), @out = Out(&o, 1) };\nCheck(Native.NATIVE(a, &d), &d);\nreturn (long)o;",
        "Return the number of double work items of Decouple.", True))
    cm.append(method(r, "decouple", f"{r}[]", [(f"ReadOnlySpan<{r}>", "k"), ("int", "n"), (f"ReadOnlySpan<{r}>", "c")],
        f"Bounded(n, \"n\", 1023);\nvar work = new double[2 * n * n];\nvar o = new {r}[n];\nNative.Detail d = default;\nfixed ({r}* pk = k, pc = c, po = o)\nfixed (double* pw = work)\n{{\n    var a = new Native.NATIVEArgs {{ k = In(pk, k.Length), n = U(n), c = In(pc, c.Length), work = Out(pw, work.Length), @out = Out(po, n) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn o;",
        "Return the sky spectrum from a binned coupling matrix and a measured spectrum."))
    cm.append(method(r, "decouple_u", f"Uncertain{v}", [(f"ReadOnlySpan<{r}>", "k"), ("int", "n"), (f"ReadOnlySpan<{r}>", "c"), (f"ReadOnlySpan<{r}>", "stdDev")],
        f"Bounded(n, \"n\", 1023);\nvar work = new double[2 * n * n];\nvar o = new {r}[n];\nvar u = new {r}[n];\nNative.Detail d = default;\nfixed ({r}* pk = k, pc = c, psd = stdDev, po = o, pu = u)\nfixed (double* pw = work)\n{{\n    var a = new Native.NATIVEArgs {{ k = In(pk, k.Length), n = U(n), c = In(pc, c.Length), std_dev = In(psd, stdDev.Length), work = Out(pw, work.Length), @out = Out(po, n), uncertainty = Out(pu, n) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn new Uncertain{v}(o, u);",
        "Return the sky spectrum and its standard deviation. The deviation is exact."))
    cm.append(method(r, "apodised_cap", r, [(r, "theta"), (r, "radius"), (r, "width")],
        scalar("theta = theta, radius = radius, width = width"), "Return the apodised cap mask at colatitude theta. Radius and width are in radians."))
    cm.append(method(r, "apodised_cap_work_len", "long", [("int", "top")],
        "Bounded(top, \"top\", 2046);\nnuint o = 0;\nNative.Detail d = default;\nvar a = new Native.NATIVEArgs { top = U(top), @out = Out(&o, 1) };\nCheck(Native.NATIVE(a, &d), &d);\nreturn (long)o;",
        "Return the number of double work items of ApodisedCapSpectrum.", True))
    cm.append(method(r, "apodised_cap_spectrum", f"{r}[]", [(r, "radius"), (r, "width"), ("int", "top")],
        f"Bounded(top, \"top\", 2046);\nvar work = new double[ApodisedCapWorkLen{f}(top)];\nvar o = new {r}[top + 1];\nNative.Detail d = default;\nfixed ({r}* po = o)\nfixed (double* pw = work)\n{{\n    var a = new Native.NATIVEArgs {{ radius = radius, width = width, top = U(top), work = Out(pw, work.Length), @out = Out(po, o.Length) }};\n    Check(Native.NATIVE(a, &d), &d);\n}}\n\nreturn o;",
        "Return the power spectrum of an apodised cap mask for degrees 0 through top."))
    return "\n".join(cm)


header = (ROOT / "capi/include/ricemath_sht.h").read_text()
p = ROOT / "csharp/src/Native.g.cs"
t = p.read_text().rstrip()
assert t.endswith("}")
p.write_text(t[:-1].rstrip() + "\n\n" + native(header).rstrip() + "\n}\n")
p = ROOT / "csharp/src/Sht.g.cs"
t = p.read_text().rstrip()
p.write_text(t[:-1].rstrip() + "\n\n" + build("double") + "\n" + build("float").rstrip() + "\n}\n")
