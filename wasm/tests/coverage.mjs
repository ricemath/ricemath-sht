// Coverage test: each function of capi/include/ricemath_sht.h is in the JavaScript package, or is
// listed below with its reason. Run: node wasm/tests/coverage.mjs
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import * as sht from '../js/index.js';

const header = readFileSync(new URL('../../capi/include/ricemath_sht.h', import.meta.url), 'utf8');
const register = new Map(readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trim().split('\n').slice(1).map((line) => {
    const [, name, , f32] = line.split('\t');
    return [name, f32];
  }));
const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());

/** Gives the names of the C functions that a module object lacks. */
export function missing(module, text = header) {
  const names = [...text.matchAll(/^int32_t rm_sht_(\w+)\(/gm)].map((m) => m[1]);
  return names.filter((name) => {
    // The Number types page excludes uncertainty forms and forms absent from the register.
    if (name.endsWith('_u_f32') && register.has(name.slice(0, -6))) return false;
    // This C-only count helper has no real input or result; the page names it.
    if (name === 'grid_scratch_len_f32') return false;
    if (name.endsWith('_f32') && register.get(name.slice(0, -4)) === '-') return false;
    // A form with an uncertainty is the option `stdDev` of the plain function.
    const base = name.endsWith('_u') ? name.slice(0, -2) : name.replace(/_i64$/, '_ratio');
    return typeof module[camel(base)] !== 'function';
  });
}

assert.deepEqual(missing(sht), [], 'functions of the C header that the package lacks');
// A copy without one new function fails and names it.
const copy = { ...sht };
delete copy.wigner3jAll;
assert.deepEqual(missing(copy), ['wigner_3j_all']);
// Each F32 export must be checked, including the forms in the retained review.
const withoutSingle = { ...sht };
delete withoutSingle.binMatrixF32;
assert.deepEqual(missing(withoutSingle), ['bin_matrix_f32']);
// Number-form exceptions must not hide a missing plain function or an unknown name.
const withoutLegendre = { ...sht };
delete withoutLegendre.legendreValue;
assert.deepEqual(missing(withoutLegendre), ['legendre_value']);
assert.deepEqual(missing(sht, 'int32_t rm_sht_unknown_function(void);'), ['unknown_function']);
assert.deepEqual(missing(sht, 'int32_t rm_sht_unknown_function_ratio(void);'), ['unknown_function_ratio']);
assert.deepEqual(missing(sht, 'int32_t rm_sht_unknown_function_f32(void);'), ['unknown_function_f32']);
assert.deepEqual(missing(sht, 'int32_t rm_sht_unknown_function_u_f32(void);'), ['unknown_function_u_f32']);
assert.equal(sht.vectorWorkLen(3, 2), 2 * (12 * 4 + 16));
assert.equal(sht.decoupleWorkLen(5), 50);
assert.equal(sht.apodisedCapWorkLen(10), 2 * 52 + 22);
console.log('coverage ok');
