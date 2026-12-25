"""Add the vector, Wigner and mask functions to Sht.java. Run once from the repository root."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
THROWS = "@throws ShtException when the library rejects an input"


def doc(summary, params, ret):
    lines = ["    /**", f"     * {summary}", "     *"]
    lines += [f"     * @param {n} {d}" for n, d in params]
    lines += [f"     * @return {ret}", f"     * {THROWS}", "     */"]
    return "\n".join(lines)


def m(real, camel, snake, ret, params, body, summary, ret_doc, f32name=False):
    f = real == "float"
    java_name = camel + ("F32" if f and f32name else "")
    native = snake + ("_f32" if f else "")
    sig = ", ".join(f"{t} {n}" for t, n, _ in params)
    text = doc(summary + (" This form uses float." if f else ""), [(n, d) for _, n, d in params], ret_doc)
    text += f"\n    public static {ret} {java_name}({sig}) {{\n"
    text += "\n".join("        " + l if l else "" for l in body.replace("NATIVE", f'"{native}"').split("\n"))
    return text + "\n    }\n"


def build(real):
    r = real
    f = "F32" if r == "float" else ""
    v = "32" if r == "float" else ""
    out = []
    A = lambda *a: out.append(m(r, *a))
    arr = f"{r}[]"
    top = ("int", "top", "the top degree")
    nside = ("int", "nSide", "the pixel side count")
    radius = (r, "radius", "the sphere radius")
    iters = ("int", "iterations", "the refinement count; 0 is the plain call")
    wind_in = [(arr, "north", "the north part of the wind map"), (arr, "east", "the east part of the wind map")]
    prep = (
        'bounded(top, "top", MAX_SPIN);\nbounded(nSide, "n_side", MAX_SPIN);\n'
        f"{r}[] work = new {r}[2 * items(vectorWorkLen{f}(top, nSide), \"work\")];\n"
        f"{r}[] scratch = new {r}[items(spinScratchLen(top), \"scratch\")];\n"
    )
    A("vectorWorkLen", "vector_work_len", "long", [top, nside],
      'bounded(top, "top", MAX_SPIN);\nbounded(nSide, "n_side", MAX_SPIN);\nlong[] o = new long[1];\nNative.call(NATIVE, (long) top, (long) nSide, Native.size(o));\nreturn o[0];',
      "Return the number of complex work items of the vector functions.", "the number of complex work items", True)
    A("vectorSynthesis", "vector_synthesis", f"Wind{v}", [(arr, "gradient", "the gradient coefficients, interleaved real and imaginary"), (arr, "curl", "the curl coefficients, interleaved real and imaginary"), top, radius, nside],
      prep + f"int n = pixels(nSide);\n{r}[] north = new {r}[n];\n{r}[] east = new {r}[n];\nNative.call(NATIVE, Native.in(gradient, 2), Native.in(curl, 2), (long) top, radius, (long) nSide,\n    Native.out(north, 1), Native.out(east, 1), Native.out(work, 2), Native.out(scratch, 1));\nreturn new Wind{v}(north, east);",
      "Return the north and east parts of a wind map from gradient and curl coefficients.", "the north and east parts")
    A("gradientField", "gradient_field", f"Wind{v}", [(arr, "coefficients", "the scalar coefficients, interleaved real and imaginary"), top, radius, nside],
      prep + f"int n = pixels(nSide);\n{r}[] north = new {r}[n];\n{r}[] east = new {r}[n];\nNative.call(NATIVE, Native.in(coefficients, 2), (long) top, radius, (long) nSide,\n    Native.out(north, 1), Native.out(east, 1), Native.out(work, 2), Native.out(scratch, 1));\nreturn new Wind{v}(north, east);",
      "Return the north and east parts of the gradient of a scalar field.", "the north and east parts")
    A("vectorAnalysis", "vector_analysis", f"VectorCoefficients{v}", wind_in + [nside, top, radius, iters],
      prep + f"int n = 2 * triangle(top);\n{r}[] gradient = new {r}[n];\n{r}[] curl = new {r}[n];\nNative.call(NATIVE, Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,\n    Native.out(gradient, 2), Native.out(curl, 2), Native.out(work, 2), Native.out(scratch, 1));\nreturn new VectorCoefficients{v}(gradient, curl);",
      "Return the gradient and curl coefficients of a wind map.", "the gradient and curl coefficients")
    for camel, snake, what in (("divergence", "divergence", "divergence"), ("verticalCurl", "vertical_curl", "vertical curl")):
        A(camel, snake, arr, wind_in + [nside, top, radius, iters],
          prep + f"{r}[] o = new {r}[2 * triangle(top)];\nNative.call(NATIVE, Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,\n    Native.out(o, 2), Native.out(work, 2), Native.out(scratch, 1));\nreturn o;",
          f"Return the coefficients of the {what} of a wind map.", f"the coefficients of the {what}")
    coeffs = (arr, "coefficients", "the coefficients, interleaved real and imaginary")
    for camel, snake, extra, what in (("laplacian", "laplacian", False, "the Laplacian"), ("inverseLaplacian", "inverse_laplacian", False, "the inverse Laplacian, with degree 0 set to zero"), ("gaussianSmooth", "gaussian_smooth", True, "the field smoothed by a Gaussian")):
        p = [coeffs, top, radius] + ([(r, "sigma", "the Gaussian width in radians")] if extra else [])
        args = "(long) top, radius" + (", sigma" if extra else "")
        A(camel, snake, arr, p, f'bounded(top, "top", MAX_SPIN);\n{r}[] c = coefficients.clone();\nNative.call(NATIVE, Native.out(c, 2), {args});\nreturn c;',
          f"Return {what}.", "the new coefficients")
        pu = [coeffs, (arr, "stdDev", "one standard deviation for all values, or one for each value")] + p[1:]
        A(camel + "U", snake + "_u", f"Uncertain{v}", pu,
          f'bounded(top, "top", MAX_SPIN);\n{r}[] c = coefficients.clone();\n{r}[] u = new {r}[3 * (c.length / 2)];\nNative.call(NATIVE, Native.out(c, 2), Native.in(stdDev, 1), {args}, Native.out(u, 3));\nreturn new Uncertain{v}(c, u);',
          f"Return {what} and its exact variances.", "the coefficients and their variance triples")
    deg = lambda n: ("int", n, "a degree")
    ordr = lambda n: ("int", n, "an order")
    six = [deg("j1"), deg("j2"), deg("j3"), ordr("m1"), ordr("m2"), ordr("m3")]
    scalar = lambda args: f"{r}[] o = new {r}[1];\nNative.call(NATIVE, {args}, Native.out(o, 1));\nreturn o[0];"
    A("wigner3j", "wigner_3j", r, six, scalar("(long) j1, (long) j2, (long) j3, (long) m1, (long) m2, (long) m3"),
      "Return one Wigner 3j symbol. A forbidden combination gives 0.", "the symbol", True)
    A("wigner3jRange", "wigner_3j_range", "int[]", [deg("j1"), deg("j2"), ordr("m1"), ordr("m2")],
      "long[] o = new long[2];\nNative.call(NATIVE, (long) j1, (long) j2, (long) m1, (long) m2, Native.size(o));\nreturn new int[] {(int) o[0], (int) o[1]};",
      "Return the smallest third degree and the number of third degrees of a family.", "the smallest j3 and the count", True)
    A("wigner3jAll", "wigner_3j_all", f"Wigner3jFamily{v}", [deg("j1"), deg("j2"), ordr("m1"), ordr("m2")],
      f"int count = wigner3jRange{f}(j1, j2, m1, m2)[1];\n{r}[] o = new {r}[count];\nlong[] first = new long[1];\nNative.call(NATIVE, (long) j1, (long) j2, (long) m1, (long) m2, Native.out(o, 1), Native.size(first));\nreturn new Wigner3jFamily{v}((int) first[0], o);",
      "Return the symbols of every third degree, with the smallest one.", "the smallest j3 and the symbols", True)
    A("clebschGordan", "clebsch_gordan", r, [deg("j1"), ordr("m1"), deg("j2"), ordr("m2"), deg("j"), ordr("m")],
      scalar("(long) j1, (long) m1, (long) j2, (long) m2, (long) j, (long) m"), "Return one Clebsch-Gordan coefficient.", "the coefficient", True)
    A("gaunt", "gaunt", r, [deg("l1"), deg("l2"), deg("l3"), ordr("m1"), ordr("m2"), ordr("m3")],
      scalar("(long) l1, (long) l2, (long) l3, (long) m1, (long) m2, (long) m3"), "Return the integral of three spherical harmonics.", "the coefficient", True)
    A("maskCoupling", "mask_coupling", arr, [(arr, "w", "the mask power spectrum"), ("int", "top", "the top degree, at most 1023")],
      f'bounded(top, "top", 1023);\n{r}[] o = new {r}[(top + 1) * (top + 1)];\nNative.call(NATIVE, Native.in(w, 1), (long) top, Native.out(o, 1));\nreturn o;',
      "Return the coupling matrix of a mask spectrum, row by row.", "the (top + 1) squared matrix values")
    edges = ("int[]", "edges", "the ascending bin edges")
    A("binMatrix", "bin_matrix", arr, [(arr, "m", "the coupling matrix"), ("int", "top", "the top degree"), edges],
      f'bounded(top, "top", 1023);\nlong[] e = edges(edges);\nint n = Math.max(e.length - 1, 0);\n{r}[] o = new {r}[n * n];\nNative.call(NATIVE, Native.in(m, 1), (long) top, new Native.Slice(e, 1, false), Native.out(o, 1));\nreturn o;',
      "Return the coupling matrix averaged over the degree bins.", "one row and column for each bin")
    A("binSpectrum", "bin_spectrum", arr, [(arr, "c", "the spectrum"), edges],
      f"long[] e = edges(edges);\n{r}[] o = new {r}[Math.max(e.length - 1, 0)];\nNative.call(NATIVE, Native.in(c, 1), new Native.Slice(e, 1, false), Native.out(o, 1));\nreturn o;",
      "Return the mean of a spectrum in each degree bin.", "one value for each bin")
    A("decoupleWorkLen", "decouple_work_len", "long", [("int", "n", "the number of bins")],
      'bounded(n, "n", 1023);\nlong[] o = new long[1];\nNative.call(NATIVE, (long) n, Native.size(o));\nreturn o[0];',
      "Return the number of double work items of decouple.", "the number of work items", True)
    k = (arr, "k", "the binned coupling matrix, n by n")
    nbin = ("int", "n", "the number of bins")
    cc = (arr, "c", "the measured binned spectrum")
    A("decouple", "decouple", arr, [k, nbin, cc],
      f'bounded(n, "n", 1023);\ndouble[] work = new double[2 * n * n];\n{r}[] o = new {r}[n];\nNative.call(NATIVE, Native.in(k, 1), (long) n, Native.in(c, 1), Native.out(work, 1), Native.out(o, 1));\nreturn o;',
      "Return the sky spectrum from a binned coupling matrix and a measured spectrum.", "the sky spectrum")
    A("decoupleU", "decouple_u", f"Uncertain{v}", [k, nbin, cc, (arr, "stdDev", "the standard deviation of the measured spectrum")],
      f'bounded(n, "n", 1023);\ndouble[] work = new double[2 * n * n];\n{r}[] o = new {r}[n];\n{r}[] u = new {r}[n];\nNative.call(NATIVE, Native.in(k, 1), (long) n, Native.in(c, 1), Native.in(stdDev, 1), Native.out(work, 1),\n    Native.out(o, 1), Native.out(u, 1));\nreturn new Uncertain{v}(o, u);',
      "Return the sky spectrum and its exact standard deviation.", "the spectrum and its standard deviation")
    A("apodisedCap", "apodised_cap", r, [(r, "theta", "the colatitude in radians"), (r, "radius", "the cap radius in radians"), (r, "width", "the edge width in radians")],
      scalar("theta, radius, width"), "Return the apodised cap mask at one colatitude.", "the mask value")
    A("apodisedCapWorkLen", "apodised_cap_work_len", "long", [("int", "top", "the top degree")],
      'bounded(top, "top", 2046);\nlong[] o = new long[1];\nNative.call(NATIVE, (long) top, Native.size(o));\nreturn o[0];',
      "Return the number of double work items of apodisedCapSpectrum.", "the number of work items", True)
    A("apodisedCapSpectrum", "apodised_cap_spectrum", arr, [(r, "radius", "the cap radius in radians"), (r, "width", "the edge width in radians"), ("int", "top", "the top degree, at most 2046")],
      f'bounded(top, "top", 2046);\ndouble[] work = new double[items(apodisedCapWorkLen{f}(top), "work")];\n{r}[] o = new {r}[top + 1];\nNative.call(NATIVE, radius, width, (long) top, Native.out(work, 1), Native.out(o, 1));\nreturn o;',
      "Return the power spectrum of an apodised cap mask for degrees 0 through top.", "top + 1 values")
    return "\n".join(out)


records = """
    private static long[] edges(int[] edges) {
        long[] e = new long[edges.length];
        for (int i = 0; i < e.length; i++) {
            if (edges[i] < 0) {
                throw new ShtException(ErrorKind.INVALID, "edges", "out of range");
            }
            e[i] = edges[i];
        }
        return e;
    }
""" + "".join(
    f"""
    /**
     * {what}{', single precision' if sfx else ''}.
     *
{chr(10).join(f'     * @param {n} {d}' for n, d in fields)}
     */
    public record {name}{sfx}({', '.join(t + ' ' + n for t, n in typed)}) {{
    }}
"""
    for name, what, fields, typed in (
        ("Wind", "The north and east parts of a wind map", [("north", "the north part"), ("east", "the east part")], None),
        ("VectorCoefficients", "The gradient and curl coefficients of a wind map", [("gradient", "the gradient coefficients"), ("curl", "the curl coefficients")], None),
        ("Wigner3jFamily", "The Wigner 3j symbols of a family", [("first", "the smallest third degree"), ("values", "the symbols")], None),
    )
    for sfx in ("", "32")
    for typed in [
        [(("float[]" if sfx else "double[]") if t != "first" else "int", n) for n, _ in fields]
        for t in [None]
    ][0:1]
    for typed in [[( "int" if n == "first" else ("float[]" if sfx else "double[]"), n) for n, _ in fields]]
)

p = ROOT / "java/src/main/java/com/ricemath/sht/Sht.java"
t = p.read_text().rstrip()
assert t.endswith("}")
p.write_text(t[:-1].rstrip() + "\n" + records + "\n" + build("double") + "\n" + build("float").rstrip() + "\n}\n")
