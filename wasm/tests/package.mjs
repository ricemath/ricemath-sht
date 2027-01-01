// Package test: npm pack, offline install into a new folder, load the module and call one function.
// Needs wasm/js/ricemath_sht.wasm (run wasm/build-npm.sh first). Run: node --test wasm/tests/package.mjs
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';

const pkg = new URL('../js/', import.meta.url).pathname;

test('the packed package installs offline and loads', () => {
  const out = mkdtempSync(join(tmpdir(), 'sht-pack-'));
  const site = mkdtempSync(join(tmpdir(), 'sht-site-'));
  execFileSync('npm', ['pack', '--pack-destination', out], { cwd: pkg, stdio: 'pipe' });
  const tarball = readdirSync(out).find((f) => f.endsWith('.tgz'));
  assert.ok(tarball, 'npm pack made no tarball');
  writeFileSync(join(site, 'package.json'), '{"name":"site","private":true,"type":"module"}');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', join(out, tarball)], { cwd: site, stdio: 'pipe' });
  const script = `import * as sht from '@ricemath/sht';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
const wasm = createRequire(import.meta.url).resolve('@ricemath/sht/ricemath_sht.wasm');
sht.initSync(readFileSync(wasm));
const r = sht.gaussLegendreRings(4);
if (!(sht.gaussLegendreRingsF32(4).weights instanceof Float32Array)) throw Error('F32 package export');
if (sht.apodisedCapRatio({num: 3n, den: 4n}, 1n, {num: 1n, den: 2n}) !== 0.5) throw Error('Ratio package export');
console.log(r.weights.length);`;
  const printed = execFileSync('node', ['--input-type=module', '-e', script], { cwd: site, encoding: 'utf8' });
  assert.equal(printed.trim(), '4');
  for (const f of ['NOTICE', 'LICENSE-MIT', 'LICENSE-APACHE']) {
    assert.equal(readFileSync(join(site, 'node_modules/@ricemath/sht', f), 'utf8'), readFileSync(new URL('../../' + f, import.meta.url), 'utf8'), f);
  }
  const manifest = JSON.parse(readFileSync(join(site, 'node_modules/@ricemath/sht/package.json'), 'utf8'));
  assert.equal(manifest.name, '@ricemath/sht');
});
