/** An error of the library. */
export * from './number-forms.js';
export class ShtError extends Error {
  constructor(kind: ShtErrorKind, argument: string, reason: string);
  readonly kind: ShtErrorKind;
  /** The Rust argument name, for example `std_dev`. */
  readonly argument: string;
  readonly reason: string;
}
export type ShtErrorKind = 'invalid' | 'length' | 'overflow' | 'null' | 'internal';

export type Numbers = ArrayLike<number>;
export type Count = number | bigint;
export interface Grid {
  rings: 'gauss-legendre' | 'clenshaw-curtis' | 'fejer' | 'driscoll-healy';
  count: Count;
  longitudes: Count;
}
export interface Options {
  /** One standard uncertainty for each sample, or one value for all. Complex samples: re, im interleaved. */
  stdDev?: number | Numbers;
}

export function initSync(source: WebAssembly.Module | BufferSource): void;
export function init(source?: WebAssembly.Module | BufferSource | Response | Promise<Response>): Promise<void>;

export function gridScratchLen(grid: Grid, top: Count): number;
export function spinScratchLen(top: Count): number;
export function vectorWorkLen(top: Count, nSide: Count): number;
export function decoupleWorkLen(n: Count): number;
export function apodisedCapWorkLen(top: Count): number;
export function gaussLegendreRings(count: Count): { cosines: Float64Array; weights: Float64Array };
export function legendreColumn(m: Count, cosine: number, count: Count): Float64Array;
export function legendreValue(m: Count, degree: Count, x: number): number;
export function ringWeights(rings: Grid): { cosines: Float64Array; weights: Float64Array };
export function coefficientIndex(top: Count, l: Count, m: Count): number;
export function synthesisAt(coefficients: Numbers, top: Count, longitude: number, cosine: number): number;
export function synthesis(coefficients: Numbers, top: Count, grid: Grid): Float64Array;
export function synthesis(coefficients: Numbers, top: Count, grid: Grid, options: Options): { map: Float64Array; uncertainty: Float64Array };
export function analysis(map: Numbers, grid: Grid, top: Count): Float64Array;
export function analysis(map: Numbers, grid: Grid, top: Count, options: Options): { coefficients: Float64Array; variance: Float64Array };
export function wignerD(l: Count, beta: number): Float64Array;
export function rotate(coefficients: Numbers, top: Count, alpha: number, beta: number, gamma: number): Float64Array;
export function rotate(coefficients: Numbers, top: Count, alpha: number, beta: number, gamma: number, options: Options): { coefficients: Float64Array; uncertainty: Float64Array };
export function powerSpectrum(coefficients: Numbers, top: Count): Float64Array;
export function powerSpectrum(coefficients: Numbers, top: Count, options: Options): { power: Float64Array; uncertainty: Float64Array; noiseBias: Float64Array };
export function spinColumn(spin: number, m: number, theta: number, count: Count): Float64Array;
export function spinValue(spin: number, m: number, degree: Count, theta: number): number;
export function equalAreaRings(nSide: Count): Float64Array;
export function equalAreaPixels(nSide: Count): number;
export function spinCoefficientIndex(top: Count, l: Count, m: number): number;
export function spinSynthesis(spin: number, coefficients: Numbers, top: Count, nSide: Count): Float64Array;
export function spinSynthesis(spin: number, coefficients: Numbers, top: Count, nSide: Count, options: Options): { map: Float64Array; variance: Float64Array };
export function spinAnalysis(spin: number, map: Numbers, nSide: Count, top: Count): Float64Array;
export function spinAnalysis(spin: number, map: Numbers, nSide: Count, top: Count, options: Options): { coefficients: Float64Array; variance: Float64Array };
export function spinAnalysisRefined(spin: number, map: Numbers, nSide: Count, top: Count, iterations: Count): Float64Array;
export function polar(value: Numbers, variance: Numbers): { amplitude: number; amplitudeStdDev: number; phase: number; phaseStdDev: number };
export function gradientField(coefficients: Numbers, top: Count, radius: number, nSide: Count): { north: Float64Array; east: Float64Array };
export function divergence(north: Numbers, east: Numbers, nSide: Count, top: Count, radius: number, iterations: Count): Float64Array;
export function verticalCurl(north: Numbers, east: Numbers, nSide: Count, top: Count, radius: number, iterations: Count): Float64Array;
export function laplacian(coefficients: Numbers, top: Count, radius: number): Float64Array;
export function laplacian(coefficients: Numbers, top: Count, radius: number, options: Options): { coefficients: Float64Array; uncertainty: Float64Array };
export function inverseLaplacian(coefficients: Numbers, top: Count, radius: number): Float64Array;
export function inverseLaplacian(coefficients: Numbers, top: Count, radius: number, options: Options): { coefficients: Float64Array; uncertainty: Float64Array };
export function gaussianSmooth(coefficients: Numbers, top: Count, radius: number, sigma: number): Float64Array;
export function gaussianSmooth(coefficients: Numbers, top: Count, radius: number, sigma: number, options: Options): { coefficients: Float64Array; uncertainty: Float64Array };
export function wigner3j(j1: Count, j2: Count, j3: Count, m1: number, m2: number, m3: number): number;
export function wigner3jRange(j1: Count, j2: Count, m1: number, m2: number): { first: number; count: number };
export function wigner3jAll(j1: Count, j2: Count, m1: number, m2: number): { first: number; values: Float64Array };
export function clebschGordan(j1: Count, m1: number, j2: Count, m2: number, j: Count, m: number): number;
export function gaunt(l1: Count, l2: Count, l3: Count, m1: number, m2: number, m3: number): number;
export function maskCoupling(w: Numbers, top: Count): Float64Array;
export function binMatrix(m: Numbers, top: Count, edges: ArrayLike<Count>): Float64Array;
export function binSpectrum(c: Numbers, edges: ArrayLike<Count>): Float64Array;
export function decouple(k: Numbers, n: Count, c: Numbers): Float64Array;
export function decouple(k: Numbers, n: Count, c: Numbers, options: Options): { spectrum: Float64Array; uncertainty: Float64Array };
export function apodisedCap(theta: number, radius: number, width: number): number;
export function apodisedCapSpectrum(radius: number, width: number, top: Count): Float64Array;
export function vectorSynthesis(gradient: Numbers, curl: Numbers, top: Count, radius: number, nSide: Count): { north: Float64Array; east: Float64Array };
export function vectorAnalysis(north: Numbers, east: Numbers, nSide: Count, top: Count, radius: number, iterations: Count): { gradient: Float64Array; curl: Float64Array };
export function memoryBytes(): number;
