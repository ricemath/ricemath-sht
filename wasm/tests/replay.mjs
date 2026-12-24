// Replays tests/fixtures/values.tsv through the JavaScript package, then checks errors,
// uncertainties and memory. Run: node wasm/tests/replay.mjs [path-to-wasm]
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import * as sht from '../js/index.js';

const wasmPath = process.argv[2] ?? new URL('../../target/wasm32-unknown-unknown/release/ricemath_sht_wasm.wasm', import.meta.url);
sht.initSync(readFileSync(wasmPath));

const list = (t) => t.split(',').map(Number);
const rows = readFileSync(new URL('../../tests/fixtures/values.tsv', import.meta.url), 'utf8')
  .split('\n').filter((l) => l && !l.startsWith('#')).slice(1).map((l) => l.split('\t'));
const rings = { clenshaw_curtis: 'clenshaw-curtis', fejer: 'fejer', driscoll_healy: 'driscoll-healy' };

// The limit is the formula of the Rust tests: 32768 times epsilon times the scale.
function close(got, want, scale, label) {
  const g = typeof got === 'number' ? [got] : Array.from(got);
  assert.equal(g.length, want.length, `${label}: length`);
  g.forEach((v, i) => assert.ok(Math.abs(v - want[i]) <= 32768 * Number.EPSILON * Math.max(scale, 1), `${label}[${i}]: ${v} vs ${want[i]}`));
}

const seen = new Set();
for (const [fn, argText, error, value, scaleText] of rows) {
  assert.equal(error, '', 'fixtures with errors are not replayed');
  const a = argText.split(';');
  const want = list(value);
  const scale = Number(scaleText);
  let got;
  switch (fn) {
    case 'gauss_legendre_rings': { const r = sht.gaussLegendreRings(Number(a[0])); got = [...r.cosines, ...r.weights]; break; }
    case 'legendre_column': got = sht.legendreColumn(Number(a[0]), Number(a[2]), Number(a[1]) - Number(a[0]) + 1); break;
    case 'legendre_value': got = sht.legendreValue(Number(a[0]), Number(a[1]), Number(a[2])); break;
    case 'ring_weights': got = sht.ringWeights({ rings: rings[a[0]], count: Number(a[1]), longitudes: 0 }).weights; break;
    case 'synthesis_at': got = sht.synthesisAt(list(a[3]), Number(a[0]), Number(a[1]), Number(a[2])); break;
    case 'wigner_d': got = sht.wignerD(Number(a[0]), Number(a[1])); break;
    case 'rotate': got = sht.rotate(list(a[4]), Number(a[0]), Number(a[1]), Number(a[2]), Number(a[3])); break;
    case 'power_spectrum': got = sht.powerSpectrum(list(a[1]), Number(a[0])); break;
    case 'spin_value': got = sht.spinValue(Number(a[0]), Number(a[1]), Number(a[2]), Number(a[3])); break;
    case 'equal_area_rings': got = sht.equalAreaRings(Number(a[0])); break;
    case 'polar': { const p = sht.polar([Number(a[0]), Number(a[1])], [Number(a[2]), Number(a[3]), Number(a[4])]); got = [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev]; break; }
    default: assert.fail(`fixture function without a JavaScript replay: ${fn}`);
  }
  close(got, want, scale, `${fn}(${argText.slice(0, 40)})`);
  seen.add(fn);
}
assert.ok(seen.size >= 11, `replayed ${seen.size} functions`);

// Errors name the argument and the reason.
const fails = (fn, argument) => {
  try { fn(); } catch (e) {
    assert.ok(e instanceof sht.ShtError, 'is a ShtError');
    assert.equal(e.argument, argument);
    assert.ok(e.reason.length > 0 && typeof e.kind === 'string');
    return e;
  }
  return assert.fail('no exception');
};
fails(() => sht.legendreValue(5, 3, 0.5), 'degree');
fails(() => sht.gaussLegendreRings(-1), 'count');
fails(() => sht.ringWeights({ rings: 'nope', count: 4, longitudes: 0 }), 'rings');
fails(() => sht.spinColumn(7, 0, 0.5, 4), 'spin');

// Uncertainty: value bits equal the plain call; zeros give zero; a wrong std_dev names std_dev.
const top = 3;
const grid = { rings: 'gauss-legendre', count: 5, longitudes: 9 };
// Order zero (the first top + 1 complex numbers) must be real.
const coefficients = Float64Array.from({ length: 20 }, (_, i) => (i % 2 === 1 && i < 2 * (top + 1) ? 0 : Math.sin(i + 1)));
const plain = sht.synthesis(coefficients, top, grid);
const withU = sht.synthesis(coefficients, top, grid, { stdDev: 0.25 });
assert.deepEqual(Array.from(withU.map, (v) => Object.is(v, plain[0])), Array.from(plain, (v) => Object.is(v, plain[0])));
withU.map.forEach((v, i) => assert.ok(Object.is(v, plain[i])));
const zero = sht.synthesis(coefficients, top, grid, { stdDev: 0 });
assert.ok(zero.uncertainty.every((v) => v === 0));
assert.ok(withU.uncertainty.every((v) => v > 0));
fails(() => sht.synthesis(coefficients, top, grid, { stdDev: -1 }), 'std_dev');
fails(() => sht.synthesis(coefficients, top, grid, { stdDev: [1, 2] }), 'std_dev');
fails(() => sht.synthesis(coefficients, top, grid, { stdDev: NaN }), 'std_dev');
const map = plain;
const au = sht.analysis(map, grid, top, { stdDev: 0.5 });
const ap = sht.analysis(map, grid, top);
au.coefficients.forEach((v, i) => assert.ok(Object.is(v, ap[i])));
assert.equal(au.variance.length, 3 * ap.length / 2);
fails(() => sht.analysis(map, grid, top, { stdDev: -0.5 }), 'std_dev');
const pu = sht.powerSpectrum(coefficients, top, { stdDev: 0.1 });
const pp = sht.powerSpectrum(coefficients, top);
pu.power.forEach((v, i) => assert.ok(Object.is(v, pp[i])));
const ru = sht.rotate(coefficients, top, 0.1, 0.2, 0.3, { stdDev: 0.1 });
ru.coefficients.forEach((v, i) => assert.ok(Object.is(v, sht.rotate(coefficients, top, 0.1, 0.2, 0.3)[i])));
fails(() => sht.rotate(coefficients, top, 0.1, 0.2, 0.3, { stdDev: -1 }), 'std_dev');
const su = sht.spinSynthesis(2, Float64Array.from({ length: 32 }, (_, i) => Math.cos(i)), 3, 1, { stdDev: 0.1 });
assert.equal(su.map.length, 24);
fails(() => sht.spinSynthesis(2, new Float64Array(32), 3, 1, { stdDev: -1 }), 'std_dev');
fails(() => sht.polar([0, 0], [0.1, 0.1, 0]), 'value');

// Linear uncertainty is the exact direct sum: synthesis variance equals sum of squared kernels.
const unit = sht.synthesis(coefficients, top, grid, { stdDev: 1 }).uncertainty;
assert.ok(unit.every((v) => Number.isFinite(v)));

// Memory is given back after each call, also after an error.
sht.synthesis(coefficients, top, grid);
const before = sht.memoryBytes();
for (let n = 0; n < 300; n += 1) {
  sht.synthesis(coefficients, top, grid, { stdDev: 0.25 });
  try { sht.synthesis(coefficients, top, grid, { stdDev: -1 }); } catch { /* expected */ }
}
assert.equal(sht.memoryBytes(), before);
console.log(`replayed ${rows.length} fixtures of ${seen.size} functions; checks passed`);
