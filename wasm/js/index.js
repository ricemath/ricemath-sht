// @ricemath/sht: spherical harmonic transforms for JavaScript. See README.md.
// Each call copies its inputs into WebAssembly memory, runs, copies the results out, and frees
// every block, also after an error.
export * from './number-forms.js';

const KINDS = ['invalid', 'length', 'overflow', 'null', 'internal'];
const DETAIL_SIZE = 164;
const MAX_BYTES = 0x7fffffff;

/** An error of the library. It has the kind, the argument name and the reason. */
export class ShtError extends Error {
  /**
   * @param {string} kind One of invalid, length, overflow, null, internal.
   * @param {string} argument The Rust argument name.
   * @param {string} reason The rule that the argument broke.
   */
  constructor(kind, argument, reason) {
    super(`${argument}: ${reason}`);
    this.name = 'ShtError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

// Field kinds. z: usize, i: i32, d: real, g: grid, c: complex, v: complex variance,
// ir/or: real input/output buffer, ic/oc: complex, ov: variance, os: usize output, op: polar.
// Sizes and alignments are those of wasm32 (usize is 4 bytes, real is 8).
/** @type {Record<string, [number, number]>} */
const SCALAR = { z: [4, 4], i: [4, 4], d: [8, 8], g: [12, 4], c: [16, 8], v: [24, 8] };
/** @type {Record<string, number>} */
const ELEMENT = { r: 8, c: 16, v: 24, s: 4, p: 32, u: 4, w: 8 };

/** @type {Record<string, [number, string]>} */
const SPECS = {
  gauss_legendre_rings: [0, 'or:cosines or:weights'],
  legendre_column: [1, 'z:m d:cosine or:out'],
  legendre_value: [2, 'z:m z:degree d:x or:out'],
  ring_weights: [3, 'g:rings or:cosines or:weights'],
  coefficient_index: [4, 'z:top z:l z:m os:out'],
  synthesis_at: [5, 'ic:coefficients z:top d:longitude d:cosine or:out'],
  synthesis: [6, 'ic:coefficients z:top g:grid or:map or:scratch'],
  analysis: [7, 'ir:map g:grid z:top oc:coefficients or:scratch'],
  synthesis_u: [8, 'ic:coefficients ir:std_dev z:top g:grid or:map or:uncertainty or:scratch'],
  analysis_u: [9, 'ir:map ir:std_dev g:grid z:top oc:coefficients ov:variance or:scratch'],
  wigner_d: [10, 'z:l d:beta or:out'],
  rotate: [11, 'oc:coefficients z:top d:alpha d:beta d:gamma or:scratch'],
  rotate_u: [12, 'oc:coefficients ir:std_dev z:top d:alpha d:beta d:gamma ov:uncertainty or:scratch'],
  power_spectrum: [13, 'ic:coefficients z:top or:out'],
  power_spectrum_u: [14, 'ic:coefficients ir:std_dev z:top or:out or:uncertainty or:noise_bias'],
  spin_column: [15, 'i:spin i:m d:theta or:out'],
  spin_value: [16, 'i:spin i:m z:degree d:theta or:out'],
  equal_area_rings: [17, 'z:n_side or:out'],
  spin_scratch_len: [18, 'z:top os:out'],
  equal_area_pixels: [19, 'z:n_side os:out'],
  spin_coefficient_index: [20, 'z:top z:l i:m os:out'],
  spin_synthesis: [21, 'i:spin ic:coefficients z:top z:n_side oc:map or:scratch'],
  spin_analysis: [22, 'i:spin ic:map z:n_side z:top oc:coefficients or:scratch'],
  spin_analysis_refined: [
    23,
    'i:spin ic:map z:n_side z:top z:iterations oc:coefficients oc:residual oc:delta or:scratch',
  ],
  spin_synthesis_u: [
    24,
    'i:spin ic:coefficients ir:std_dev z:top z:n_side oc:map ov:variance or:scratch',
  ],
  spin_analysis_u: [
    25,
    'i:spin ic:map ir:std_dev z:n_side z:top oc:coefficients ov:variance or:scratch',
  ],
  polar: [26, 'c:value v:variance op:out'],
  grid_scratch_len: [27, 'g:grid z:top os:out'],
  gradient_field: [28, 'ic:coefficients z:top d:radius z:n_side or:north or:east oc:work or:scratch'],
  divergence: [29, 'ir:north ir:east z:n_side z:top d:radius z:iterations oc:out oc:work or:scratch'],
  vertical_curl: [30, 'ir:north ir:east z:n_side z:top d:radius z:iterations oc:out oc:work or:scratch'],
  laplacian: [31, 'oc:coefficients z:top d:radius'],
  inverse_laplacian: [32, 'oc:coefficients z:top d:radius'],
  gaussian_smooth: [33, 'oc:coefficients z:top d:radius d:sigma'],
  laplacian_u: [34, 'oc:coefficients ir:std_dev z:top d:radius ov:uncertainty'],
  inverse_laplacian_u: [35, 'oc:coefficients ir:std_dev z:top d:radius ov:uncertainty'],
  gaussian_smooth_u: [36, 'oc:coefficients ir:std_dev z:top d:radius d:sigma ov:uncertainty'],
  wigner_3j: [37, 'z:j1 z:j2 z:j3 i:m1 i:m2 i:m3 or:out'],
  wigner_3j_range: [38, 'z:j1 z:j2 i:m1 i:m2 ou:out'],
  wigner_3j_all: [39, 'z:j1 z:j2 i:m1 i:m2 or:out os:first'],
  clebsch_gordan: [40, 'z:j1 i:m1 z:j2 i:m2 z:j i:m or:out'],
  gaunt: [41, 'z:l1 z:l2 z:l3 i:m1 i:m2 i:m3 or:out'],
  mask_coupling: [42, 'ir:w z:top or:out'],
  bin_matrix: [43, 'ir:m z:top iu:edges or:out'],
  bin_spectrum: [44, 'ir:c iu:edges or:out'],
  decouple: [45, 'ir:k z:n ir:c ow:work or:out'],
  decouple_u: [46, 'ir:k z:n ir:c ir:std_dev ow:work or:out or:uncertainty'],
  apodised_cap: [47, 'd:theta d:radius d:width or:out'],
  vector_synthesis: [49, 'ic:gradient ic:curl z:top d:radius z:n_side or:north or:east oc:work or:scratch'],
  vector_analysis: [50, 'ir:north ir:east z:n_side z:top d:radius z:iterations oc:gradient oc:curl oc:work or:scratch'],
  apodised_cap_spectrum: [48, 'd:radius d:width z:top ow:work or:out'],
};

/**
 * @typedef {object} Exports
 * @property {WebAssembly.Memory} memory
 * @property {(size: number) => number} rm_sht_alloc
 * @property {(ptr: number, size: number) => void} rm_sht_free
 * @property {(id: number, args: number, detail: number) => number} rm_sht_call
 * @property {() => number} rm_sht_count
 */

/** @type {Exports | null} */
let wasm = null;

/**
 * Starts the library from compiled or raw WebAssembly code. Call it once, before any function.
 * @param {WebAssembly.Module | BufferSource} source
 * @returns {void}
 */
export function initSync(source) {
  const module = source instanceof WebAssembly.Module ? source : new WebAssembly.Module(source);
  const instance = new WebAssembly.Instance(module, {});
  wasm = /** @type {Exports} */ (/** @type {unknown} */ (instance.exports));
}

/**
 * Starts the library. With no argument it loads `ricemath_sht.wasm` next to this file.
 * @param {WebAssembly.Module | BufferSource | Response | Promise<Response>} [source]
 * @returns {Promise<void>}
 */
export async function init(source) {
  const input = source ?? fetch(new URL('./ricemath_sht.wasm', import.meta.url));
  const value = await input;
  if (typeof Response !== 'undefined' && value instanceof Response) {
    initSync(await value.arrayBuffer());
  } else {
    initSync(/** @type {WebAssembly.Module | BufferSource} */ (value));
  }
}

/** @returns {Exports} */
function exportsOrThrow() {
  if (wasm === null) {
    throw new ShtError('internal', 'init', 'call init() or initSync() first');
  }
  return wasm;
}

/**
 * @param {unknown} value
 * @param {string} name
 * @returns {number}
 */
function toUsize(value, name) {
  const big = typeof value === 'bigint' ? value : null;
  if (big !== null) {
    if (big < 0n || big > 0xffffffffn) {
      throw new ShtError('overflow', name, 'the value does not fit');
    }
    return Number(big);
  }
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 0) {
    throw new ShtError('invalid', name, 'must be a non-negative integer');
  }
  if (value > 0xffffffff) {
    throw new ShtError('overflow', name, 'the value does not fit');
  }
  return value;
}

/**
 * @param {unknown} value
 * @param {string} name
 * @returns {number}
 */
function toInt(value, name) {
  if (typeof value !== 'number' || !Number.isInteger(value) || Math.abs(value) > 0x7fffffff) {
    throw new ShtError('invalid', name, 'must be a 32-bit integer');
  }
  return value;
}

/**
 * @param {unknown} value
 * @param {string} name
 * @returns {number}
 */
function toReal(value, name) {
  if (typeof value !== 'number') {
    throw new ShtError('invalid', name, 'must be a number');
  }
  return value;
}

/**
 * @typedef {object} Grid
 * @property {'gauss-legendre' | 'clenshaw-curtis' | 'fejer' | 'driscoll-healy'} rings
 * @property {number} count Number of rings.
 * @property {number} longitudes Samples on each ring.
 */
const RING_KINDS = ['gauss-legendre', 'clenshaw-curtis', 'fejer', 'driscoll-healy'];

/**
 * @param {unknown} grid
 * @param {string} name
 * @returns {[number, number, number]}
 */
function toGrid(grid, name) {
  const g = /** @type {Partial<Grid> | null} */ (grid);
  if (typeof g !== 'object' || g === null) {
    throw new ShtError('invalid', name, 'must be an object with rings, count and longitudes');
  }
  const kind = RING_KINDS.indexOf(String(g.rings));
  if (kind < 0) {
    throw new ShtError('invalid', name, 'unknown ring kind');
  }
  return [kind, toUsize(g.count, `${name}.count`), toUsize(g.longitudes ?? 0, `${name}.longitudes`)];
}

/**
 * @param {unknown} value
 * @param {string} name
 * @returns {Float64Array}
 */
function toFloats(value, name) {
  if (value instanceof Float64Array) {
    return value;
  }
  if (Array.isArray(value) || ArrayBuffer.isView(value)) {
    return Float64Array.from(/** @type {ArrayLike<number>} */ (value));
  }
  throw new ShtError('invalid', name, 'must be an array of numbers');
}

/**
 * @param {unknown} value
 * @param {string} name
 * @returns {Uint32Array}
 */
function toUsizeList(value, name) {
  if (!Array.isArray(value) && !ArrayBuffer.isView(value)) {
    throw new ShtError('invalid', name, 'must be an array of non-negative integers');
  }
  return Uint32Array.from(/** @type {ArrayLike<number>} */ (value), (v) => toUsize(v, name));
}

/**
 * Runs one function. Inputs are values by field name; outputs are lengths by field name.
 * @param {string} fn
 * @param {Record<string, unknown>} fields
 * @returns {Record<string, Float64Array | number>}
 */
function run(fn, fields) {
  const x = exportsOrThrow();
  const [id, text] = /** @type {[number, string]} */ (SPECS[fn]);
  const list = text.split(' ').map((item) => /** @type {[string, string]} */ (item.split(':')));
  /** @type {Array<[number, number]>} */
  const blocks = [];
  /** @param {number} size */
  const take = (size) => {
    if (size > MAX_BYTES) {
      throw new ShtError('overflow', fn, 'the result is too large');
    }
    const ptr = x.rm_sht_alloc(size);
    if (ptr === 0) {
      throw new ShtError('overflow', fn, 'out of memory');
    }
    blocks.push([ptr, size]);
    return ptr;
  };
  try {
    let offset = 0;
    /** @type {Array<[string, string, number, number, number]>} */
    const plan = [];
    for (const [kind, name] of list) {
      const [size, align] = SCALAR[kind] ?? [8, 4];
      offset = Math.ceil(offset / align) * align;
      plan.push([kind, name, offset, 0, 0]);
      offset += size;
    }
    const argsSize = Math.ceil(offset / 8) * 8;
    const args = take(argsSize);
    const detail = take(DETAIL_SIZE);
    /** @type {Array<[string, number, number, string]>} */
    const outputs = [];
    for (const [kind, name, at] of plan) {
      const given = fields[name];
      if (kind === 'z') {
        new DataView(x.memory.buffer).setUint32(args + at, toUsize(given, name), true);
      } else if (kind === 'i') {
        new DataView(x.memory.buffer).setInt32(args + at, toInt(given, name), true);
      } else if (kind === 'd') {
        new DataView(x.memory.buffer).setFloat64(args + at, toReal(given, name), true);
      } else if (kind === 'g') {
        const [k, count, longitudes] = toGrid(given, name);
        const view = new DataView(x.memory.buffer);
        view.setInt32(args + at, k, true);
        view.setUint32(args + at + 4, count, true);
        view.setUint32(args + at + 8, longitudes, true);
      } else if (kind === 'c' || kind === 'v') {
        const values = toFloats(given, name);
        const view = new DataView(x.memory.buffer);
        const need = kind === 'c' ? 2 : 3;
        if (values.length !== need) {
          throw new ShtError('length', name, `must have ${need} numbers`);
        }
        values.forEach((v, n) => view.setFloat64(args + at + 8 * n, v, true));
      } else if (kind[0] === 'i') {
        if (kind === 'iu') {
          const list32 = toUsizeList(given, name);
          const p32 = take(list32.length * 4);
          new Uint32Array(x.memory.buffer, p32, list32.length).set(list32);
          const v32 = new DataView(x.memory.buffer);
          v32.setUint32(args + at, p32, true);
          v32.setUint32(args + at + 4, list32.length, true);
          continue;
        }
        const values = toFloats(given, name);
        const ptr = take(values.length * 8);
        new Float64Array(x.memory.buffer, ptr, values.length).set(values);
        const view = new DataView(x.memory.buffer);
        view.setUint32(args + at, ptr, true);
        // The length is in elements: a complex element has two numbers.
        const per = kind === 'ic' ? 2 : 1;
        if (values.length % per !== 0) {
          throw new ShtError('length', name, 'must have an even number of values (re, im)');
        }
        view.setUint32(args + at + 4, values.length / per, true);
      } else {
        // An output buffer. A complex or variance buffer gives its length in elements.
        const element = /** @type {number} */ (ELEMENT[kind[1] ?? 'r']);
        const count = toUsize(given, name);
        const ptr = take(count * element);
        const view = new DataView(x.memory.buffer);
        view.setUint32(args + at, ptr, true);
        view.setUint32(args + at + 4, count, true);
        outputs.push([name, ptr, count, kind]);
        // An output may carry input values (rotate): see `inout` below.
        const start = fields[`${name}:init`];
        if (start !== undefined) {
          const values = toFloats(start, name);
          if (values.length !== (count * element) / 8) {
            throw new ShtError('length', name, 'wrong buffer length');
          }
          new Float64Array(x.memory.buffer, ptr, values.length).set(values);
        }
      }
    }
    const status = x.rm_sht_call(id, args, detail);
    if (status !== 0) {
      const bytes = new Uint8Array(x.memory.buffer, detail, DETAIL_SIZE);
      const text8 = (/** @type {number} */ from, /** @type {number} */ to) => {
        const part = bytes.subarray(from, to);
        const end = part.indexOf(0);
        return new TextDecoder().decode(end < 0 ? part : part.subarray(0, end));
      };
      const argument = text8(4, 36);
      const reason = text8(36, 164);
      throw new ShtError(KINDS[status - 1] ?? 'internal', argument, reason || 'the call failed');
    }
    /** @type {Record<string, Float64Array | number>} */
    const result = {};
    for (const [kind, name, at] of plan) {
      if (kind === 'os') {
        const ptr = new DataView(x.memory.buffer).getUint32(args + at, true);
        result[name] = new DataView(x.memory.buffer).getUint32(ptr, true);
      }
    }
    for (const [name, ptr, count, kind] of outputs) {
      const isSize = kind === 'os';
      if (kind === 'ou') {
        result[name] = Float64Array.from(new Uint32Array(x.memory.buffer, ptr, count));
      } else if (!isSize && kind !== 'ow') {
        const length = (count * /** @type {number} */ (ELEMENT[kind[1] ?? 'r'])) / 8;
        result[name] = new Float64Array(x.memory.buffer, ptr, length).slice();
      }
    }
    return result;
  } finally {
    for (const [ptr, size] of blocks) {
      x.rm_sht_free(ptr, size);
    }
  }
}

/**
 * @typedef {object} Options
 * @property {number | ArrayLike<number>} [stdDev] One standard uncertainty for each sample
 * (complex samples: real and imaginary part, interleaved), or one value for all samples. The
 * errors of two samples are independent.
 */

/**
 * @param {Options | undefined} options
 * @returns {Float64Array | null}
 */
function stdDevOf(options) {
  const value = options?.stdDev;
  if (value === undefined) {
    return null;
  }
  return typeof value === 'number' ? Float64Array.of(value) : toFloats(value, 'std_dev');
}

/** @param {unknown} v */
const real = (v) => toFloats(v, 'value');

/** @param {unknown} v @param {string} n */
const size = (v, n) => toUsize(v, n);

/** @param {number} n @param {number} k */
function mul(n, k) {
  const r = n * k;
  if (!Number.isSafeInteger(r) || r > 0xffffffff) {
    throw new ShtError('overflow', 'size', 'the value does not fit');
  }
  return r;
}

/**
 * @param {unknown} grid
 * @param {unknown} top
 * @returns {number}
 */
export function gridScratchLen(grid, top) {
  return /** @type {number} */ (run('grid_scratch_len', { grid, top, out: 1 }).out);
}

/**
 * Work length of the vector functions: 2 (12 nSide^2 + (top+1)^2). Same rule as the Rust function.
 * @param {number} top
 * @param {number} nSide
 * @returns {number}
 */
export function vectorWorkLen(top, nSide) {
  const t = size(top, 'top');
  const n = size(nSide, 'n_side');
  return mul(2, mul(12, mul(n, n)) + mul(t + 1, t + 1));
}

/**
 * Work length of `decouple` for n bins: 2 n^2.
 * @param {number} n
 * @returns {number}
 */
export function decoupleWorkLen(n) {
  const k = size(n, 'n');
  return mul(2, mul(k, k));
}

/**
 * Work length of `apodisedCapSpectrum`: 2 (2 top + 32) + 2 (top + 1).
 * @param {number} top
 * @returns {number}
 */
export function apodisedCapWorkLen(top) {
  const t = size(top, 'top');
  return mul(2, mul(2, t) + 32) + mul(2, t + 1);
}

/**
 * @param {unknown} top
 * @returns {number}
 */
export function spinScratchLen(top) {
  return /** @type {number} */ (run('spin_scratch_len', { top, out: 1 }).out);
}

/**
 * Ring cosines and quadrature weights of the Gauss-Legendre grid.
 * @param {number} count
 * @returns {{cosines: Float64Array, weights: Float64Array}}
 */
export function gaussLegendreRings(count) {
  const n = size(count, 'count');
  const r = run('gauss_legendre_rings', { cosines: n, weights: n });
  return { cosines: /** @type {Float64Array} */ (r.cosines), weights: /** @type {Float64Array} */ (r.weights) };
}

/**
 * Normalised associated Legendre functions of order m and degrees m .. m + count - 1.
 * @param {number} m
 * @param {number} cosine
 * @param {number} count
 * @returns {Float64Array}
 */
export function legendreColumn(m, cosine, count) {
  return /** @type {Float64Array} */ (run('legendre_column', { m, cosine, out: size(count, 'count') }).out);
}

/**
 * One normalised associated Legendre function.
 * @param {number} m
 * @param {number} degree
 * @param {number} x
 * @returns {number}
 */
export function legendreValue(m, degree, x) {
  return /** @type {Float64Array} */ (run('legendre_value', { m, degree, x, out: 1 }).out)[0] ?? NaN;
}

/**
 * Ring cosines and weights of a grid family.
 * @param {Grid} rings Only `rings` and `count` are used.
 * @returns {{cosines: Float64Array, weights: Float64Array}}
 */
export function ringWeights(rings) {
  const n = size(rings?.count, 'rings.count');
  const r = run('ring_weights', { rings, cosines: n, weights: n });
  return { cosines: /** @type {Float64Array} */ (r.cosines), weights: /** @type {Float64Array} */ (r.weights) };
}

/**
 * Index of the coefficient of degree l and order m (order first, m from 0).
 * @param {number} top
 * @param {number} l
 * @param {number} m
 * @returns {number}
 */
export function coefficientIndex(top, l, m) {
  return /** @type {number} */ (run('coefficient_index', { top, l, m, out: 1 }).out);
}

/**
 * One real map sample from coefficients (interleaved re, im).
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {number} longitude
 * @param {number} cosine
 * @returns {number}
 */
export function synthesisAt(coefficients, top, longitude, cosine) {
  return /** @type {Float64Array} */ (run('synthesis_at', { coefficients, top, longitude, cosine, out: 1 }).out)[0] ?? NaN;
}

/**
 * Real map of coefficients. With `stdDev` it returns `{map, uncertainty}`.
 * @param {ArrayLike<number>} coefficients Interleaved re, im; order first, m from 0.
 * @param {number} top
 * @param {Grid} grid
 * @param {Options} [options]
 * @returns {Float64Array | {map: Float64Array, uncertainty: Float64Array}}
 */
export function synthesis(coefficients, top, grid, options) {
  const maps = mul(size(grid?.count, 'grid.count'), size(grid?.longitudes, 'grid.longitudes'));
  const scratch = gridScratchLen(grid, top);
  const std = stdDevOf(options);
  if (std === null) {
    return /** @type {Float64Array} */ (run('synthesis', { coefficients, top, grid, map: maps, scratch }).map);
  }
  const r = run('synthesis_u', { coefficients, std_dev: std, top, grid, map: maps, uncertainty: maps, scratch });
  return { map: /** @type {Float64Array} */ (r.map), uncertainty: /** @type {Float64Array} */ (r.uncertainty) };
}

/** @param {number} top */
const triangle = (top) => mul(top + 1, top + 2) / 2;

/**
 * Coefficients of a real map. With `stdDev` it returns `{coefficients, variance}`; each variance
 * is three numbers: of Re, of Im, and their covariance.
 * @param {ArrayLike<number>} map
 * @param {Grid} grid
 * @param {number} top
 * @param {Options} [options]
 * @returns {Float64Array | {coefficients: Float64Array, variance: Float64Array}}
 */
export function analysis(map, grid, top, options) {
  const n = triangle(size(top, 'top'));
  const scratch = gridScratchLen(grid, top);
  const std = stdDevOf(options);
  if (std === null) {
    return /** @type {Float64Array} */ (run('analysis', { map, grid, top, coefficients: n, scratch }).coefficients);
  }
  const r = run('analysis_u', { map, std_dev: std, grid, top, coefficients: n, variance: n, scratch });
  return { coefficients: /** @type {Float64Array} */ (r.coefficients), variance: /** @type {Float64Array} */ (r.variance) };
}

/**
 * Wigner d matrix of degree l, (2l+1) x (2l+1), row first.
 * @param {number} l
 * @param {number} beta
 * @returns {Float64Array}
 */
export function wignerD(l, beta) {
  const side = mul(2, size(l, 'l')) + 1;
  return /** @type {Float64Array} */ (run('wigner_d', { l, beta, out: mul(side, side) }).out);
}

/**
 * Rotates coefficients (interleaved re, im). Returns a new array. With `stdDev` it returns
 * `{coefficients, uncertainty}`.
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {number} alpha
 * @param {number} beta
 * @param {number} gamma
 * @param {Options} [options]
 * @returns {Float64Array | {coefficients: Float64Array, uncertainty: Float64Array}}
 */
export function rotate(coefficients, top, alpha, beta, gamma, options) {
  const n = triangle(size(top, 'top'));
  const side = mul(2, top) + 1;
  const scratch = mul(side, side) + 2 * (top + 1);
  const std = stdDevOf(options);
  const base = { 'coefficients:init': real(coefficients), coefficients: n, top, alpha, beta, gamma, scratch };
  if (std === null) {
    return /** @type {Float64Array} */ (run('rotate', base).coefficients);
  }
  const r = run('rotate_u', { ...base, std_dev: std, uncertainty: n });
  return { coefficients: /** @type {Float64Array} */ (r.coefficients), uncertainty: /** @type {Float64Array} */ (r.uncertainty) };
}

/**
 * Power at each degree 0 .. top. With `stdDev` it returns `{power, uncertainty, noiseBias}`.
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {Options} [options]
 * @returns {Float64Array | {power: Float64Array, uncertainty: Float64Array, noiseBias: Float64Array}}
 */
export function powerSpectrum(coefficients, top, options) {
  const n = size(top, 'top') + 1;
  const std = stdDevOf(options);
  if (std === null) {
    return /** @type {Float64Array} */ (run('power_spectrum', { coefficients, top, out: n }).out);
  }
  const r = run('power_spectrum_u', { coefficients, std_dev: std, top, out: n, uncertainty: n, noise_bias: n });
  return {
    power: /** @type {Float64Array} */ (r.out),
    uncertainty: /** @type {Float64Array} */ (r.uncertainty),
    noiseBias: /** @type {Float64Array} */ (r.noise_bias),
  };
}

/**
 * Spin-weighted column of degrees |m|.. for `count` degrees, without the longitude factor.
 * @param {number} spin
 * @param {number} m
 * @param {number} theta
 * @param {number} count
 * @returns {Float64Array}
 */
export function spinColumn(spin, m, theta, count) {
  return /** @type {Float64Array} */ (run('spin_column', { spin, m, theta, out: size(count, 'count') }).out);
}

/**
 * One spin-weighted value without the longitude factor.
 * @param {number} spin
 * @param {number} m
 * @param {number} degree
 * @param {number} theta
 * @returns {number}
 */
export function spinValue(spin, m, degree, theta) {
  return /** @type {Float64Array} */ (run('spin_value', { spin, m, degree, theta, out: 1 }).out)[0] ?? NaN;
}

/**
 * Triples of cosine, pixel count and first longitude of the equal-area rings.
 * @param {number} nSide
 * @returns {Float64Array}
 */
export function equalAreaRings(nSide) {
  const n = size(nSide, 'n_side');
  return /** @type {Float64Array} */ (run('equal_area_rings', { n_side: n, out: mul(3, mul(4, n) - 1) }).out);
}

/**
 * Number of equal-area pixels, 12 nSide^2.
 * @param {number} nSide
 * @returns {number}
 */
export function equalAreaPixels(nSide) {
  return /** @type {number} */ (run('equal_area_pixels', { n_side: nSide, out: 1 }).out);
}

/**
 * Index of degree l and signed order m in spin coefficients.
 * @param {number} top
 * @param {number} l
 * @param {number} m
 * @returns {number}
 */
export function spinCoefficientIndex(top, l, m) {
  return /** @type {number} */ (run('spin_coefficient_index', { top, l, m, out: 1 }).out);
}

/**
 * Complex map on the equal-area rings (interleaved). With `stdDev` it returns `{map, variance}`.
 * @param {number} spin
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {number} nSide
 * @param {Options} [options]
 * @returns {Float64Array | {map: Float64Array, variance: Float64Array}}
 */
export function spinSynthesis(spin, coefficients, top, nSide, options) {
  const pixels = mul(12, mul(size(nSide, 'n_side'), nSide));
  const scratch = spinScratchLen(top);
  const std = stdDevOf(options);
  const base = { spin, coefficients, top, n_side: nSide, map: pixels, scratch };
  if (std === null) {
    return /** @type {Float64Array} */ (run('spin_synthesis', base).map);
  }
  const r = run('spin_synthesis_u', { ...base, std_dev: std, variance: pixels });
  return { map: /** @type {Float64Array} */ (r.map), variance: /** @type {Float64Array} */ (r.variance) };
}

/** @param {number} top */
const squareOf = (top) => mul(top + 1, top + 1);

/**
 * Signed-order coefficients of an equal-area complex map. With `stdDev` it returns
 * `{coefficients, variance}`.
 * @param {number} spin
 * @param {ArrayLike<number>} map
 * @param {number} nSide
 * @param {number} top
 * @param {Options} [options]
 * @returns {Float64Array | {coefficients: Float64Array, variance: Float64Array}}
 */
export function spinAnalysis(spin, map, nSide, top, options) {
  const n = squareOf(size(top, 'top'));
  const scratch = spinScratchLen(top);
  const std = stdDevOf(options);
  const base = { spin, map, n_side: nSide, top, coefficients: n, scratch };
  if (std === null) {
    return /** @type {Float64Array} */ (run('spin_analysis', base).coefficients);
  }
  const r = run('spin_analysis_u', { ...base, std_dev: std, variance: n });
  return { coefficients: /** @type {Float64Array} */ (r.coefficients), variance: /** @type {Float64Array} */ (r.variance) };
}

/**
 * Spin analysis with `iterations` residual corrections.
 * @param {number} spin
 * @param {ArrayLike<number>} map
 * @param {number} nSide
 * @param {number} top
 * @param {number} iterations
 * @returns {Float64Array}
 */
export function spinAnalysisRefined(spin, map, nSide, top, iterations) {
  const n = squareOf(size(top, 'top'));
  const pixels = mul(12, mul(size(nSide, 'n_side'), nSide));
  const scratch = spinScratchLen(top);
  return /** @type {Float64Array} */ (
    run('spin_analysis_refined', { spin, map, n_side: nSide, top, iterations, coefficients: n, residual: pixels, delta: n, scratch }).coefficients
  );
}

/**
 * Amplitude and phase of a complex value with its variances.
 * @param {ArrayLike<number>} value [re, im]
 * @param {ArrayLike<number>} variance [var re, var im, covariance]
 * @returns {{amplitude: number, amplitudeStdDev: number, phase: number, phaseStdDev: number}}
 */
export function polar(value, variance) {
  const out = /** @type {Float64Array} */ (run('polar', { value, variance, out: 1 }).out);
  return {
    amplitude: out[0] ?? NaN,
    amplitudeStdDev: out[1] ?? NaN,
    phase: out[2] ?? NaN,
    phaseStdDev: out[3] ?? NaN,
  };
}

/** @param {number} top @param {number} nSide */
const vectorWork = (top, nSide) => mul(2, mul(12, mul(nSide, nSide)) + squareOf(top));

/**
 * Tangent field of a scalar potential (gradient) on the equal-area grid.
 * @param {ArrayLike<number>} coefficients Interleaved re, im; order first, m from 0.
 * @param {number} top
 * @param {number} radius
 * @param {number} nSide
 * @returns {{north: Float64Array, east: Float64Array}}
 */
export function gradientField(coefficients, top, radius, nSide) {
  const pixels = mul(12, mul(size(nSide, 'n_side'), nSide));
  const r = run('gradient_field', {
    coefficients, top, radius, n_side: nSide, north: pixels, east: pixels,
    work: vectorWork(size(top, 'top'), nSide), scratch: spinScratchLen(top),
  });
  return { north: /** @type {Float64Array} */ (r.north), east: /** @type {Float64Array} */ (r.east) };
}

/**
 * Tangent field of a gradient potential and a curl potential on the equal-area grid.
 * @param {ArrayLike<number>} gradient Interleaved re, im; order first, m from 0.
 * @param {ArrayLike<number>} curl Same layout as `gradient`.
 * @param {number} top
 * @param {number} radius
 * @param {number} nSide
 * @returns {{north: Float64Array, east: Float64Array}}
 */
export function vectorSynthesis(gradient, curl, top, radius, nSide) {
  const pixels = mul(12, mul(size(nSide, 'n_side'), nSide));
  const r = run('vector_synthesis', {
    gradient, curl, top, radius, n_side: nSide, north: pixels, east: pixels,
    work: vectorWork(size(top, 'top'), nSide), scratch: spinScratchLen(top),
  });
  return { north: /** @type {Float64Array} */ (r.north), east: /** @type {Float64Array} */ (r.east) };
}

/**
 * Gradient and curl potentials (coefficients) of a wind field.
 * @param {ArrayLike<number>} north
 * @param {ArrayLike<number>} east
 * @param {number} nSide
 * @param {number} top
 * @param {number} radius
 * @param {number} iterations
 * @returns {{gradient: Float64Array, curl: Float64Array}}
 */
export function vectorAnalysis(north, east, nSide, top, radius, iterations) {
  const n = triangle(size(top, 'top'));
  const r = run('vector_analysis', {
    north, east, n_side: nSide, top, radius, iterations, gradient: n, curl: n,
    work: vectorWork(top, size(nSide, 'n_side')), scratch: spinScratchLen(top),
  });
  return { gradient: /** @type {Float64Array} */ (r.gradient), curl: /** @type {Float64Array} */ (r.curl) };
}

/**
 * @param {'divergence' | 'vertical_curl'} fn
 * @param {ArrayLike<number>} north
 * @param {ArrayLike<number>} east
 * @param {number} nSide
 * @param {number} top
 * @param {number} radius
 * @param {number} iterations
 * @returns {Float64Array}
 */
function windScalar(fn, north, east, nSide, top, radius, iterations) {
  const n = triangle(size(top, 'top'));
  const r = run(fn, {
    north, east, n_side: nSide, top, radius, iterations, out: n,
    work: vectorWork(top, size(nSide, 'n_side')), scratch: spinScratchLen(top),
  });
  return /** @type {Float64Array} */ (r.out);
}

/**
 * Spherical harmonic coefficients of the divergence of a wind field.
 * @param {ArrayLike<number>} north
 * @param {ArrayLike<number>} east
 * @param {number} nSide
 * @param {number} top
 * @param {number} radius
 * @param {number} iterations
 * @returns {Float64Array}
 */
export function divergence(north, east, nSide, top, radius, iterations) {
  return windScalar('divergence', north, east, nSide, top, radius, iterations);
}

/**
 * Spherical harmonic coefficients of the vertical curl of a wind field.
 * @param {ArrayLike<number>} north
 * @param {ArrayLike<number>} east
 * @param {number} nSide
 * @param {number} top
 * @param {number} radius
 * @param {number} iterations
 * @returns {Float64Array}
 */
export function verticalCurl(north, east, nSide, top, radius, iterations) {
  return windScalar('vertical_curl', north, east, nSide, top, radius, iterations);
}

/**
 * @param {string} fn
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {Record<string, unknown>} extra
 * @param {Options | undefined} options
 * @returns {Float64Array | {coefficients: Float64Array, uncertainty: Float64Array}}
 */
function diagonal(fn, coefficients, top, extra, options) {
  const n = triangle(size(top, 'top'));
  const std = stdDevOf(options);
  const base = { 'coefficients:init': real(coefficients), coefficients: n, top, ...extra };
  if (std === null) {
    return /** @type {Float64Array} */ (run(fn, base).coefficients);
  }
  const r = run(`${fn}_u`, { ...base, std_dev: std, uncertainty: n });
  return { coefficients: /** @type {Float64Array} */ (r.coefficients), uncertainty: /** @type {Float64Array} */ (r.uncertainty) };
}

/**
 * Applies the Laplace-Beltrami operator. Returns a new array. With `stdDev` it returns
 * `{coefficients, uncertainty}`.
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {number} radius
 * @param {Options} [options]
 * @returns {Float64Array | {coefficients: Float64Array, uncertainty: Float64Array}}
 */
export function laplacian(coefficients, top, radius, options) {
  return diagonal('laplacian', coefficients, top, { radius }, options);
}

/**
 * Inverts the Laplace-Beltrami operator (degree 0 becomes zero).
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {number} radius
 * @param {Options} [options]
 * @returns {Float64Array | {coefficients: Float64Array, uncertainty: Float64Array}}
 */
export function inverseLaplacian(coefficients, top, radius, options) {
  return diagonal('inverse_laplacian', coefficients, top, { radius }, options);
}

/**
 * Smooths coefficients with a Gaussian of width `sigma` (radians) on a sphere of `radius`.
 * @param {ArrayLike<number>} coefficients
 * @param {number} top
 * @param {number} radius
 * @param {number} sigma
 * @param {Options} [options]
 * @returns {Float64Array | {coefficients: Float64Array, uncertainty: Float64Array}}
 */
export function gaussianSmooth(coefficients, top, radius, sigma, options) {
  return diagonal('gaussian_smooth', coefficients, top, { radius, sigma }, options);
}

/**
 * Wigner 3j symbol (j1 j2 j3; m1 m2 m3).
 * @param {number} j1 @param {number} j2 @param {number} j3
 * @param {number} m1 @param {number} m2 @param {number} m3
 * @returns {number}
 */
export function wigner3j(j1, j2, j3, m1, m2, m3) {
  return /** @type {Float64Array} */ (run('wigner_3j', { j1, j2, j3, m1, m2, m3, out: 1 }).out)[0] ?? NaN;
}

/**
 * Smallest allowed j3 and the number of allowed j3 of one family.
 * @param {number} j1 @param {number} j2 @param {number} m1 @param {number} m2
 * @returns {{first: number, count: number}}
 */
export function wigner3jRange(j1, j2, m1, m2) {
  const out = /** @type {Float64Array} */ (run('wigner_3j_range', { j1, j2, m1, m2, out: 2 }).out);
  return { first: out[0] ?? NaN, count: out[1] ?? NaN };
}

/**
 * Every Wigner 3j symbol (j1 j2 j3; m1 m2 -m1-m2) of one family, for j3 from `first`.
 * @param {number} j1 @param {number} j2 @param {number} m1 @param {number} m2
 * @returns {{first: number, values: Float64Array}}
 */
export function wigner3jAll(j1, j2, m1, m2) {
  const { count } = wigner3jRange(j1, j2, m1, m2);
  const r = run('wigner_3j_all', { j1, j2, m1, m2, out: count, first: 1 });
  return { first: /** @type {number} */ (r.first), values: /** @type {Float64Array} */ (r.out) };
}

/**
 * Clebsch-Gordan coefficient <j1 m1 j2 m2 | j m>.
 * @param {number} j1 @param {number} m1 @param {number} j2 @param {number} m2
 * @param {number} j @param {number} m
 * @returns {number}
 */
export function clebschGordan(j1, m1, j2, m2, j, m) {
  return /** @type {Float64Array} */ (run('clebsch_gordan', { j1, m1, j2, m2, j, m, out: 1 }).out)[0] ?? NaN;
}

/**
 * Gaunt coefficient of three spherical harmonics.
 * @param {number} l1 @param {number} l2 @param {number} l3
 * @param {number} m1 @param {number} m2 @param {number} m3
 * @returns {number}
 */
export function gaunt(l1, l2, l3, m1, m2, m3) {
  return /** @type {Float64Array} */ (run('gaunt', { l1, l2, l3, m1, m2, m3, out: 1 }).out)[0] ?? NaN;
}

/**
 * Mode-coupling matrix, (top+1) x (top+1), row first, of a mask power spectrum `w`.
 * @param {ArrayLike<number>} w
 * @param {number} top
 * @returns {Float64Array}
 */
export function maskCoupling(w, top) {
  return /** @type {Float64Array} */ (run('mask_coupling', { w, top, out: squareOf(size(top, 'top')) }).out);
}

/**
 * @param {unknown} edges
 * @returns {number}
 */
function bins(edges) {
  return Math.max(0, (/** @type {ArrayLike<number>} */ (edges)?.length ?? 0) - 1);
}

/**
 * Bins a coupling matrix `m` ((top+1) x (top+1)) with bin `edges`.
 * @param {ArrayLike<number>} m
 * @param {number} top
 * @param {ArrayLike<number>} edges
 * @returns {Float64Array}
 */
export function binMatrix(m, top, edges) {
  const nb = bins(edges);
  return /** @type {Float64Array} */ (run('bin_matrix', { m, top, edges, out: mul(nb, nb) }).out);
}

/**
 * Averages a spectrum `c` in the bins given by `edges`.
 * @param {ArrayLike<number>} c
 * @param {ArrayLike<number>} edges
 * @returns {Float64Array}
 */
export function binSpectrum(c, edges) {
  return /** @type {Float64Array} */ (run('bin_spectrum', { c, edges, out: bins(edges) }).out);
}

/**
 * Solves the binned coupling `k` (n x n) for the spectrum `c`. With `stdDev` it returns
 * `{spectrum, uncertainty}`.
 * @param {ArrayLike<number>} k
 * @param {number} n
 * @param {ArrayLike<number>} c
 * @param {Options} [options]
 * @returns {Float64Array | {spectrum: Float64Array, uncertainty: Float64Array}}
 */
export function decouple(k, n, c, options) {
  const count = size(n, 'n');
  const work = mul(2, mul(count, count));
  const one = stdDevOf(options);
  const std = one !== null && one.length === 1 ? new Float64Array(count).fill(one[0] ?? 0) : one;
  if (std === null) {
    return /** @type {Float64Array} */ (run('decouple', { k, n, c, work, out: count }).out);
  }
  const r = run('decouple_u', { k, n, c, std_dev: std, work, out: count, uncertainty: count });
  return { spectrum: /** @type {Float64Array} */ (r.out), uncertainty: /** @type {Float64Array} */ (r.uncertainty) };
}

/**
 * Value of an apodised cap mask at polar angle `theta`.
 * @param {number} theta @param {number} radius @param {number} width
 * @returns {number}
 */
export function apodisedCap(theta, radius, width) {
  return /** @type {Float64Array} */ (run('apodised_cap', { theta, radius, width, out: 1 }).out)[0] ?? NaN;
}

/**
 * Power spectrum of an apodised cap mask, degrees 0 .. top.
 * @param {number} radius @param {number} width @param {number} top
 * @returns {Float64Array}
 */
export function apodisedCapSpectrum(radius, width, top) {
  const t = size(top, 'top');
  const work = mul(2, mul(2, t) + 32) + mul(2, t + 1);
  return /** @type {Float64Array} */ (run('apodised_cap_spectrum', { radius, width, top, work, out: t + 1 }).out);
}

/**
 * Size in bytes of the WebAssembly memory. It does not grow when calls give back their memory.
 * @returns {number}
 */
export function memoryBytes() {
  return exportsOrThrow().memory.buffer.byteLength;
}
