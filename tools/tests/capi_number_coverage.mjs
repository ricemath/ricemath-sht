// Header coverage checks for bindings affected by the new C exports.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

test('language generators and C number-form exceptions stay complete', () => {
  for (const script of ['tools/gen_kotlin.py', 'tools/gen_php.py', 'tools/gen_swift.py',
    'tools/matlab/gen_mex.py', 'cobol/tools/gen_shim.py', 'fortran/tools/gen_binding.py']) {
    execFileSync('python3', ['-I', script, '--check'], { stdio: 'inherit' });
  }
  execFileSync('python3', ['-I', 'tools/check_language_functions.py'], { stdio: 'inherit' });
  execFileSync('php', ['php/tests/coverage.php'], { stdio: 'inherit' });
  execFileSync('php', ['php/tests/page.php'], { stdio: 'inherit' });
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


test('Fortran defers only ratio and integer C declarations', () => {
  const header = readFileSync('capi/include/ricemath_sht.h', 'utf8');
  const binding = readFileSync('fortran/src/ricemath_sht.f90', 'utf8');
  const policy = readFileSync('docs/language-coverage.md', 'utf8');
  const names = [...header.matchAll(/^int32_t (rm_sht_\w+)\(\w+ args,/gm)].map(m => m[1]);
  assert.ok(names.length > 0, 'no C argument-struct declarations checked');
  for (const name of names) {
    const deferred = /_(ratio|i64)$/.test(name);
    assert.equal(binding.includes(`function ${name}(`), !deferred, name);
    if (deferred) {
      const suffix = name.endsWith('_ratio') ? 'ratio' : 'i64';
      assert.ok(policy.includes(`| fortran | *_${suffix} | The forms of this language come with its own task. |`));
    }
  }
});

test('Excel documents deferred C forms and reports missing plain exports', () => {
  execFileSync('cargo', ['build', '--offline', '--locked', '--release',
    '--target', 'wasm32-unknown-unknown', '-p', 'ricemath-sht-wasm'], { stdio: 'inherit' });
  const env = { ...process.env,
    RICEMATH_SHT_WASM: `${process.cwd()}/target/wasm32-unknown-unknown/release/ricemath_sht_wasm.wasm` };
  delete env.NODE_TEST_CONTEXT;
  execFileSync('node', ['--experimental-strip-types', '--test',
    '--test-name-pattern=every function of the C header', 'excel/tests/functions-new.test.ts'], {
    stdio: 'inherit', env,
  });
});
