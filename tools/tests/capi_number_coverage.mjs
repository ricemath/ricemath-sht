// Header coverage checks for bindings affected by the new C exports.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

test('language generators and C number-form exceptions stay complete', () => {
  for (const script of ['tools/gen_kotlin.py', 'tools/gen_php.py', 'tools/gen_swift.py',
    'tools/matlab/gen_mex.py', 'cobol/tools/gen_shim.py']) {
    execFileSync('python3', ['-I', script, '--check'], { stdio: 'inherit' });
  }
  execFileSync('python3', ['-I', 'tools/check_language_functions.py'], { stdio: 'inherit' });
  execFileSync('php', ['php/tests/coverage.php'], { stdio: 'inherit' });
  execFileSync('node', ['wasm/tests/coverage.mjs'], { stdio: 'inherit' });
  const header = readFileSync('capi/include/ricemath_sht.h', 'utf8');
  const names = [...header.matchAll(/int32_t (rm_sht_\w+(?:_ratio|_i64))\(/g)].map(m => m[1]);
  assert.equal(names.length, 20);
  for (const language of ['kotlin', 'php', 'swift']) {
    const missing = readFileSync(`${language}/not-in-this-package.tsv`, 'utf8');
    for (const name of names) {
      const key = language === 'kotlin' ? name.replace('rm_sht_', '') : name;
      assert.ok(missing.includes(`${key}\tThe forms of this language come with its own task.`));
    }
  }
});
