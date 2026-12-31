// Number forms follow the shared register. Each supported form must be exported.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import * as sht from '../js/index.js';

const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const rows = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trim().split('\n').slice(1).map((line) => line.split('\t'));

test('every registered JavaScript number form is exported', () => {
  for (const [, name, , f32, , ratio] of rows) {
    if (f32 !== '-') assert.equal(typeof sht[camel(name) + 'F32'], 'function', name + 'F32');
    if (ratio !== '-') assert.equal(typeof sht[camel(name) + 'Ratio'], 'function', name + 'Ratio');
  }
});
