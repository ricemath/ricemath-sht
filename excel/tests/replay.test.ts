import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import * as wasm from "../../wasm/js/index.js";
import type { Grid } from "../../wasm/js/index.d.ts";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";
import { list, readFixtures } from "./lib/fixtures.ts";
import type { FixtureRow } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_SHT_WASM;
if (path === undefined || path === "") {
  throw new Error("RICEMATH_SHT_WASM is not set");
}
wasm.initSync(readFileSync(path));
setEngine({ f64: wasm });

const EPS = Number.EPSILON;
const ROWS = readFixtures(
  fileURLToPath(new URL("../../tests/fixtures/values.tsv", import.meta.url)),
);

/** Registered number forms have no Excel custom function in this task. */
const NUMBER_FORMS: Record<string, string> = Object.fromEntries(
  readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8")
    .trim()
    .split("\n")
    .slice(1)
    .flatMap((line) => {
      const [, name = "", , f32, , ratio] = line.split("\t");
      const base = name.replace(/_(\w)/g, (_, ch: string) => ch.toUpperCase());
      const out: [string, string][] = [];
      if (f32 !== "-") {
        out.push([`${base}F32`, "Excel custom functions use the plain double precision form."]);
      }
      if (ratio !== "-") {
        out.push([`${base}Ratio`, "Excel cells do not carry bigint ratio arguments."]);
      }
      return out;
    }),
);

/** Wrapper members that have no custom function, by a rule of this row. */
const EXEMPT = [
  ...Object.keys(NUMBER_FORMS),
  "ShtError",
  "gridScratchLen",
  "vectorWorkLen",
  "decoupleWorkLen",
  "apodisedCapWorkLen",
  "init",
  "initSync",
  "memoryBytes",
];
/** Names of this row that the wrapper does not give. The wrapper gives all of them. */
const UNBOUND: string[] = [];

type Pairs = number[][];
const pairs = (flat: readonly number[]): Pairs =>
  Array.from({ length: flat.length / 2 }, (_, i) => [flat[2 * i] ?? 0, flat[2 * i + 1] ?? 0]);
const col = (flat: readonly number[]): Pairs => flat.map((v) => [v]);
const num = (s: string | undefined): number => Number(s);
const KINDS: Record<string, Grid["rings"]> = {
  clenshaw_curtis: "clenshaw-curtis",
  fejer: "fejer",
  driscoll_healy: "driscoll-healy",
};
const KIND_INDEX: Record<string, number> = { clenshaw_curtis: 1, fejer: 2, driscoll_healy: 3 };

interface Case {
  /** The custom function, flattened. */
  readonly custom: (a: readonly string[]) => number[];
  /** The wrapper function, flattened. */
  readonly direct: (a: readonly string[]) => number[];
  /** The error limit for the expected value. */
  readonly limit: (scale: number, expected: number) => number;
}

const rel =
  (k: number): Case["limit"] =>
  (scale) =>
    k * EPS * scale;
const flatOf = (v: ArrayLike<number> | number): number[] =>
  typeof v === "number" ? [v] : Array.from(v);

const CASES: Record<string, Case> = {
  legendre_column: {
    custom: (a) => fns.legendreColumn(num(a[0]), num(a[2]), num(a[1]) - num(a[0]) + 1).flat(),
    direct: (a) => flatOf(wasm.legendreColumn(num(a[0]), num(a[2]), num(a[1]) - num(a[0]) + 1)),
    limit: rel(32768),
  },
  legendre_value: {
    custom: (a) => [fns.legendreValue(num(a[0]), num(a[1]), num(a[2]))],
    direct: (a) => [wasm.legendreValue(num(a[0]), num(a[1]), num(a[2]))],
    limit: rel(32768),
  },
  gauss_legendre_rings: {
    custom: (a) => {
      const g = fns.gaussLegendreRings(num(a[0]));
      return [...g.map((r) => r[0] ?? Number.NaN), ...g.map((r) => r[1] ?? Number.NaN)];
    },
    direct: (a) => {
      const g = wasm.gaussLegendreRings(num(a[0]));
      return [...g.cosines, ...g.weights];
    },
    limit: () => 8 * EPS,
  },
  polar: {
    custom: (a) =>
      fns.polar(pairs(list(a.slice(0, 2).join(";"))), col(list(a.slice(2).join(";")))).flat(),
    direct: (a) => {
      const p = wasm.polar(list(a.slice(0, 2).join(";")), list(a.slice(2).join(";")));
      return [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev];
    },
    limit: (_s, e) => 1e-14 * (1 + Math.abs(e)),
  },
  wigner_d: {
    custom: (a) => fns.wignerD(num(a[0]), num(a[1])).flat(),
    direct: (a) => flatOf(wasm.wignerD(num(a[0]), num(a[1]))),
    limit: rel(128),
  },
  rotate: {
    custom: (a) =>
      fns.rotate(pairs(list(a[4] ?? "")), num(a[0]), num(a[1]), num(a[2]), num(a[3])).flat(),
    direct: (a) =>
      flatOf(wasm.rotate(list(a[4] ?? ""), num(a[0]), num(a[1]), num(a[2]), num(a[3]))),
    limit: rel(256),
  },
  power_spectrum: {
    custom: (a) => fns.powerSpectrum(pairs(list(a[1] ?? "")), num(a[0])).flat(),
    direct: (a) => flatOf(wasm.powerSpectrum(list(a[1] ?? ""), num(a[0]))),
    limit: rel(256),
  },
  spin_value: {
    custom: (a) => [fns.spinValue(num(a[0]), num(a[1]), num(a[2]), num(a[3]))],
    direct: (a) => [wasm.spinValue(num(a[0]), num(a[1]), num(a[2]), num(a[3]))],
    limit: rel(128),
  },
  equal_area_rings: {
    custom: (a) => fns.equalAreaRings(num(a[0])).flat(),
    direct: (a) => flatOf(wasm.equalAreaRings(num(a[0]))),
    limit: rel(128),
  },
  ring_weights: {
    custom: (a) =>
      fns.ringWeights(KIND_INDEX[a[0] ?? ""] ?? -1, num(a[1])).map((r) => r[1] ?? Number.NaN),
    direct: (a) =>
      Array.from(
        wasm.ringWeights({ rings: KINDS[a[0] ?? ""] ?? "fejer", count: num(a[1]), longitudes: 0 })
          .weights,
      ),
    limit: rel(64),
  },
  synthesis_at: {
    custom: (a) => [fns.synthesisAt(pairs(list(a[3] ?? "")), num(a[0]), num(a[1]), num(a[2]))],
    direct: (a) => [wasm.synthesisAt(list(a[3] ?? ""), num(a[0]), num(a[1]), num(a[2]))],
    limit: rel(256),
  },
};

/** The message when the wrapper itself throws. Only the known overlap fault of two functions is allowed. */
function wrapperFault(c: Case, row: FixtureRow): string | undefined {
  try {
    c.direct(row.args);
    return undefined;
  } catch (error: unknown) {
    const known = ["power_spectrum", "synthesis_at"].includes(row.fn);
    assert.ok(known && error instanceof Error, `line ${String(row.line)}: wrapper throws`);
    return error.message;
  }
}

function same(
  got: readonly number[],
  want: readonly number[],
  row: { readonly line: number },
): void {
  assert.equal(got.length, want.length, `line ${String(row.line)}: length`);
  got.forEach((v, i) => {
    assert.ok(
      Object.is(v, want[i]),
      `line ${String(row.line)} item ${String(i)}: ${String(v)} vs ${String(want[i])}`,
    );
  });
}

await test("every fixture row of a bound function replays through its custom function", async (): Promise<void> => {
  await Promise.resolve();
  let replayed = 0;
  let unbound = 0;
  const faulted: string[] = [];
  for (const row of ROWS) {
    const c = CASES[row.fn];
    if (c === undefined) {
      unbound += 1;
      continue;
    }
    if (row.error !== "") {
      assert.throws(() => c.custom(row.args), /#(NUM|VALUE)!/, `line ${String(row.line)}`);
      replayed += 1;
      continue;
    }
    const fault = wrapperFault(c, row);
    if (fault !== undefined) {
      assert.throws(
        () => c.custom(row.args),
        new RegExp(fault.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")),
      );
      faulted.push(`${row.fn} line ${String(row.line)}`);
      continue;
    }
    const got = c.custom(row.args);
    same(got, c.direct(row.args), row);
    assert.equal(got.length, row.value.length, `line ${String(row.line)}: value length`);
    got.forEach((v, i) => {
      const e = row.value[i] ?? Number.NaN;
      assert.ok(
        Math.abs(v - e) <= c.limit(row.scale, e),
        `line ${String(row.line)} item ${String(i)}: ${String(v)} vs ${String(e)}`,
      );
    });
    replayed += 1;
  }
  console.log(`replayed ${String(replayed)} rows, ${String(unbound)} rows of functions not bound`);
  assert.equal(unbound, 0);
  console.log(`wrapper fault (buffers overlap): ${faulted.join(", ")}`);
  assert.equal(replayed + faulted.length, 311);
  assert.ok(replayed > 250);
});

/** Return wrapper names with neither a custom function nor a specific reason. */
function missingMembers(module: Record<string, unknown>): string[] {
  const bound = new Set(Object.keys(fns));
  return Object.keys(module).filter((m) => !EXEMPT.includes(m) && !bound.has(m));
}

await test("every wrapper member has a custom function", async (): Promise<void> => {
  await Promise.resolve();
  const missing = missingMembers(wasm);
  assert.deepEqual(missing, [], `wrapper members without a custom function: ${missing.join(", ")}`);
  assert.deepEqual(
    EXEMPT.filter((m) => !(m in wasm)),
    [],
  );
  assert.ok(Object.keys(NUMBER_FORMS).length > 0);
  for (const [name, reason] of Object.entries(NUMBER_FORMS)) {
    assert.ok(reason.length > 0, name);
    assert.equal(typeof (fns as Record<string, unknown>)[name], "undefined", name);
  }
  assert.deepEqual(missingMembers({ unknownF32: (): number => 0 }), ["unknownF32"]);
  assert.deepEqual(missingMembers({ unknownRatio: (): number => 0 }), ["unknownRatio"]);
});

await test("the names that the wrapper does not give are an exact list", async (): Promise<void> => {
  await Promise.resolve();
  const members = new Set(Object.keys(wasm));
  const named = [
    "rotateU",
    "powerSpectrumU",
    "spinSynthesisU",
    "spinAnalysisU",
    "synthesisU",
    "analysisU",
    "laplacianU",
    "inverseLaplacianU",
    "gaussianSmoothU",
    "decoupleU",
  ];
  assert.deepEqual(UNBOUND, []);
  for (const n of named) {
    assert.ok(!members.has(n), `${n} is now a wrapper member: bind it`);
    assert.equal(typeof (fns as Record<string, unknown>)[n], "function", n);
  }
});

await test("the _u functions equal the wrapper with stdDev bit for bit", async (): Promise<void> => {
  await Promise.resolve();
  const c = pairs([1, 0, -0.25, 0, 0.75, 0.125]);
  const flat = c.flat();
  const r = fns.rotateU(c, [[0.1]], 1, 0.1, 0.2, 0.3);
  const d = wasm.rotate(flat, 1, 0.1, 0.2, 0.3, { stdDev: 0.1 });
  same(
    r.map((x) => Number(x[0])),
    Array.from(d.coefficients).filter((_, i) => i % 2 === 0),
    { line: 0 },
  );
  assert.throws(() => fns.ringWeights(9, 4), /#NUM! rings/);
});
