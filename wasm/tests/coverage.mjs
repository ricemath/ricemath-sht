// Coverage test: each function of capi/include/ricemath_sht.h is in the JavaScript package, or is
// listed below with its reason. Run: node wasm/tests/coverage.mjs
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import * as sht from '../js/index.js';

const header = readFileSync(new URL('../../capi/include/ricemath_sht.h', import.meta.url), 'utf8');
const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());

/** C names (without rm_sht_) that the package does not export, each with its reason. */
const EXCEPTIONS = Object.fromEntries(
  [...header.matchAll(/^int32_t rm_sht_(\w+_(?:ratio|i64))\(/gm)].map((match) => [
    match[1], 'The forms of this language come with its own task.',
  ]),
);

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
// Number-form exceptions must not hide a missing plain function or an unknown name.
const withoutLegendre = { ...sht };
delete withoutLegendre.legendreValue;
assert.deepEqual(missing(withoutLegendre), ['legendre_value']);
assert.deepEqual(missing(sht, 'int32_t rm_sht_unknown_function(void);'), ['unknown_function']);
assert.deepEqual(missing(sht, 'int32_t rm_sht_unknown_function_ratio(void);'), ['unknown_function_ratio']);
// Keep each number-form exception tied to the published language coverage policy.
const policy = readFileSync(new URL('../../docs/language-coverage.md', import.meta.url), 'utf8');
for (const suffix of ['ratio', 'i64']) {
  const entries = Object.entries(EXCEPTIONS).filter(([name]) => name.endsWith(`_${suffix}`));
  assert.ok(entries.length > 0, `no ${suffix} coverage exceptions`);
  for (const [, reason] of entries) {
    assert.ok(policy.includes(`| wasm | *_${suffix} | ${reason} |`), `undocumented ${suffix} exception`);
  }
}
assert.equal(sht.vectorWorkLen(3, 2), 2 * (12 * 4 + 16));
assert.equal(sht.decoupleWorkLen(5), 50);
assert.equal(sht.apodisedCapWorkLen(10), 2 * 52 + 22);
console.log('coverage ok');
