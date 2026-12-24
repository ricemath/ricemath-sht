import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const repo = new URL("../..", import.meta.url).pathname;
const wasmPath = process.env.RICEMATH_SHT_WASM;
if (wasmPath === undefined || wasmPath === "") {
  throw new Error("RICEMATH_SHT_WASM is not set");
}
const doc = readFileSync(`${repo}docs/excel.md`, "utf8");

/** The text of the fenced block that follows a line, without the fences. */
function blockAfter(marker: string, lang: string): string {
  const start = doc.indexOf(marker);
  assert.ok(start >= 0, `marker not found: ${marker}`);
  const open = `\`\`\`${lang}\n`;
  const from = doc.indexOf(open, start);
  assert.ok(from >= 0, `no ${lang} block after ${marker}`);
  const body = from + open.length;
  return doc.slice(body, doc.indexOf("\n```", body));
}

await test("the example output equals the block of the document", async (): Promise<void> => {
  await Promise.resolve();
  const run = spawnSync(
    "node",
    ["--experimental-strip-types", `${repo}excel/examples/example.ts`, wasmPath],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const got = run.stdout.replace(/\n$/, "").split("\n");
  const want = blockAfter("<!-- expected output of excel/examples/example.ts -->", "text").split(
    "\n",
  );
  assert.ok(got.length >= 5, "the example prints too few lines");
  got.forEach((text, i) => {
    assert.equal(want[i], text, `line ${String(i + 1)} of the example output differs`);
  });
  assert.equal(want.length, got.length);
});

await test("the ts block equals the source of the example", async (): Promise<void> => {
  await Promise.resolve();
  const source = readFileSync(`${repo}excel/examples/example.ts`, "utf8");
  assert.equal(blockAfter("The source:", "ts"), source.replace(/\n$/, ""));
});

await test("the document names every id of functions.json", async (): Promise<void> => {
  await Promise.resolve();
  const json = JSON.parse(readFileSync(`${repo}excel/generated/functions.json`, "utf8")) as {
    functions: { id: string }[];
  };
  assert.ok(json.functions.length > 0);
  for (const f of json.functions) {
    assert.ok(doc.includes(`\`SHT.${f.id}\``), `the document does not name ${f.id}`);
  }
});

await test("the document has the sections and no TODO", async (): Promise<void> => {
  await Promise.resolve();
  for (const h of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${h}\n`), `missing section ${h}`);
  }
  assert.ok(doc.includes("owner steps"));
  assert.ok(!doc.includes("TODO"));
});
