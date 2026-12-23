import { call, engine } from "./engine.ts";
import type { Grid } from "../../wasm/js/index.d.ts";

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

type Cell = number | string;

/** Flat values as rows of the given width. */
function table(flat: ArrayLike<number>, width: number): number[][] {
  const rows: number[][] = [];
  for (let i = 0; i < flat.length; i += width) {
    rows.push(Array.from({ length: width }, (_, k) => flat[i + k] ?? Number.NaN));
  }
  return rows;
}

/** Puts tables side by side. A shorter table gets empty text. */
function beside(...parts: number[][][]): Cell[][] {
  const count = Math.max(...parts.map((p) => p.length));
  return Array.from({ length: count }, (_, r) =>
    parts.flatMap((p): Cell[] => p[r] ?? Array.from({ length: p[0]?.length ?? 1 }, () => "")),
  );
}

/** One standard uncertainty for all samples, or one for each. */
function deviation(range: number[][]): number | number[] {
  const flat = range.flat();
  return flat.length === 1 ? (flat[0] ?? Number.NaN) : flat;
}

/**
 * Real Wigner d matrix of one degree.
 * @customfunction WIGNER_D
 * @param l Degree, a whole number from 0 to 16384.
 * @param beta Rotation angle, a number in radian.
 * @returns Matrix of 2 l + 1 rows and columns, unitless.
 */
export function wignerD(l: number, beta: number): number[][] {
  const size = 2 * l + 1;
  return table(
    call(() => engine().f64.wignerD(l, beta)),
    size,
  );
}

/**
 * Rotates complex coefficients by three Euler angles.
 * @customfunction ROTATE
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param alpha First angle, a number in radian.
 * @param beta Second angle, a number in radian.
 * @param gamma Third angle, a number in radian.
 * @returns Two columns, re and im, in the unit of the field.
 */
export function rotate(
  coefficients: number[][],
  top: number,
  alpha: number,
  beta: number,
  gamma: number,
): number[][] {
  return table(
    call(() => engine().f64.rotate(coefficients.flat(), top, alpha, beta, gamma)),
    2,
  );
}

/**
 * Rotates complex coefficients and gives the uncertainty.
 * @customfunction ROTATE_U
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param alpha First angle, a number in radian.
 * @param beta Second angle, a number in radian.
 * @param gamma Third angle, a number in radian.
 * @returns Five columns: re and im, then variance of re, variance of im and covariance, in the unit of the field squared.
 */
export function rotateU(
  coefficients: number[][],
  std_dev: number[][],
  top: number,
  alpha: number,
  beta: number,
  gamma: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.rotate(coefficients.flat(), top, alpha, beta, gamma, {
      stdDev: deviation(std_dev),
    }),
  );
  return beside(table(r.coefficients, 2), table(r.uncertainty, 3));
}

/**
 * Power at each degree from 0 to top.
 * @customfunction POWER_SPECTRUM
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @returns Column of power, in the unit of the field squared.
 */
export function powerSpectrum(coefficients: number[][], top: number): number[][] {
  return table(
    call(() => engine().f64.powerSpectrum(coefficients.flat(), top)),
    1,
  );
}

/**
 * Power at each degree with its uncertainty and noise bias.
 * @customfunction POWER_SPECTRUM_U
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @returns Three columns: power, uncertainty and noise bias, in the unit of the field squared.
 */
export function powerSpectrumU(
  coefficients: number[][],
  std_dev: number[][],
  top: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.powerSpectrum(coefficients.flat(), top, { stdDev: deviation(std_dev) }),
  );
  return beside(table(r.power, 1), table(r.uncertainty, 1), table(r.noiseBias, 1));
}

/**
 * Spin-weighted harmonics of one order for degrees from |spin| or |m|, as a column.
 * @customfunction SPIN_COLUMN
 * @param spin Spin weight, a whole number from -16384 to 16384.
 * @param m Order, a whole number from -16384 to 16384.
 * @param theta Colatitude, a number from 0 to pi in radian.
 * @param count Number of degrees, a whole number from 1 to 16385.
 * @returns Column of values, unitless.
 */
export function spinColumn(spin: number, m: number, theta: number, count: number): number[][] {
  return table(
    call(() => engine().f64.spinColumn(spin, m, theta, count)),
    1,
  );
}

/**
 * One spin-weighted harmonic.
 * @customfunction SPIN_VALUE
 * @param spin Spin weight, a whole number from -16384 to 16384.
 * @param m Order, a whole number from -16384 to 16384.
 * @param degree Degree, a whole number from 0 to 16384.
 * @param theta Colatitude, a number from 0 to pi in radian.
 * @returns Value, unitless.
 */
export function spinValue(spin: number, m: number, degree: number, theta: number): number {
  return call(() => engine().f64.spinValue(spin, m, degree, theta));
}

/**
 * Cosine, pixel count and first longitude of each equal-area ring.
 * @customfunction EQUAL_AREA_RINGS
 * @param n_side Pixels on a side, a whole number from 1 to 8192.
 * @returns Three columns: cosine (unitless), pixel count, first longitude (radian).
 */
export function equalAreaRings(n_side: number): number[][] {
  return table(
    call(() => engine().f64.equalAreaRings(n_side)),
    3,
  );
}

/**
 * Number of values that the spin transforms need as scratch.
 * @customfunction SPIN_SCRATCH_LEN
 * @param top Highest degree, a whole number from 0 to 16384.
 * @returns Count of values, unitless.
 */
export function spinScratchLen(top: number): number {
  return call(() => engine().f64.spinScratchLen(top));
}

/**
 * Number of pixels of the equal-area grid.
 * @customfunction EQUAL_AREA_PIXELS
 * @param n_side Pixels on a side, a whole number from 1 to 8192.
 * @returns Count of pixels, unitless.
 */
export function equalAreaPixels(n_side: number): number {
  return call(() => engine().f64.equalAreaPixels(n_side));
}

/**
 * Index of a spin coefficient in the coefficient list.
 * @customfunction SPIN_COEFFICIENT_INDEX
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param l Degree, a whole number from 0 to top.
 * @param m Order, a whole number from -l to l.
 * @returns Index from 0, unitless.
 */
export function spinCoefficientIndex(top: number, l: number, m: number): number {
  return call(() => engine().f64.spinCoefficientIndex(top, l, m));
}

/**
 * Complex map on the equal-area rings from spin coefficients.
 * @customfunction SPIN_SYNTHESIS
 * @param spin Spin weight, a whole number from -16384 to 16384.
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param n_side Pixels on a side, a whole number from 1 to 8192.
 * @returns Two columns, re and im of the map, in the unit of the field.
 */
export function spinSynthesis(
  spin: number,
  coefficients: number[][],
  top: number,
  n_side: number,
): number[][] {
  return table(
    call(() => engine().f64.spinSynthesis(spin, coefficients.flat(), top, n_side)),
    2,
  );
}

/**
 * Complex map on the equal-area rings, with its variance.
 * @customfunction SPIN_SYNTHESIS_U
 * @param spin Spin weight, a whole number from -16384 to 16384.
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param n_side Pixels on a side, a whole number from 1 to 8192.
 * @returns Map columns re and im, then variance columns, in the unit of the field squared.
 */
export function spinSynthesisU(
  spin: number,
  coefficients: number[][],
  std_dev: number[][],
  top: number,
  n_side: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.spinSynthesis(spin, coefficients.flat(), top, n_side, {
      stdDev: deviation(std_dev),
    }),
  );
  return beside(table(r.map, 2), table(r.variance, 3));
}

/**
 * Spin coefficients of a complex map on the equal-area rings.
 * @customfunction SPIN_ANALYSIS
 * @param spin Spin weight, a whole number from -16384 to 16384.
 * @param map Range of re and im columns, row by row, in the unit of the field.
 * @param n_side Pixels on a side, a whole number from 1 to 8192.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @returns Two columns, re and im of the coefficients, in the unit of the field.
 */
export function spinAnalysis(
  spin: number,
  map: number[][],
  n_side: number,
  top: number,
): number[][] {
  return table(
    call(() => engine().f64.spinAnalysis(spin, map.flat(), n_side, top)),
    2,
  );
}

/**
 * Spin coefficients of a complex map, with their variance.
 * @customfunction SPIN_ANALYSIS_U
 * @param spin Spin weight, a whole number from -16384 to 16384.
 * @param map Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param n_side Pixels on a side, a whole number from 1 to 8192.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @returns Coefficient columns re and im, then variance columns, in the unit of the field squared.
 */
export function spinAnalysisU(
  spin: number,
  map: number[][],
  std_dev: number[][],
  n_side: number,
  top: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.spinAnalysis(spin, map.flat(), n_side, top, { stdDev: deviation(std_dev) }),
  );
  return beside(table(r.coefficients, 2), table(r.variance, 3));
}

/**
 * Spin coefficients of a complex map, refined by iterations.
 * @customfunction SPIN_ANALYSIS_REFINED
 * @param spin Spin weight, a whole number from -16384 to 16384.
 * @param map Range of re and im columns, row by row, in the unit of the field.
 * @param n_side Pixels on a side, a whole number from 1 to 8192.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param iterations Number of iterations, a whole number from 0 to 1000.
 * @returns Two columns, re and im of the coefficients, in the unit of the field.
 */
export function spinAnalysisRefined(
  spin: number,
  map: number[][],
  n_side: number,
  top: number,
  iterations: number,
): number[][] {
  return table(
    call(() => engine().f64.spinAnalysisRefined(spin, map.flat(), n_side, top, iterations)),
    2,
  );
}

/** Ring kinds, in the order of the wrapper table. */
const RING_KINDS = ["gauss-legendre", "clenshaw-curtis", "fejer", "driscoll-healy"] as const;

/** A grid from the number of the ring kind. */
function gridOf(rings: number, count: number, longitudes: number): Grid {
  const kind = RING_KINDS[rings];
  if (!Number.isInteger(rings) || kind === undefined) {
    throw new Error(
      "#NUM! rings: must be 0 to 3 (gauss-legendre, clenshaw-curtis, fejer, driscoll-healy)",
    );
  }
  return { rings: kind, count, longitudes };
}

/**
 * Ring cosines and weights of a ring family.
 * @customfunction RING_WEIGHTS
 * @param rings Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy.
 * @param count Number of rings, a whole number from 1 to 65535.
 * @returns Two columns: cosine (unitless, -1 to 1) and weight (unitless, sum 2).
 */
export function ringWeights(rings: number, count: number): number[][] {
  const r = call(() => engine().f64.ringWeights(gridOf(rings, count, 0)));
  return Array.from(r.cosines, (c, i) => [c, r.weights[i] ?? Number.NaN]);
}

/**
 * Index of a coefficient in the coefficient list.
 * @customfunction COEFFICIENT_INDEX
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param l Degree, a whole number from 0 to top.
 * @param m Order, a whole number from 0 to l.
 * @returns Index from 0, unitless.
 */
export function coefficientIndex(top: number, l: number, m: number): number {
  return call(() => engine().f64.coefficientIndex(top, l, m));
}

/**
 * Value of a real field at one point.
 * @customfunction SYNTHESIS_AT
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param longitude Longitude, a number in radian.
 * @param cosine Cosine of the colatitude, a number from -1 to 1.
 * @returns Value, in the unit of the field.
 */
export function synthesisAt(
  coefficients: number[][],
  top: number,
  longitude: number,
  cosine: number,
): number {
  return call(() => engine().f64.synthesisAt(coefficients.flat(), top, longitude, cosine));
}

/**
 * Real map on a grid from coefficients.
 * @customfunction SYNTHESIS
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param rings Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy.
 * @param count Number of rings, a whole number from 1 to 65535.
 * @param longitudes Samples on each ring, a whole number from 1 to 65535.
 * @returns Column of the map, ring by ring, in the unit of the field.
 */
export function synthesis(
  coefficients: number[][],
  top: number,
  rings: number,
  count: number,
  longitudes: number,
): number[][] {
  const grid = gridOf(rings, count, longitudes);
  return table(
    call(() => engine().f64.synthesis(coefficients.flat(), top, grid)),
    1,
  );
}

/**
 * Real map on a grid from coefficients, with the uncertainty.
 * @customfunction SYNTHESIS_U
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @param rings Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy.
 * @param count Number of rings, a whole number from 1 to 65535.
 * @param longitudes Samples on each ring, a whole number from 1 to 65535.
 * @returns Two columns: map and its uncertainty, in the unit of the field.
 */
export function synthesisU(
  coefficients: number[][],
  std_dev: number[][],
  top: number,
  rings: number,
  count: number,
  longitudes: number,
): Cell[][] {
  const grid = gridOf(rings, count, longitudes);
  const r = call(() =>
    engine().f64.synthesis(coefficients.flat(), top, grid, { stdDev: deviation(std_dev) }),
  );
  return beside(table(r.map, 1), table(r.uncertainty, 1));
}

/**
 * Coefficients of a real map on a grid.
 * @customfunction ANALYSIS
 * @param map Column of the map, ring by ring, in the unit of the field.
 * @param rings Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy.
 * @param count Number of rings, a whole number from 1 to 65535.
 * @param longitudes Samples on each ring, a whole number from 1 to 65535.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @returns Two columns, re and im of the coefficients, in the unit of the field.
 */
export function analysis(
  map: number[][],
  rings: number,
  count: number,
  longitudes: number,
  top: number,
): number[][] {
  const grid = gridOf(rings, count, longitudes);
  return table(
    call(() => engine().f64.analysis(map.flat(), grid, top)),
    2,
  );
}

/**
 * Coefficients of a real map on a grid, with their variance.
 * @customfunction ANALYSIS_U
 * @param map Column of the map, ring by ring, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param rings Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy.
 * @param count Number of rings, a whole number from 1 to 65535.
 * @param longitudes Samples on each ring, a whole number from 1 to 65535.
 * @param top Highest degree, a whole number from 0 to 16384.
 * @returns Coefficient columns re and im, then variance columns, in the unit of the field squared.
 */
export function analysisU(
  map: number[][],
  std_dev: number[][],
  rings: number,
  count: number,
  longitudes: number,
  top: number,
): Cell[][] {
  const grid = gridOf(rings, count, longitudes);
  const r = call(() =>
    engine().f64.analysis(map.flat(), grid, top, { stdDev: deviation(std_dev) }),
  );
  return beside(table(r.coefficients, 2), table(r.variance, 3));
}
