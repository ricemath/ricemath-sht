import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import * as wasm from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";
import { readFixtures } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_SHT_WASM;
if (path === undefined || path === "") {
  throw new Error("RICEMATH_SHT_WASM is not set");
}
wasm.initSync(readFileSync(path));
setEngine({ f64: wasm });

const fixture = (name: string): ReturnType<typeof readFixtures> =>
  readFixtures(fileURLToPath(new URL(`../../tests/fixtures/${name}`, import.meta.url)));
const col = (v: readonly number[]): number[][] => v.map((x) => [x]);
const near = (got: number, want: number, tol: number, label: string): void => {
  assert.ok(Math.abs(got - want) <= tol, `${label}: ${String(got)} vs ${String(want)}`);
};
const exact = (text: string): number => {
  const [n, d] = text.slice(1).split("/");
  return (text.startsWith("-") ? -1 : 1) * Math.sqrt(Number(n) / Number(d));
};
/** A unit coefficient of degree l and order m as a range of re and im rows. */
const unit = (top: number, l: number, m: number): number[][] => {
  const rows = Array.from({ length: ((top + 1) * (top + 2)) / 2 }, () => [0, 0]);
  rows[wasm.coefficientIndex(top, l, m)] = [1, 0];
  return rows;
};

await test("Wigner, Clebsch-Gordan and Gaunt rows replay through the custom functions", async (): Promise<void> => {
  await Promise.resolve();
  for (const r of fixture("wigner.tsv")) {
    const a = r.args.map(Number) as [number, number, number, number, number, number];
    const label = `${r.fn} line ${String(r.line)}`;
    if (r.fn === "w3j_exact") {
      near(fns.wigner3j(...a), exact(r.args.length > 0 ? rawValue(r.line) : ""), 1e-14, label);
    } else if (r.fn === "w3j_big") {
      near(fns.wigner3j(...a), r.value[0] ?? Number.NaN, 1e-14, label);
    } else if (r.fn === "cg") {
      near(fns.clebschGordan(...a), r.value[0] ?? Number.NaN, 1e-14, label);
    } else if (r.fn === "gaunt") {
      near(fns.gaunt(...a), r.value[0] ?? Number.NaN, 1e-14, label);
    } else {
      assert.equal(r.fn, "w3j_all");
      const range = fns.wigner3jRange(a[0], a[1], a[2], a[3]);
      assert.equal(range[0]?.[1], r.value.length);
      const all = fns.wigner3jAll(a[0], a[1], a[2], a[3]);
      all.forEach((row, i) => {
        assert.equal(row[0], (range[0]?.[0] ?? Number.NaN) + i);
        near(row[1] ?? Number.NaN, r.value[i] ?? Number.NaN, 1e-14, label);
      });
    }
  }
});

/** The text of the value field of a line of wigner.tsv (the rows of `w3j_exact` are fractions). */
function rawValue(line: number): string {
  return (
    readFileSync(fileURLToPath(new URL("../../tests/fixtures/wigner.tsv", import.meta.url)), "utf8")
      .split("\n")
      [line - 1]?.split("\t")[3] ?? ""
  );
}

await test("mask rows replay through the custom functions", async (): Promise<void> => {
  await Promise.resolve();
  for (const r of fixture("masked.tsv")) {
    const [first = "", second = "", third = ""] = r.args;
    if (r.fn === "mask_w") {
      const got = fns.apodisedCapSpectrum(Number(first), Number(second), Number(third));
      r.value.forEach((w, i) => {
        near(got[i]?.[0] ?? Number.NaN, w, 1e-10, `mask_w ${first}`);
      });
    } else if (r.fn === "mask_m") {
      const got = fns.maskCoupling(col(second.split(",").map(Number)), Number(first)).flat();
      r.value.forEach((w, i) => {
        near(got[i] ?? Number.NaN, w, 1e-12, "mask_m");
      });
    } else {
      assert.equal(r.fn, "mask_solve");
      const k = second.split(",").map(Number);
      const c = third.split(",").map(Number);
      const n = Number(first);
      const matrix = Array.from({ length: n }, (_, i) => k.slice(i * n, (i + 1) * n));
      const got = fns.decouple(matrix, n, col(c)).flat();
      r.value.forEach((w, i) => {
        near(got[i] ?? Number.NaN, w, 1e-13, "mask_solve");
      });
      const u = fns.decoupleU(matrix, n, col(c), [[0]]);
      u.forEach((row, i) => {
        assert.ok(Object.is(row[0], got[i]));
        assert.equal(row[1], 0);
      });
    }
  }
});

await test("vector rows replay through the custom functions", async (): Promise<void> => {
  await Promise.resolve();
  const tol = 4096 * Number.EPSILON;
  for (const r of fixture("vector.tsv")) {
    const [l = 0, m = 0, n = 0, radius = 0] = r.args.map(Number);
    if (r.fn === "vector_gradient") {
      const g = fns.gradientField(unit(l, l, m), l, radius, n);
      const got = [...g.map((x) => Number(x[0])), ...g.map((x) => Number(x[1]))];
      r.value.forEach((w, i) => {
        near(got[i] ?? Number.NaN, w, tol, `grad line ${String(r.line)}`);
      });
    } else if (r.fn === "laplacian_scalar") {
      const a = fns.laplacian(unit(l, l, m), l, radius);
      near(
        a[wasm.coefficientIndex(l, l, m)]?.[0] ?? Number.NaN,
        -(l * (l + 1)) / radius ** 2,
        1e-14,
        "laplacian",
      );
    } else if (r.fn === "smooth_factor") {
      const [ll = 0, rr = 0, sigma = 0] = r.args.map(Number);
      const a = fns.gaussianSmooth(unit(ll, ll, 0), ll, rr, sigma);
      near(
        a[wasm.coefficientIndex(ll, ll, 0)]?.[0] ?? Number.NaN,
        r.value[0] ?? Number.NaN,
        tol,
        "smooth",
      );
    }
  }
});

await test("the custom functions equal the wrapper bit for bit", async (): Promise<void> => {
  await Promise.resolve();
  const c = unit(2, 2, 1);
  const flat = c.flat();
  const lu = fns.laplacianU(c, [[0.5]], 2, 1.5);
  const wu = wasm.laplacian(flat, 2, 1.5, { stdDev: 0.5 });
  assert.deepEqual(
    lu.map((r) => Number(r[0])),
    Array.from(wu.coefficients).filter((_, i) => i % 2 === 0),
  );
  assert.equal(fns.inverseLaplacianU(c, [[0.5]], 2, 1.5).length, 6);
  assert.equal(fns.gaussianSmoothU(c, [[0.5]], 2, 1.5, 0.1).length, 6);
  assert.deepEqual(fns.binSpectrum(col([1, 2, 3, 4]), col([0, 2, 4])), [[1.5], [3.5]]);
  assert.equal(fns.binMatrix(col(new Array<number>(16).fill(1)), 3, col([0, 2, 4])).length, 2);
  assert.deepEqual(fns.wigner3jRange(1, 1, 0, 0), [[0, 3]]);
  const wind = col(new Array<number>(12).fill(0));
  assert.equal(fns.divergence(wind, wind, 1, 1, 1, 0).length, 3);
  assert.equal(fns.verticalCurl(wind, wind, 1, 1, 1, 0).length, 3);
  assert.equal(fns.vectorAnalysis(wind, wind, 1, 1, 1, 0).length, 3);
  assert.equal(fns.vectorSynthesis(unit(1, 1, 0), unit(1, 1, 0), 1, 1, 1).length, 12);
  assert.equal(fns.inverseLaplacian(c, 2, 1).length, 6);
  near(fns.apodisedCap(0, 1, 0.2), 1, 1e-12, "cap");
});

await test("an invalid input gives #NUM! naming the input", async (): Promise<void> => {
  await Promise.resolve();
  const wind = col(new Array<number>(12).fill(0));
  assert.throws(() => fns.wigner3j(1, 1, 1, 2, 0, 0), /#NUM! m1/);
  assert.throws(() => fns.clebschGordan(1, 2, 1, 0, 1, 2), /#NUM! m1/);
  assert.throws(() => fns.gaunt(1, 1, 1, 5, 0, 0), /#NUM! m1/);
  assert.throws(() => fns.wigner3jRange(1, 1, 5, 0), /#NUM! m1/);
  assert.throws(() => fns.wigner3jAll(1, 1, 5, 0), /#NUM! m1/);
  assert.throws(() => fns.maskCoupling([[-1]], 1), /#NUM! w/);
  assert.throws(() => fns.binSpectrum([[1], [2]], [[0], [5]]), /#NUM! edges/);
  assert.throws(() => fns.apodisedCap(-1, 1, 0.1), /#NUM! theta/);
  assert.throws(() => fns.apodisedCapSpectrum(-1, 0.1, 4), /#NUM! radius/);
  assert.throws(() => fns.gradientField(unit(2, 2, 0), 2, -1, 2), /#NUM! radius/);
  assert.throws(() => fns.divergence(wind, wind, 1, 1, 0, 0), /#NUM! radius/);
  assert.throws(() => fns.laplacian(unit(2, 2, 0), 2, 0), /#NUM! radius/);
  assert.throws(() => fns.gaussianSmooth(unit(2, 2, 0), 2, 1, -1), /#NUM! sigma/);
  assert.throws(() => fns.inverseLaplacianU(unit(2, 2, 0), [[-1]], 2, 1), /#NUM! std_dev/);
  assert.throws(() => fns.decouple([[1, 2]], 2, col([1, 1])), /#(NUM|VALUE)! k/);
});

const header = readFileSync(
  fileURLToPath(new URL("../../capi/include/ricemath_sht.h", import.meta.url)),
  "utf8",
);

/** C names that the add-in does not bind, each with its reason. */
const EXEMPT: Record<string, string> = {
  ...Object.fromEntries(
    [...header.matchAll(/^int32_t rm_sht_(\w+_(?:ratio|i64))\(/gm)].map((match) => [
      match[1] ?? "",
      "The forms of this language come with its own task.",
    ]),
  ),
  grid_scratch_len: "the wasm wrapper computes the scratch size inside the call",
  vector_work_len: "the wasm wrapper computes the work size inside the call",
  decouple_work_len: "the wasm wrapper computes the work size inside the call",
  apodised_cap_work_len: "the wasm wrapper computes the work size inside the call",
};

/** Gives the C functions of the header that a module object lacks. */
function missing(module: Record<string, unknown>, text = header): string[] {
  const names = [...text.matchAll(/^int32_t rm_sht_(\w+)\(/gm)]
    .map((m) => m[1] ?? "")
    .filter((n) => !n.endsWith("_f32"));
  return names.filter((n) => {
    const camel = n.replace(/_(\w)/g, (_, ch: string) => ch.toUpperCase());
    return !(n in EXEMPT) && typeof module[camel] !== "function";
  });
}

await test("every function of the C header is a custom function or has a reason", async (): Promise<void> => {
  await Promise.resolve();
  assert.deepEqual(missing(fns), []);
  const copy: Record<string, unknown> = { ...fns };
  delete copy.wigner3jAll;
  assert.deepEqual(missing(copy), ["wigner_3j_all"]);
  const withoutLegendre: Record<string, unknown> = { ...fns };
  delete withoutLegendre.legendreValue;
  assert.deepEqual(missing(withoutLegendre), ["legendre_value"]);
  assert.deepEqual(missing(fns, "int32_t rm_sht_unknown_ratio(void);"), ["unknown_ratio"]);
  const policy = readFileSync(
    fileURLToPath(new URL("../../docs/language-coverage.md", import.meta.url)),
    "utf8",
  );
  for (const suffix of ["ratio", "i64"]) {
    const entries = Object.entries(EXEMPT).filter(([name]) => name.endsWith(`_${suffix}`));
    assert.ok(entries.length > 0, `no ${suffix} coverage exceptions`);
    for (const [, reason] of entries) {
      assert.ok(policy.includes(`| excel | *_${suffix} | ${reason} |`));
    }
  }
});
