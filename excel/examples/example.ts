import { readFileSync } from "node:fs";
import * as wasm from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import {
  equalAreaPixels,
  gaussLegendreRings,
  legendreValue,
  polar,
  powerSpectrum,
} from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined || path === "") {
  throw new Error("usage: example.ts <path of the wasm module>");
}
wasm.initSync(readFileSync(path));
setEngine({ f64: wasm });

/** Twelve significant digits, as an Excel cell shows them. */
function show(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}

/** One line of the table: the formula and its first value or its error. */
function line(formula: string, run: () => (number | string)[][]): string {
  try {
    const cells = run().flat().map(show).join(" ");
    return `${formula.padEnd(44)}${cells}`;
  } catch (error: unknown) {
    const text = error instanceof Error ? error.message : String(error);
    return `${formula.padEnd(44)}${text}`;
  }
}

const rows = [
  line("=SHT.LEGENDRE_VALUE(2, 3, 0.5)", () => [[legendreValue(2, 3, 0.5)]]),
  line("=SHT.GAUSS_LEGENDRE_RINGS(2)", () => gaussLegendreRings(2)),
  line("=SHT.EQUAL_AREA_PIXELS(4)", () => [[equalAreaPixels(4)]]),
  line("=SHT.POWER_SPECTRUM(A1:B3, 1)", () => powerSpectrum([[1, 0], [0.5, 0.25], [0.1, 0.2]], 1)),
  line("=SHT.POLAR(A1:B1, C1:C3)", () => polar([[3, 4]], [[0.01], [0.01], [0]])),
  line("=SHT.LEGENDRE_VALUE(3, 2, 0.5)", () => [[legendreValue(3, 2, 0.5)]]),
  line("=SHT.POLAR(A1:C1, C1:C3)", () => polar([[3, 4, 5]], [[0.01], [0.01], [0]])),
];
console.log(rows.join("\n"));
