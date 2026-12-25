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

/** Flat values as one column. */
function col(flat: ArrayLike<number>): number[][] {
  return Array.from(flat, (v) => [v]);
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

/**
 * Tangent field of a scalar potential on the equal-area grid.
 * @customfunction GRADIENT_FIELD
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @param n_side Grid size, a whole number from 1 to 4096.
 * @returns Two columns: north and east, for each pixel, in the unit of the field over length.
 */
export function gradientField(
  coefficients: number[][],
  top: number,
  radius: number,
  n_side: number,
): number[][] {
  const r = call(() => engine().f64.gradientField(coefficients.flat(), top, radius, n_side));
  return beside(table(r.north, 1), table(r.east, 1));
}

/**
 * Tangent field of a gradient potential and a curl potential on the equal-area grid.
 * @customfunction VECTOR_SYNTHESIS
 * @param gradient Range of re and im columns, row by row, in the unit of the field.
 * @param curl Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @param n_side Grid size, a whole number from 1 to 4096.
 * @returns Two columns: north and east, for each pixel, in the unit of the field over length.
 */
export function vectorSynthesis(
  gradient: number[][],
  curl: number[][],
  top: number,
  radius: number,
  n_side: number,
): number[][] {
  const r = call(() =>
    engine().f64.vectorSynthesis(gradient.flat(), curl.flat(), top, radius, n_side),
  );
  return beside(table(r.north, 1), table(r.east, 1));
}

/**
 * Gradient and curl potentials of a wind field on the equal-area grid.
 * @customfunction VECTOR_ANALYSIS
 * @param north Column of the north component, pixel by pixel from the north pole, in the unit of the wind.
 * @param east Column of the east component, pixel by pixel from the north pole, in the unit of the wind.
 * @param n_side Grid size, a whole number from 1 to 4096.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @param iterations Number of refinement steps, a whole number from 0 to 100.
 * @returns Four columns: re and im of the gradient potential, then re and im of the curl potential.
 */
export function vectorAnalysis(
  north: number[][],
  east: number[][],
  n_side: number,
  top: number,
  radius: number,
  iterations: number,
): number[][] {
  const r = call(() =>
    engine().f64.vectorAnalysis(north.flat(), east.flat(), n_side, top, radius, iterations),
  );
  return beside(table(r.gradient, 2), table(r.curl, 2));
}

/**
 * Coefficients of the divergence of a wind field on the equal-area grid.
 * @customfunction DIVERGENCE
 * @param north Column of the north component, pixel by pixel from the north pole, in the unit of the wind.
 * @param east Column of the east component, pixel by pixel from the north pole, in the unit of the wind.
 * @param n_side Grid size, a whole number from 1 to 4096.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @param iterations Number of refinement steps, a whole number from 0 to 100.
 * @returns Two columns, re and im of the coefficients, in the unit of the wind over length.
 */
export function divergence(
  north: number[][],
  east: number[][],
  n_side: number,
  top: number,
  radius: number,
  iterations: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.divergence(north.flat(), east.flat(), n_side, top, radius, iterations),
    ),
    2,
  );
}

/**
 * Coefficients of the vertical curl of a wind field on the equal-area grid.
 * @customfunction VERTICAL_CURL
 * @param north Column of the north component, pixel by pixel from the north pole, in the unit of the wind.
 * @param east Column of the east component, pixel by pixel from the north pole, in the unit of the wind.
 * @param n_side Grid size, a whole number from 1 to 4096.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @param iterations Number of refinement steps, a whole number from 0 to 100.
 * @returns Two columns, re and im of the coefficients, in the unit of the wind over length.
 */
export function verticalCurl(
  north: number[][],
  east: number[][],
  n_side: number,
  top: number,
  radius: number,
  iterations: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.verticalCurl(north.flat(), east.flat(), n_side, top, radius, iterations),
    ),
    2,
  );
}

/**
 * Applies the Laplace-Beltrami operator to coefficients.
 * @customfunction LAPLACIAN
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @returns Two columns, re and im of the result, in the unit of the field.
 */
export function laplacian(
  coefficients: number[][],
  top: number,
  radius: number,
): number[][] {
  return table(
    call(() => engine().f64.laplacian(coefficients.flat(), top, radius)),
    2,
  );
}

/**
 * Applies the Laplace-Beltrami operator to coefficients, with the uncertainty.
 * @customfunction LAPLACIAN_U
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @returns Coefficient columns re and im, then variance columns, in the unit of the field squared.
 */
export function laplacianU(
  coefficients: number[][],
  std_dev: number[][],
  top: number,
  radius: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.laplacian(coefficients.flat(), top, radius, { stdDev: deviation(std_dev) }),
  );
  return beside(table(r.coefficients, 2), table(r.uncertainty, 3));
}

/**
 * Inverts the Laplace-Beltrami operator on coefficients (degree 0 becomes 0).
 * @customfunction INVERSE_LAPLACIAN
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @returns Two columns, re and im of the result, in the unit of the field.
 */
export function inverseLaplacian(
  coefficients: number[][],
  top: number,
  radius: number,
): number[][] {
  return table(
    call(() => engine().f64.inverseLaplacian(coefficients.flat(), top, radius)),
    2,
  );
}

/**
 * Inverts the Laplace-Beltrami operator on coefficients (degree 0 becomes 0), with the uncertainty.
 * @customfunction INVERSE_LAPLACIAN_U
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @returns Coefficient columns re and im, then variance columns, in the unit of the field squared.
 */
export function inverseLaplacianU(
  coefficients: number[][],
  std_dev: number[][],
  top: number,
  radius: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.inverseLaplacian(coefficients.flat(), top, radius, { stdDev: deviation(std_dev) }),
  );
  return beside(table(r.coefficients, 2), table(r.uncertainty, 3));
}

/**
 * Smooths coefficients with a Gaussian.
 * @customfunction GAUSSIAN_SMOOTH
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @param sigma Width of the Gaussian, a number above 0, in the unit of length.
 * @returns Two columns, re and im of the result, in the unit of the field.
 */
export function gaussianSmooth(
  coefficients: number[][],
  top: number,
  radius: number,
  sigma: number,
): number[][] {
  return table(
    call(() => engine().f64.gaussianSmooth(coefficients.flat(), top, radius, sigma)),
    2,
  );
}

/**
 * Smooths coefficients with a Gaussian, with the uncertainty.
 * @customfunction GAUSSIAN_SMOOTH_U
 * @param coefficients Range of re and im columns, row by row, in the unit of the field.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param radius Radius of the sphere, a number above 0, in the unit of length.
 * @param sigma Width of the Gaussian, a number above 0, in the unit of length.
 * @returns Coefficient columns re and im, then variance columns, in the unit of the field squared.
 */
export function gaussianSmoothU(
  coefficients: number[][],
  std_dev: number[][],
  top: number,
  radius: number,
  sigma: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.gaussianSmooth(coefficients.flat(), top, radius, sigma, { stdDev: deviation(std_dev) }),
  );
  return beside(table(r.coefficients, 2), table(r.uncertainty, 3));
}

/**
 * Wigner 3j symbol.
 * @customfunction WIGNER_3J
 * @param j1 First angular momentum, a whole number from 0.
 * @param j2 Second angular momentum, a whole number from 0.
 * @param j3 Third angular momentum, a whole number from 0.
 * @param m1 First order, a whole number.
 * @param m2 Second order, a whole number.
 * @param m3 Third order, a whole number.
 * @returns Value, unitless.
 */
export function wigner3j(
  j1: number,
  j2: number,
  j3: number,
  m1: number,
  m2: number,
  m3: number,
): number {
  return call(() => engine().f64.wigner3j(j1, j2, j3, m1, m2, m3));
}

/**
 * Smallest allowed j3 and number of allowed j3 of one Wigner 3j family.
 * @customfunction WIGNER_3J_RANGE
 * @param j1 First angular momentum, a whole number from 0.
 * @param j2 Second angular momentum, a whole number from 0.
 * @param m1 First order, a whole number.
 * @param m2 Second order, a whole number.
 * @returns One row: the smallest j3 and the count.
 */
export function wigner3jRange(
  j1: number,
  j2: number,
  m1: number,
  m2: number,
): number[][] {
  const r = call(() => engine().f64.wigner3jRange(j1, j2, m1, m2));
  return [[r.first, r.count]];
}

/**
 * Every Wigner 3j symbol of one family, for all allowed j3.
 * @customfunction WIGNER_3J_ALL
 * @param j1 First angular momentum, a whole number from 0.
 * @param j2 Second angular momentum, a whole number from 0.
 * @param m1 First order, a whole number.
 * @param m2 Second order, a whole number.
 * @returns Two columns: j3 and the symbol, unitless.
 */
export function wigner3jAll(
  j1: number,
  j2: number,
  m1: number,
  m2: number,
): number[][] {
  const r = call(() => engine().f64.wigner3jAll(j1, j2, m1, m2));
  return Array.from(r.values, (v, i) => [r.first + i, v]);
}

/**
 * Clebsch-Gordan coefficient.
 * @customfunction CLEBSCH_GORDAN
 * @param j1 First angular momentum, a whole number from 0.
 * @param m1 First order, a whole number.
 * @param j2 Second angular momentum, a whole number from 0.
 * @param m2 Second order, a whole number.
 * @param j Total angular momentum, a whole number from 0.
 * @param m Order, a whole number.
 * @returns Value, unitless.
 */
export function clebschGordan(
  j1: number,
  m1: number,
  j2: number,
  m2: number,
  j: number,
  m: number,
): number {
  return call(() => engine().f64.clebschGordan(j1, m1, j2, m2, j, m));
}

/**
 * Gaunt coefficient of three spherical harmonics.
 * @customfunction GAUNT
 * @param l1 First degree, a whole number from 0.
 * @param l2 Second degree, a whole number from 0.
 * @param l3 Third degree, a whole number from 0.
 * @param m1 First order, a whole number.
 * @param m2 Second order, a whole number.
 * @param m3 Third order, a whole number.
 * @returns Value, unitless.
 */
export function gaunt(
  l1: number,
  l2: number,
  l3: number,
  m1: number,
  m2: number,
  m3: number,
): number {
  return call(() => engine().f64.gaunt(l1, l2, l3, m1, m2, m3));
}

/**
 * Mode-coupling matrix of a mask power spectrum.
 * @customfunction MASK_COUPLING
 * @param w Column of the power spectrum of the mask, degrees from 0, not negative.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @returns Matrix of top + 1 rows and columns, unitless.
 */
export function maskCoupling(
  w: number[][],
  top: number,
): number[][] {
  const side = top + 1;
  return table(
    call(() => engine().f64.maskCoupling(w.flat(), top)),
    side,
  );
}

/**
 * Bins a coupling matrix with bin edges.
 * @customfunction BIN_MATRIX
 * @param bin_m Range of the coupling matrix, top + 1 rows and columns, unitless.
 * @param top Highest degree, a whole number from 0 to 1023.
 * @param edges Column of bin edges, whole numbers that rise, from 0.
 * @returns Matrix of one row and column for each bin, unitless.
 */
export function binMatrix(
  bin_m: number[][],
  top: number,
  edges: number[][],
): number[][] {
  const bins = Math.max(edges.flat().length - 1, 1);
  return table(
    call(() => engine().f64.binMatrix(bin_m.flat(), top, edges.flat())),
    bins,
  );
}

/**
 * Averages a spectrum in bins.
 * @customfunction BIN_SPECTRUM
 * @param c Column of the spectrum, one value for each degree or bin.
 * @param edges Column of bin edges, whole numbers that rise, from 0.
 * @returns Column with the mean of each bin, in the unit of the spectrum.
 */
export function binSpectrum(
  c: number[][],
  edges: number[][],
): number[][] {
  return col(call(() => engine().f64.binSpectrum(c.flat(), edges.flat())));
}

/**
 * Solves the binned coupling for the spectrum.
 * @customfunction DECOUPLE
 * @param k Range of the binned coupling matrix, n rows and n columns.
 * @param n Number of bins, a whole number from 1.
 * @param c Column of the spectrum, one value for each degree or bin.
 * @returns Column of the decoupled spectrum, in the unit of the spectrum.
 */
export function decouple(
  k: number[][],
  n: number,
  c: number[][],
): number[][] {
  return col(call(() => engine().f64.decouple(k.flat(), n, c.flat())));
}

/**
 * Solves the binned coupling for the spectrum, with the uncertainty.
 * @customfunction DECOUPLE_U
 * @param k Range of the binned coupling matrix, n rows and n columns.
 * @param n Number of bins, a whole number from 1.
 * @param c Column of the spectrum, one value for each degree or bin.
 * @param std_dev One standard uncertainty, or one for each value, in the unit of the field.
 * @returns Two columns: the spectrum and its uncertainty, in the unit of the spectrum.
 */
export function decoupleU(
  k: number[][],
  n: number,
  c: number[][],
  std_dev: number[][],
): Cell[][] {
  const r = call(() =>
    engine().f64.decouple(k.flat(), n, c.flat(), { stdDev: deviation(std_dev) }),
  );
  return beside(col(r.spectrum), col(r.uncertainty));
}

/**
 * Value of an apodised cap mask at one angle.
 * @customfunction APODISED_CAP
 * @param theta Angle from the cap centre, a number from 0 to pi, in radian.
 * @param radius Radius of the cap, a number from 0 to pi, in radian.
 * @param width Width of the apodised edge, a number from 0, in radian.
 * @returns Value from 0 to 1, unitless.
 */
export function apodisedCap(
  theta: number,
  radius: number,
  width: number,
): number {
  return call(() => engine().f64.apodisedCap(theta, radius, width));
}

/**
 * Power spectrum of an apodised cap mask.
 * @customfunction APODISED_CAP_SPECTRUM
 * @param radius Radius of the cap, a number from 0 to pi, in radian.
 * @param width Width of the apodised edge, a number from 0, in radian.
 * @param top Highest degree, a whole number from 0 to 2046.
 * @returns Column of the power for degrees 0 to top, unitless.
 */
export function apodisedCapSpectrum(
  radius: number,
  width: number,
  top: number,
): number[][] {
  return col(call(() => engine().f64.apodisedCapSpectrum(radius, width, top)));
}
