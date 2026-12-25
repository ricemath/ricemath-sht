// Coverage test: each function of capi/include/ricemath_sht.h is in the JavaScript package, or is
// listed below with its reason. Run: node wasm/tests/coverage.mjs
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import * as sht from '../js/index.js';

const header = readFileSync(new URL('../../capi/include/ricemath_sht.h', import.meta.url), 'utf8');
const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());

/** C names (without rm_sht_) that the package does not export, each with its reason. */
const EXCEPTIONS = {
  vector_work_len: 'the package computes the work size inside the call',
  decouple_work_len: 'the package computes the work size inside the call',
  apodised_cap_work_len: 'the package computes the work size inside the call',
};

/** Gives the names of the C functions that a module object lacks. */
export function missing(module, text = header) {
  const names = [...text.matchAll(/^int32_t rm_sht_(\w+)\(/gm)].map((m) => m[1]).filter((n) => !n.endsWith('_f32'));
  return names.filter((name) => {
    // A form with an uncertainty is the option `stdDev` of the plain function.
    const base = name.endsWith('_u') ? name.slice(0, -2) : name;
    return !(name in EXCEPTIONS) && typeof module[camel(base)] !== 'function';
  });
}

assert.ok(Object.keys(EXCEPTIONS).every((n) => /rm_sht_/.test(header) && header.includes(`rm_sht_${n}(`)), 'stale exception');
assert.deepEqual(missing(sht), [], 'functions of the C header that the package lacks');
// A copy without one new function fails and names it.
const copy = { ...sht };
delete copy.wigner3jAll;
assert.deepEqual(missing(copy), ['wigner_3j_all']);
console.log('coverage ok');
