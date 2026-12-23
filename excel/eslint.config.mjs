import { createRequire } from "node:module";
import { readdirSync } from "node:fs";
import { join } from "node:path";

const tools =
  process.env.RICEMATH_JS_TOOLS ?? join(process.env.HOME ?? "", ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "node_modules", "x.js"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const here = new URL(".", import.meta.url).pathname;

// One program over the sources and the tests; the tests get their node types from the host tools.
const files = [
  ...readdirSync(join(here, "src")).map((f) => join(here, "src", f)),
  ...readdirSync(join(here, "tests")).map((f) => join(here, "tests", f)),
  join(here, "../wasm/js/index.d.ts"),
].filter((f) => f.endsWith(".ts"));
const program = ts.createProgram(files, {
  strict: true,
  erasableSyntaxOnly: true,
  noUncheckedIndexedAccess: true,
  verbatimModuleSyntax: true,
  allowImportingTsExtensions: true,
  module: ts.ModuleKind.NodeNext,
  moduleResolution: ts.ModuleResolutionKind.NodeNext,
  target: ts.ScriptTarget.ES2022,
  skipLibCheck: true,
  noEmit: true,
  types: ["node"],
  typeRoots: [join(tools, "node_modules", "@types")],
});

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["**/*.ts"],
    languageOptions: { parserOptions: { programs: [program] } },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
