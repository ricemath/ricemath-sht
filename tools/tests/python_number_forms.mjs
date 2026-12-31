// Run the Python binding checks through the focused test runner.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";

test("Python wheel and number forms", () => {
  const run = spawnSync("python3", ["-I", "python/check.py"], {
    encoding: "utf8",
    timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
});
