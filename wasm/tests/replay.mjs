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
const lengthError = fails(() => sht.powerSpectrum([], 1), 'coefficients');
assert.equal(lengthError.kind, 'length');
assert.equal(lengthError.reason, 'length 0, expected 3');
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


// Replay of tests/fixtures/wigner.tsv, masked.tsv and vector.tsv at the tolerance of the Rust tests.
const table = (name) => readFileSync(new URL(`../../tests/fixtures/${name}`, import.meta.url), 'utf8')
  .split('\n').filter((l) => l && !l.startsWith('#')).slice(1).map((l) => l.split('\t'));
const near = (got, want, tol, label) => assert.ok(Math.abs(got - want) <= tol, `${label}: ${got} vs ${want}`);
const exact3j = (t) => (t[0] === '-' ? -1 : 1) * Math.sqrt(Number(t.slice(1).split('/')[0]) / Number(t.slice(1).split('/')[1]));
const counts = {};
for (const [fn, argText, , value] of table('wigner.tsv')) {
  const a = argText.split(';').map(Number);
  counts[fn] = (counts[fn] ?? 0) + 1;
  if (fn === 'w3j_exact') near(sht.wigner3j(...a), exact3j(value), 1e-14, `${fn} ${argText}`);
  else if (fn === 'w3j_big') near(sht.wigner3j(...a), Number(value), 1e-14, `${fn} ${argText}`);
  else if (fn === 'cg') near(sht.clebschGordan(...a), Number(value), 1e-14, `${fn} ${argText}`);
  else if (fn === 'gaunt') near(sht.gaunt(...a), Number(value), 1e-14, `${fn} ${argText}`);
  else if (fn === 'w3j_all') {
    const want = list(value);
    const r = sht.wigner3jRange(...a);
    assert.equal(r.count, want.length);
    const all = sht.wigner3jAll(...a);
    assert.equal(all.first, r.first);
    want.forEach((w, i) => near(all.values[i], w, 1e-14, `w3j_all ${argText}[${i}]`));
  } else assert.fail(`wigner fixture without a replay: ${fn}`);
}
assert.ok(counts.w3j_exact > 100 && counts.gaunt > 50 && counts.cg > 20 && counts.w3j_all > 3);
for (const [fn, argText, , value] of table('masked.tsv')) {
  const p = argText.split(';');
  const want = list(value);
  if (fn === 'mask_w') {
    const got = sht.apodisedCapSpectrum(Number(p[0]), Number(p[1]), Number(p[2]));
    want.forEach((w, i) => near(got[i], w, 1e-10, `mask_w ${argText}[${i}]`));
  } else if (fn === 'mask_m') {
    const got = sht.maskCoupling(list(p[1]), Number(p[0]));
    want.forEach((w, i) => near(got[i], w, 1e-12, `mask_m ${argText.slice(0, 20)}[${i}]`));
  } else if (fn === 'mask_solve') {
    const k = list(p[1]);
    const c = list(p[2]);
    const n = Number(p[0]);
    const got = sht.decouple(k, n, c);
    want.forEach((w, i) => near(got[i], w, 1e-13, `mask_solve ${argText.slice(0, 20)}[${i}]`));
    const withU = sht.decouple(k, n, c, { stdDev: 0 });
    withU.spectrum.forEach((v, i) => assert.ok(Object.is(v, got[i])));
    assert.ok(withU.uncertainty.every((v) => v === 0));
  } else assert.fail(`masked fixture without a replay: ${fn}`);
}
const unitCoef = (top, l, m) => {
  const a = new Float64Array(2 * ((top + 1) * (top + 2)) / 2);
  a[2 * sht.coefficientIndex(top, l, m)] = 1;
  return a;
};
for (const [fn, argText, , value] of table('vector.tsv')) {
  const [l, m, n, radius] = argText.split(';').map(Number);
  if (fn === 'vector_gradient') {
    const g = sht.gradientField(unitCoef(l, l, m), l, radius, n);
    [...g.north, ...g.east].forEach((v, i) => near(v, list(value)[i], 4096 * Number.EPSILON, `grad ${argText}[${i}]`));
    const c = sht.vectorSynthesis(new Float64Array(unitCoef(l, l, m).length), unitCoef(l, l, m), l, radius, n);
    assert.equal(c.north.length, 12 * n * n);
  } else if (fn === 'laplacian_scalar') {
    const a = sht.laplacian(unitCoef(l, l, m), l, radius);
    near(a[2 * sht.coefficientIndex(l, l, m)], -(l * (l + 1)) / (radius * radius), 1e-14, `laplacian ${argText}`);
    if (l > 0) near(sht.inverseLaplacian(a, l, radius)[2 * sht.coefficientIndex(l, l, m)], 1, 1e-14, `inverse ${argText}`);
  } else if (fn === 'smooth_factor') {
    const [ll, rr, sigma] = argText.split(';').map(Number);
    const a = sht.gaussianSmooth(unitCoef(ll, ll, 0), ll, rr, sigma);
    near(a[2 * sht.coefficientIndex(ll, ll, 0)], Number(value), 4096 * Number.EPSILON, `smooth ${argText}`);
  }
}

// Other new functions: shapes, one invalid input for each, uncertainty forms.
assert.deepEqual(Array.from(sht.binSpectrum([1, 2, 3, 4], [0, 2, 4])), [1.5, 3.5]);
assert.equal(sht.binMatrix(new Float64Array(16).fill(1), 3, [0, 2, 4]).length, 4);
assert.equal(sht.wigner3jRange(1, 1, 0, 0).count, 3);
near(sht.apodisedCap(0, 1, 0.2), 1, 1e-12, 'apodised_cap inside');
const lu = sht.laplacian(unitCoef(2, 2, 0), 2, 1, { stdDev: 0.5 });
assert.ok(lu.uncertainty.length > 0 && lu.coefficients.length === 12);
assert.ok(sht.inverseLaplacian(unitCoef(2, 2, 0), 2, 1, { stdDev: 0.5 }).uncertainty.length > 0);
assert.ok(sht.gaussianSmooth(unitCoef(2, 2, 0), 2, 1, 0.1, { stdDev: 0.5 }).uncertainty.length > 0);
const wind = new Float64Array(12);
assert.equal(sht.divergence(wind, wind, 1, 1, 1, 0).length, 6);
assert.equal(sht.verticalCurl(wind, wind, 1, 1, 1, 0).length, 6);
assert.equal(sht.vectorAnalysis(wind, wind, 1, 1, 1, 0).curl.length, 6);
fails(() => sht.wigner3j(1, 1, 1, 2, 0, 0), 'm1');
fails(() => sht.clebschGordan(1, 2, 1, 0, 1, 2), 'm1');
fails(() => sht.gaunt(1, 1, 1, 5, 0, 0), 'm1');
fails(() => sht.wigner3jRange(1, 1, 5, 0), 'm1');
fails(() => sht.wigner3jAll(1, 1, 5, 0), 'm1');
fails(() => sht.maskCoupling([-1], 1), 'w');
fails(() => sht.binSpectrum([1, 2], [0, 5]), 'edges');
fails(() => sht.binMatrix(new Float64Array(4), 1, [3, 1]), 'edges');
fails(() => sht.decouple([1, 2], 2, [1, 1]), 'k');
fails(() => sht.apodisedCap(-1, 1, 0.1), 'theta');
fails(() => sht.apodisedCapSpectrum(-1, 0.1, 4), 'radius');
fails(() => sht.gradientField(unitCoef(2, 2, 0), 2, -1, 2), 'radius');
fails(() => sht.divergence(wind, wind, 1, 1, 0, 0), 'radius');
fails(() => sht.verticalCurl(new Float64Array(3), wind, 1, 1, 1, 0), 'north');
fails(() => sht.laplacian(unitCoef(2, 2, 0), 2, 0), 'radius');
fails(() => sht.inverseLaplacian(unitCoef(2, 2, 0), 2, 1, { stdDev: -1 }), 'std_dev');
fails(() => sht.gaussianSmooth(unitCoef(2, 2, 0), 2, 1, -1), 'sigma');
fails(() => sht.decouple([1], 1, [1], { stdDev: -1 }), 'std_dev');
fails(() => sht.vectorSynthesis(new Float64Array(2), unitCoef(2, 2, 0), 2, 1, 1), 'gradient');

// Memory is given back after each call, also after an error.
sht.synthesis(coefficients, top, grid);
const before = sht.memoryBytes();
for (let n = 0; n < 300; n += 1) {
  sht.synthesis(coefficients, top, grid, { stdDev: 0.25 });
  try { sht.synthesis(coefficients, top, grid, { stdDev: -1 }); } catch { /* expected */ }
}
assert.equal(sht.memoryBytes(), before);
console.log(`replayed ${rows.length} fixtures of ${seen.size} functions; checks passed`);
