import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as wasm from "../../wasm/js/index.js";
import { engine, setEngine } from "../src/engine.ts";
import { gaussLegendreRings, legendreColumn, legendreValue, polar } from "../src/functions.ts";

const path = process.env.RICEMATH_SHT_WASM;
if (path === undefined || path === "") {
  throw new Error("RICEMATH_SHT_WASM is not set");
}

function same(a: readonly number[], b: readonly number[]): void {
  assert.equal(a.length, b.length);
  a.forEach((v, i) => {
    assert.ok(Object.is(v, b[i]), `item ${String(i)}: ${String(v)} vs ${String(b[i])}`);
  });
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("functions equal the wrapper bit for bit", async (): Promise<void> => {
  await Promise.resolve();
  wasm.initSync(readFileSync(path));
  setEngine({ f64: wasm });
  same(legendreColumn(2, 0.3, 5).flat(), Array.from(wasm.legendreColumn(2, 0.3, 5)));
  same([legendreValue(3, 7, -0.25)], [wasm.legendreValue(3, 7, -0.25)]);
  const rings = wasm.gaussLegendreRings(6);
  const got = gaussLegendreRings(6);
  same(
    got.map((r) => r[0] ?? Number.NaN),
    Array.from(rings.cosines),
  );
  same(
    got.map((r) => r[1] ?? Number.NaN),
    Array.from(rings.weights),
  );
  const p = wasm.polar([1, 2], [0.1, 0.2, 0.05]);
  same(polar([[1, 2]], [[0.1], [0.2], [0.05]]).flat(), [
    p.amplitude,
    p.amplitudeStdDev,
    p.phase,
    p.phaseStdDev,
  ]);
});

await test("an invalid input throws #NUM! naming the input", async (): Promise<void> => {
  await Promise.resolve();
  assert.throws(() => legendreValue(0, 0, 2), /#NUM! x:/);
  assert.throws(() => legendreColumn(0, Number.NaN, 3), /#NUM! cosine:/);
});
