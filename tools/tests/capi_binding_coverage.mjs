// Focused header coverage checks for bindings affected by C number forms.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const root = process.cwd();
const out = mkdtempSync(join(tmpdir(), 'capi-binding-coverage-'));
const run = (command, args, options = {}) => execFileSync(command, args, {
  stdio: 'inherit', timeout: 55000, ...options,
});
run('cargo', ['build', '--offline', '--locked', '--release', '-p', 'ricemath-sht-capi']);
const javaSources = (folder) => readdirSync(folder, { recursive: true })
  .filter(name => name.endsWith('.java')).map(name => join(folder, name));

test('Java and Kotlin header coverage includes the C form deferrals', () => {
  const main = join(out, 'java');
  const checks = join(out, 'java-tests');
  run('javac', ['--release', '22', '-Xlint:all', '-Werror', '-d', main,
    ...javaSources('java/src/main/java')]);
  run('javac', ['--release', '22', '-cp', main, '-d', checks,
    'java/src/test/java/com/ricemath/sht/CoverageTest.java']);
  run('java', ['--enable-native-access=ALL-UNNAMED', '-cp', `${main}:${checks}`,
    'com.ricemath.sht.CoverageTest']);
  const kotlin = join(out, 'kotlin.jar');
  const sources = readdirSync('kotlin/src/main/kotlin', { recursive: true })
    .filter(name => name.endsWith('.kt')).map(name => join('kotlin/src/main/kotlin', name));
  run('kotlinc', ['-Werror', '-jvm-target', '22', '-cp', main, '-include-runtime',
    '-d', kotlin, ...sources, 'kotlin/src/test/kotlin/TestMain.kt']);
  run('java', ['--enable-native-access=ALL-UNNAMED', '-cp', `${main}:${kotlin}`,
    'TestMainKt', 'coverage']);
});

test('Swift header coverage includes the C form deferrals', () => {
  run('swift', ['test', '--package-path', 'swift', '--scratch-path', join(out, 'swift'),
    '-Xswiftc', '-warnings-as-errors', '-Xlinker', '-L', '-Xlinker', `${root}/target/release`,
    '-Xlinker', '-rpath', '-Xlinker', `${root}/target/release`,
    '--filter', 'CoverageTests']);
});

test('C sharp header coverage and C calls retain their contract', () => {
  run('dotnet', ['restore', 'csharp/tests/RiceMath.Sht.Tests.csproj', '-nologo', '-v', 'q',
    '-p:RestoreSources=']);
  run('dotnet', ['build', 'csharp/tests/RiceMath.Sht.Tests.csproj', '--no-restore',
    '-nologo', '-v', 'q']);
  run('dotnet', ['target/csharp/bin/RiceMath.Sht.Tests/Debug/net10.0/RiceMath.Sht.Tests.dll'], {
    env: { ...process.env, RICEMATH_SHT_LIB: `${root}/target/release/libricemath_sht_capi.so` },
  });
});

test('MATLAB header coverage and fixture calls retain their contract', () => {
  const mex = join(out, 'ricemath_sht_mex.mex');
  run('mkoctfile', ['--mex', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated',
    'matlab/src/mex_core.c', 'target/release/libricemath_sht_capi.a',
    '-ldl', '-lpthread', '-lm', '-o', mex]);
  run('octave', ['--no-gui', '--no-window-system', '--norc', '--quiet', '--eval',
    `addpath('matlab/src', 'matlab/generated', 'matlab/tests', '${out}'); ` +
    "[passed, total] = test('test_new_functions', 'quiet'); assert(total > 0); assert(passed == total);"]);
});
