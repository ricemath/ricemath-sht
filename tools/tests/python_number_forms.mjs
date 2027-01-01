// Run the Python binding checks through the focused test runner.
import { test } from "node:test";
import assert from "node:assert/strict";
import { copyFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

test("Python wheel and number forms", (context) => {
  for (const name of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    copyFileSync(name, "python/" + name);
  }
  const run = spawnSync("python3", ["-I", "python/check.py"], {
    encoding: "utf8",
    timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  const summary = run.stderr.match(/Ran \d+ tests in [^\n]+/);
  assert.ok(summary, "The Python runner must collect tests");
  context.diagnostic(summary[0]);
  for (const name of ["test_coverage", "test_large_integer", "test_plain_bits"]) {
    const lines = run.stderr.split("\n");
    const index = lines.findIndex((line) => line.startsWith(name + " ("));
    assert.ok(index >= 0, "The wheel must run " + name);
    const result = lines[index].endsWith(" ... ok")
      ? lines[index]
      : lines[index] + " " + lines[index + 1];
    assert.ok(result.endsWith(" ... ok"), result);
    context.diagnostic(result);
  }
});

test("Python generated forms and language coverage agree", () => {
  for (const script of [
    "tools/gen_python_number_forms.py",
    "tools/check_language_functions.py",
  ]) {
    const args = ["-I", script];
    if (script.includes("gen_")) args.push("--check");
    const run = spawnSync("python3", args, {
      encoding: "utf8",
      timeout: 55000,
    });
    assert.equal(run.status, 0, run.stdout + run.stderr);
  }
});
