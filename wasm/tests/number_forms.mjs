// Number forms follow the shared register. Each supported form must be exported.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import * as sht from '../js/index.js';
import { roundedRatio } from '../js/number-runtime.js';

const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const rows = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trim().split('\n').slice(1).map((line) => line.split('\t'));
sht.initSync(readFileSync(new URL('../js/ricemath_sht.wasm', import.meta.url)));

const grid = { rings: 'gauss-legendre', count: 1, longitudes: 1 };
const complex = (count, real = 0) => Array.from({ length: 2 * count }, (_, i) => i % 2 ? 0 : real);
// Translate the register examples to the existing JavaScript argument and buffer rules.
// Rows without an example use the smallest valid input of the present binding.
const examples = {
  legendre_column: [0, 1, 3],
  legendre_value: [1, 1, 0],
  mask_coupling: [[1, 0, 0], 1],
  bin_matrix: [[1, 0, 0, 1], 1, [0, 2]],
  bin_spectrum: [[1, 3, 5, 7], [0, 2, 4]],
  decouple: [[2, 0, 0, 4], 2, [2, 2]],
  apodised_cap: [0.75, 1, 0.5],
  apodised_cap_spectrum: [1, 0, 0],
  gauss_legendre_rings: [1],
  ring_weights: [grid],
  wigner_d: [0, 0.5],
  rotate: [[2, 0], 0, 0.1, 0.2, 0.3],
  power_spectrum: [[1, 0], 0],
  spin_column: [0, 0, 1, 2],
  spin_value: [0, 0, 0, 1],
  equal_area_rings: [1],
  spin_synthesis: [0, [1, 0], 0, 1],
  spin_analysis: [0, complex(12), 1, 0],
  spin_analysis_refined: [0, complex(12), 1, 0, 1],
  synthesis_at: [[1, 0], 0, 0, 0],
  synthesis: [[1, 0], 0, grid],
  analysis: [[1], grid, 0],
  polar: [[1, 0], [0, 0, 0]],
  vector_synthesis: [complex(3), complex(3), 1, 1, 1],
  gradient_field: [complex(3), 1, 1, 1],
  vector_analysis: [Array(12).fill(0), Array(12).fill(0), 1, 1, 1, 1],
  divergence: [Array(12).fill(0), Array(12).fill(0), 1, 1, 1, 1],
  vertical_curl: [Array(12).fill(0), Array(12).fill(0), 1, 1, 1, 1],
  laplacian: [complex(6, 1), 2, 2],
  inverse_laplacian: [complex(6, 1), 2, 1],
  gaussian_smooth: [complex(3, 1), 1, 1, 0],
  wigner_3j: [0, 0, 0, 0, 0, 0],
  wigner_3j_all: [0, 0, 0, 0],
  clebsch_gordan: [0, 0, 0, 0, 0, 0],
  gaunt: [0, 0, 0, 0, 0, 0],
};
// Only scalar real arguments change type. The existing real buffers keep number elements.
const scalars = {
  legendre_value: [2], apodised_cap: [0, 1, 2], spin_value: [3], synthesis_at: [2, 3],
  vector_analysis: [4], divergence: [4], vertical_curl: [4], laplacian: [2],
  inverse_laplacian: [2], gaussian_smooth: [2, 3],
};

function single(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Float32Array.from(value, Math.fround);
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, single(item)]));
  }
  return value;
}

function ratio(value) {
  // Every register example here is a dyadic number. Preserve it exactly.
  return { num: BigInt(value * 2 ** 30), den: 1n << 30n };
}

test('every registered JavaScript number form is exported', () => {
  for (const [, name, , f32, , ratio] of rows) {
    if (f32 !== '-') assert.equal(typeof sht[camel(name) + 'F32'], 'function', name + 'F32');
    if (ratio !== '-') assert.equal(typeof sht[camel(name) + 'Ratio'], 'function', name + 'Ratio');
  }
});

for (const [, name, , f32, , form] of rows) {
  const base = camel(name);
  if (f32 !== '-') test(`${base}F32 matches rounded plain example`, () => {
    const args = examples[name];
    assert.ok(args, `missing example: ${name}`);
    const rounded = args.map(single);
    // Grid counts stay integers; buffer copies are made by the present binding.
    assert.deepEqual(sht[base + 'F32'](...args), single(sht[base](...rounded)));
  });
  if (form !== '-') {
    test(`${base}Ratio accepts ratios, integers and mixed scalar examples`, () => {
      const args = examples[name];
      assert.ok(scalars[name]?.length, `missing real parameters: ${name}`);
      const converted = args.map((value, i) => scalars[name].includes(i) ? ratio(value) : value);
      assert.deepEqual(sht[base + 'Ratio'](...converted), sht[base](...args));
      const integers = args.map((value, i) => scalars[name].includes(i) ? BigInt(Math.trunc(value)) : value);
      const plain = args.map((value, i) => scalars[name].includes(i) ? Math.trunc(value) : value);
      // Avoid zero radii in the integer example.
      for (const i of scalars[name]) if (plain[i] === 0 && args[i] > 0) { plain[i] = 1; integers[i] = 1n; }
      assert.deepEqual(sht[base + 'Ratio'](...integers), sht[base](...plain));
      const mixed = converted.map((value, i) => scalars[name].includes(i) && Number.isInteger(args[i]) ? BigInt(args[i]) : value);
      assert.deepEqual(sht[base + 'Ratio'](...mixed), sht[base](...args));
    });
    test(`${base}Ratio rejects each lossy, invalid or out-of-range scalar`, () => {
      const args = examples[name].map((value, i) => scalars[name].includes(i) ? ratio(value) : value);
      for (const i of scalars[name]) {
        for (const bad of [2n ** 53n + 1n, { num: 2n ** 53n + 1n, den: 1n },
          { num: 1n, den: 0n }, 1n << 63n, -(1n << 63n) - 1n,
          { num: 1n, den: 1n << 63n }, 1, null]) {
          const copy = [...args];
          copy[i] = bad;
          assert.throws(() => sht[base + 'Ratio'](...copy), sht.ShtError);
        }
      }
    });
  }
}

test('F32 rounds inputs before computation and returns Float32Array buffers', () => {
  const x = 0.50000003;
  assert.equal(sht.apodisedCapF32(x, 1, 0.5), Math.fround(sht.apodisedCap(Math.fround(x), 1, 0.5)));
  assert.ok(sht.legendreColumnF32(0, x, 3) instanceof Float32Array);
  assert.throws(() => sht.legendreValueF32(0, 0, Number.MAX_VALUE), sht.ShtError);
  const input = [1.00000003, 0];
  const before = [...input];
  sht.powerSpectrumF32(input, 0);
  assert.deepEqual(input, before);
});

test('ratio conversion supports signed denominators and exact 64-bit boundary integers', () => {
  assert.equal(sht.apodisedCapRatio({ num: -1n, den: -2n }, 1n, 0n), sht.apodisedCap(0.5, 1, 0));
  assert.equal(roundedRatio(-(1n << 63n), 'x'), -(2 ** 63));
  assert.equal(roundedRatio({ num: -(1n << 63n), den: -1n }, 'x'), 2 ** 63);
  assert.equal(roundedRatio({ num: 0n, den: -1n }, 'x'), 0);
  assert.equal(roundedRatio({ num: 1n, den: -(1n << 63n) }, 'x'), -(2 ** -63));
  assert.equal(roundedRatio({ num: (1n << 63n) - 1n, den: (1n << 63n) - 1n }, 'x'), 1);
});

test('nonintegral ratios round once with ties to even', () => {
  const den = 1n << 53n;
  assert.equal(roundedRatio({ num: den + 1n, den }, 'x'), 1);
  assert.equal(roundedRatio({ num: den + 3n, den }, 'x'), 1 + 2 * Number.EPSILON);
  assert.equal(roundedRatio({ num: 1n, den: den + 1n }, 'x'), 1 / Number(den) - 2 ** -106);
  assert.equal(roundedRatio({ num: -1n, den: 3n }, 'x'), -1 / 3);
});

test('Number types page examples have the stated outputs', () => {
  assert.equal(sht.apodisedCap(0.75, 1, 0.5), 0.5);
  assert.equal(sht.apodisedCapF32(0.75, 1, 0.5), 0.5);
  assert.equal(sht.apodisedCapRatio({ num: 3n, den: 4n }, 1n, { num: 1n, den: 2n }), 0.5);
});

test('coverage detects a missing form and rejects unregistered exports', () => {
  const expected = new Set();
  for (const [, name, , f32, , form] of rows) {
    if (f32 !== '-') expected.add(camel(name) + 'F32');
    if (form !== '-') expected.add(camel(name) + 'Ratio');
  }
  const actual = Object.keys(sht).filter((key) => /(?:F32|Ratio)$/.test(key));
  assert.deepEqual(new Set(actual), expected);
  const types = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
  for (const name of expected) assert.ok(types.includes(`export function ${name}(`), `${name} type`);
  const copy = { ...sht };
  delete copy.legendreValueRatio;
  assert.deepEqual([...expected].filter((name) => typeof copy[name] !== 'function'), ['legendreValueRatio']);
});
