import { call, engine } from "./engine.ts";

/**
 * Normalised associated Legendre functions of order m, degrees m to m + n - 1, as a column.
 * @customfunction LEGENDRE_COLUMN
 * @param m Order, a whole number from 0 to 16384.
 * @param cosine Cosine of the colatitude, a number from -1 to 1.
 * @param count Number of degrees, a whole number from 1 to 16385 - m.
 * @returns Column of values, unitless.
 */
export function legendreColumn(m: number, cosine: number, count: number): number[][] {
  return Array.from(
    call(() => engine().f64.legendreColumn(m, cosine, count)),
    (v) => [v],
  );
}

/**
 * One normalised associated Legendre function.
 * @customfunction LEGENDRE_VALUE
 * @param m Order, a whole number from 0 to 16384.
 * @param degree Degree, a whole number from m to 16384.
 * @param x Cosine of the colatitude, a number from -1 to 1.
 * @returns Value, unitless.
 */
export function legendreValue(m: number, degree: number, x: number): number {
  return call(() => engine().f64.legendreValue(m, degree, x));
}

/**
 * Ring cosines and weights of the Gauss-Legendre grid, as two columns.
 * @customfunction GAUSS_LEGENDRE_RINGS
 * @param count Number of rings, a whole number from 1 to 65535.
 * @returns Two columns: cosine (unitless, -1 to 1) and weight (unitless, sum 2).
 */
export function gaussLegendreRings(count: number): number[][] {
  const r = call(() => engine().f64.gaussLegendreRings(count));
  return Array.from(r.cosines, (c, i) => [c, r.weights[i] ?? Number.NaN]);
}

/**
 * Amplitude and phase of a complex value with its uncertainty.
 * @customfunction POLAR
 * @param value Range of the real and imaginary parts, in the unit of the value.
 * @param variance Range of the variance of re, variance of im and covariance, in unit squared.
 * @returns One row: amplitude, amplitude standard deviation (value unit), phase, phase standard deviation (radian).
 */
export function polar(value: number[][], variance: number[][]): number[][] {
  const r = call(() => engine().f64.polar(value.flat(), variance.flat()));
  return [[r.amplitude, r.amplitudeStdDev, r.phase, r.phaseStdDev]];
}
