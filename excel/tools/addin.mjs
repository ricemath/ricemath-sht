// Add-in tool of the Excel custom functions. Standard library only.
// Commands: functions-json [--check], check-manifest, build <out>.
// Option: --root <dir> takes the repository root from <dir> (for tests).
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const WASM_NAME = "ricemath_sht_wasm.wasm";
const BASE_URL = "https://localhost:3000/";
const GUID = /^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$/u;

/** Files that the build writes, relative to the output folder. */
const BUILD_FILES = [
  "excel/src/functions.html",
  "excel/src/register.js",
  `excel/src/${WASM_NAME}`,
  "functions.json",
  "manifest.xml",
];

class Failure extends Error {}

function fail(message) {
  throw new Failure(message);
}

function takeRoot(args) {
  const at = args.indexOf("--root");
  if (at < 0) {
    return { root: resolve(dirname(fileURLToPath(import.meta.url)), "../.."), rest: args };
  }
  const dir = args[at + 1];
  if (dir === undefined) {
    fail("--root needs a folder");
  }
  return { root: resolve(dir), rest: args.filter((_, i) => i !== at && i !== at + 1) };
}

/** Splits a parameter list at top-level commas. */
function splitParams(text) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const c = text[i];
    if ("([{<".includes(c)) {
      depth += 1;
    } else if (")]}>".includes(c) && !(c === ">" && text[i - 1] === "=")) {
      depth -= 1;
    } else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p) => p.trim()).filter((p) => p !== "");
}

/** Reads the @customfunction blocks of the sources. */
function parseSources(root) {
  const dir = join(root, "excel/src");
  const found = [];
  for (const file of readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const text = readFileSync(join(dir, file), "utf8");
    const re =
      /\/\*\*((?:(?!\*\/)[\s\S])*?)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+)\{/gu;
    for (const m of text.matchAll(re)) {
      if (!m[1].includes("@customfunction")) {
        continue;
      }
      found.push(parseBlock(file, m[1], m[2], m[3], m[4].trim()));
    }
  }
  return found;
}

function parseBlock(file, body, tsName, signature, returnType) {
  const lines = body.split("\n").map((l) => l.replace(/^\s*\*?\s?/u, "").trimEnd());
  const description = [];
  const tags = [];
  for (const line of lines) {
    const tag = /^@(\w+)\s*(.*)$/u.exec(line);
    if (tag) {
      tags.push({ name: tag[1], text: tag[2] });
    } else if (tags.length > 0) {
      const last = tags[tags.length - 1];
      last.text = `${last.text} ${line}`.trim();
    } else if (line !== "") {
      description.push(line);
    }
  }
  const idTag = tags.find((t) => t.name === "customfunction");
  const id = idTag?.text.split(/\s+/u)[0] ?? "";
  if (id === "") {
    fail(`${tsName} (${file}): @customfunction has no id`);
  }
  if (description.length === 0) {
    fail(`${id}: no description`);
  }
  const docs = new Map(
    tags
      .filter((t) => t.name === "param")
      .map((t) => {
        const m = /^(\S+)\s*(.*)$/u.exec(t.text);
        return [m?.[1] ?? "", m?.[2] ?? ""];
      }),
  );
  const parameters = splitParams(signature).map((p) => {
    const m = /^(\w+)\s*:\s*([\s\S]+)$/u.exec(p);
    if (!m) {
      fail(`${id}: cannot read parameter "${p}"`);
    }
    const text = docs.get(m[1]);
    if (text === undefined || text === "") {
      fail(`${id}: parameter ${m[1]} has no @param text`);
    }
    return {
      name: m[1],
      description: text,
      type: m[2].includes("string") && !m[2].includes("number") ? "string" : "number",
      dimensionality: m[2].includes("[]") ? "matrix" : "scalar",
    };
  });
  for (const name of docs.keys()) {
    if (!parameters.some((p) => p.name === name)) {
      fail(`${id}: @param ${name} is not a parameter`);
    }
  }
  const returns = tags.find((t) => t.name === "returns");
  if (returns === undefined || returns.text === "") {
    fail(`${id}: no @returns text`);
  }
  return {
    tsName,
    entry: {
      id,
      name: id,
      description: description.join(" "),
      parameters,
      result: { dimensionality: returnType.includes("[]") ? "matrix" : "scalar" },
    },
  };
}

/** Text of functions.json with the function id of each line. */
function renderFunctions(root) {
  const functions = parseSources(root).map((f) => f.entry);
  const out = [];
  const owner = [];
  const text = JSON.stringify({ functions }, null, 2).split("\n");
  let current = "";
  for (const line of text) {
    const m = /^ {6}"id": "([^"]+)"/u.exec(line);
    if (m) {
      current = m[1];
    }
    out.push(line);
    owner.push(current);
  }
  return { lines: out, owner, count: functions.length };
}

function functionsJson(root, check) {
  const path = join(root, "excel/generated/functions.json");
  const { lines, owner, count } = renderFunctions(root);
  const text = `${lines.join("\n")}\n`;
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
    console.log(`functions.json: ${String(count)} functions written`);
    return;
  }
  const have = existsSync(path) ? readFileSync(path, "utf8") : "";
  const haveLines = have.replace(/\n$/u, "").split("\n");
  for (let i = 0; i < Math.max(haveLines.length, lines.length); i += 1) {
    if (haveLines[i] !== lines[i]) {
      const who = owner[i] ?? owner[owner.length - 1] ?? "";
      fail(
        `functions.json differs at line ${String(i + 1)} (function ${who}): ` +
          `expected ${JSON.stringify(lines[i])}, found ${JSON.stringify(haveLines[i])}`,
      );
    }
  }
  if (!have.endsWith("\n")) {
    fail("functions.json has no final newline");
  }
  console.log(`functions.json: ${String(count)} functions match the JSDoc`);
}

/** Checks that the tags balance. Gives the root text or fails. */
function checkWellFormed(xml) {
  const stack = [];
  const re =
    /<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<(\/?)([\w:.-]+)((?:[^>"']|"[^"]*"|'[^']*')*?)(\/?)>/gu;
  let seen = 0;
  for (const m of xml.matchAll(re)) {
    if (m[2] === undefined) {
      continue;
    }
    seen += 1;
    if (m[1] === "/") {
      if (stack.pop() !== m[2]) {
        fail(`manifest.xml: tag </${m[2]}> does not match`);
      }
    } else if (m[4] !== "/") {
      stack.push(m[2]);
    }
  }
  if (stack.length > 0 || seen === 0) {
    fail(`manifest.xml: tag <${stack.pop() ?? "?"}> is not closed`);
  }
}

function attr(xml, tag, key) {
  const m = new RegExp(`<${tag}\\b[^>]*\\b${key}="([^"]*)"`, "u").exec(xml);
  return m?.[1];
}

function checkManifest(root) {
  const path = join(root, "excel/manifest.xml");
  if (!existsSync(path)) {
    fail("excel/manifest.xml does not exist");
  }
  const xml = readFileSync(path, "utf8");
  checkWellFormed(xml);
  const id = /<Id>([^<]*)<\/Id>/u.exec(xml)?.[1] ?? "";
  if (!GUID.test(id)) {
    fail(`manifest.xml: Id "${id}" is not a GUID`);
  }
  const pkg = JSON.parse(readFileSync(join(root, "excel/package.json"), "utf8"));
  const version = /<Version>([^<]*)<\/Version>/u.exec(xml)?.[1];
  if (version !== `${String(pkg.version)}.0`) {
    fail(`manifest.xml: Version "${String(version)}" must be "${String(pkg.version)}.0"`);
  }
  const space = /<bt:String id="Functions\.Namespace"[^>]*DefaultValue="([^"]*)"/u.exec(xml)?.[1];
  if (space !== "SHT") {
    fail(`manifest.xml: namespace "${String(space)}" must be "SHT"`);
  }
  if (!/<Namespace resid="Functions\.Namespace"\s*\/>/u.test(xml)) {
    fail("manifest.xml: CustomFunctions has no Namespace element");
  }
  const urls = [...xml.matchAll(/<bt:Url id="[^"]*"[^>]*DefaultValue="([^"]*)"/gu)].map(
    (m) => m[1],
  );
  const source = attr(xml, "SourceLocation", "DefaultValue");
  if (source !== undefined) {
    urls.push(source);
  }
  if (urls.length === 0) {
    fail("manifest.xml: no resource URL");
  }
  for (const url of urls) {
    if (!url.startsWith(BASE_URL) || !BUILD_FILES.includes(url.slice(BASE_URL.length))) {
      fail(`manifest.xml: resource ${url} is not a file that the build writes`);
    }
  }
  console.log(`manifest.xml: ok, ${String(urls.length)} resource URLs`);
}

function build(root, out) {
  const dist = resolve(out);
  checkManifest(root);
  mkdirSync(dist, { recursive: true });
  const tsc = spawnSync(
    "tsc",
    [
      "-p",
      join(root, "excel/tsconfig.json"),
      "--noEmit",
      "false",
      "--outDir",
      dist,
      "--rootDir",
      root,
    ],
    { stdio: "inherit" },
  );
  if (tsc.status !== 0) {
    fail("tsc failed");
  }
  const put = (from, to) => {
    mkdirSync(dirname(join(dist, to)), { recursive: true });
    copyFileSync(from, join(dist, to));
  };
  put(join(root, "wasm/js/index.js"), "wasm/js/index.js");
  put(join(root, "excel/src/functions.html"), "excel/src/functions.html");
  put(join(root, "excel/generated/functions.json"), "functions.json");
  put(join(root, "excel/manifest.xml"), "manifest.xml");
  const wasm = join(root, "target/wasm32-unknown-unknown/release", WASM_NAME);
  if (existsSync(wasm)) {
    put(wasm, `excel/src/${WASM_NAME}`);
  } else {
    console.log(`build: ${WASM_NAME} is not built; the module is not copied`);
  }
  for (const file of BUILD_FILES) {
    if (file.endsWith(".wasm") && !existsSync(wasm)) {
      continue;
    }
    if (!existsSync(join(dist, file))) {
      fail(`build: ${file} is missing in ${dist}`);
    }
  }
  console.log(`build: written to ${dist}`);
}

function main(argv) {
  const { root, rest } = takeRoot(argv);
  const [command, ...args] = rest;
  if (command === "functions-json") {
    functionsJson(root, args.includes("--check"));
  } else if (command === "check-manifest") {
    checkManifest(root);
  } else if (command === "build" && args[0] !== undefined) {
    build(root, args[0]);
  } else {
    fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out> [--root <dir>]");
  }
}

try {
  main(process.argv.slice(2));
} catch (error) {
  if (error instanceof Failure) {
    console.error(`addin: ${error.message}`);
    process.exit(1);
  }
  throw error;
}
