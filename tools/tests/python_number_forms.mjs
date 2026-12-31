// Run the Python binding checks through the focused test runner.
import { test } from "node:test";
import assert from "node:assert/strict";
import { copyFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

test("Python wheel and number forms", () => {
  for (const name of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    copyFileSync(name, "python/" + name);
  }
  const run = spawnSync("python3", ["-I", "python/check.py"], {
    encoding: "utf8",
    timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
});
