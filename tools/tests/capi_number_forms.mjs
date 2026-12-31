// Focused C number-form checks for the model-worker test runner.
import { execFileSync, spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { test } from 'node:test';

test('C number-form exports and unchanged fixture results', () => {
  for (const script of ['tools/gen_capi_number_forms.py', 'tools/gen_capi.py']) {
    execFileSync('python3', ['-I', script, '--check'], { stdio: 'inherit' });
  }
  const run = spawnSync('cargo', ['test', '--offline', '-p', 'ricemath-sht-capi',
    '--test', 'number_forms', '--test', 'number_form_examples',
    '--test', 'f32_cases', '--test', 'f64_cases', '--test', 'replay',
    '--test', 'boundary', '--test', 'extra'], { encoding: 'utf8' });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  console.log(run.stdout.match(/test result:.*$/gm)?.join('\n'));
  execFileSync('cargo', ['build', '--offline', '-p', 'ricemath-sht-capi'], { stdio: 'inherit' });
  execFileSync('python3', ['-I', 'tools/check_c_page.py', 'target/debug'], { stdio: 'inherit' });
});


test('Fortran plain and f32 calls retain their fixture results', () => {
  execFileSync('python3', ['-I', 'fortran/tools/gen_binding.py', '--check'], { stdio: 'inherit' });
  execFileSync('cargo', ['build', '--offline', '--locked', '--release', '-p', 'ricemath-sht-capi'], { stdio: 'inherit' });
  for (const target of ['test_errors', 'test_fixtures']) {
    execFileSync('fpm', ['test', '--target', target,
      '--flag', '-std=f2018 -Wall -Wextra -Werror=conversion -fcheck=all',
      '--link-flag', `-L${process.cwd()}/target/release`], { cwd: 'fortran', stdio: 'inherit' });
  }
});
