// Helpers for the generated number forms. Inputs stay in caller-owned JavaScript storage.
import { ShtError } from './index.js';

/** Round real data, including arrays and result objects, to single precision.
 * @param {unknown} value
 * @returns {unknown}
 */
export function single(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value) || ArrayBuffer.isView(value)) {
    return Float32Array.from(/** @type {ArrayLike<number>} */ (value), Math.fround);
  }
  if (typeof value === 'object' && value !== null) {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, single(item)]));
  }
  return value;
}

/** Convert a signed 64-bit integer or ratio without silently losing an integer bit.
 * @param {import('./number-forms.js').RatioInput} value
 * @param {string} name
 * @returns {number}
 */
export function roundedRatio(value, name) {
  const num = typeof value === 'bigint' ? value : value?.num;
  const den = typeof value === 'bigint' ? 1n : value?.den;
  if (typeof num !== 'bigint' || typeof den !== 'bigint') {
    throw new ShtError('invalid', name, 'must be a bigint or a ratio with bigint parts');
  }
  const min = -(1n << 63n);
  const max = (1n << 63n) - 1n;
  if (num < min || num > max || den < min || den > max) {
    throw new ShtError('overflow', name, 'must fit a signed 64-bit integer');
  }
  if (den === 0n) throw new ShtError('invalid', name, 'denominator must not be zero');
  const n = Number(num);
  const d = Number(den);
  if (BigInt(n) !== num || BigInt(d) !== den) {
    throw new ShtError('invalid', name, 'integer parts must convert to f64 without loss');
  }
  return n / d;
}
