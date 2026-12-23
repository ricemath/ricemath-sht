import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const repo = new URL("../..", import.meta.url).pathname;
const tool = join(repo, "excel/tools/addin.mjs");

/** A copy of the files that the tool reads, in a temporary root. */
function copyRoot(): string {
  const root = mkdtempSync(join(tmpdir(), "addin-"));
  for (const path of [
    "excel/src",
    "excel/generated",
    "excel/manifest.xml",
    "excel/package.json",
    "excel/tsconfig.json",
  ]) {
    cpSync(join(repo, path), join(root, path), { recursive: true });
  }
  return root;
}

function run(root: string, ...args: string[]): { status: number | null; text: string } {
  const r = spawnSync("node", [tool, ...args, "--root", root], { encoding: "utf8" });
  return { status: r.status, text: `${r.stdout}${r.stderr}` };
}

function edit(root: string, path: string, from: string, to: string): void {
  const file = join(root, path);
  const text = readFileSync(file, "utf8");
  assert.ok(text.includes(from), `${from} is not in ${path}`);
  writeFileSync(file, text.replace(from, to));
}

await test("functions.json matches the JSDoc and holds 27 functions", async (): Promise<void> => {
  await Promise.resolve();
  const r = run(repo, "functions-json", "--check");
  assert.equal(r.status, 0, r.text);
  const json = JSON.parse(readFileSync(join(repo, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.equal(json.functions.length, 27);
});

await test("one changed @param makes --check fail and name the function", async (): Promise<void> => {
  await Promise.resolve();
  const root = copyRoot();
  edit(
    root,
    "excel/src/functions.ts",
    "@param degree Degree, a whole",
    "@param degree Grade, a whole",
  );
  const r = run(root, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /LEGENDRE_VALUE/);
});

await test("a @param without text fails and names the function", async (): Promise<void> => {
  await Promise.resolve();
  const root = copyRoot();
  edit(
    root,
    "excel/src/functions.ts",
    " * @param count Number of rings, a whole number from 1 to 65535.",
    " * @param count",
  );
  const r = run(root, "functions-json");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /GAUSS_LEGENDRE_RINGS/);
});

await test("the manifest passes check-manifest", async (): Promise<void> => {
  await Promise.resolve();
  const r = run(repo, "check-manifest");
  assert.equal(r.status, 0, r.text);
});

await test("a wrong namespace fails check-manifest", async (): Promise<void> => {
  await Promise.resolve();
  const root = copyRoot();
  edit(
    root,
    "excel/manifest.xml",
    'id="Functions.Namespace" DefaultValue="SHT"',
    'id="Functions.Namespace" DefaultValue="XYZ"',
  );
  const r = run(root, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /namespace/);
});

await test("a resource that the build does not write fails check-manifest", async (): Promise<void> => {
  await Promise.resolve();
  const root = copyRoot();
  edit(
    root,
    "excel/manifest.xml",
    "https://localhost:3000/functions.json",
    "https://localhost:3000/other.json",
  );
  const r = run(root, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /other\.json/);
});

await test("a version that differs from package.json fails check-manifest", async (): Promise<void> => {
  await Promise.resolve();
  const root = copyRoot();
  edit(root, "excel/manifest.xml", "<Version>0.1.0.0</Version>", "<Version>0.2.0.0</Version>");
  assert.notEqual(run(root, "check-manifest").status, 0);
});

await test("the map of register.ts holds every id of functions.json and no other", async (): Promise<void> => {
  await Promise.resolve();
  const json = JSON.parse(readFileSync(join(repo, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync(join(repo, "excel/src/register.ts"), "utf8");
  const body = /ASSOCIATIONS = \{([\s\S]*?)\} as const/u.exec(source)?.[1] ?? "";
  const ids = [...body.matchAll(/^\s+(\w+): fns\.\w+,$/gmu)].map((m) => m[1] ?? "");
  assert.deepEqual([...ids].sort(), json.functions.map((f) => f.id).sort());
});
