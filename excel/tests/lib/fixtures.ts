import { readFileSync } from "node:fs";

/** One row of a fixture file. */
export interface FixtureRow {
  readonly line: number;
  readonly fn: string;
  readonly args: readonly string[];
  readonly error: string;
  readonly value: readonly number[];
  readonly scale: number;
}

/** Splits a list field. An empty field gives an empty list. */
export function list(field: string): number[] {
  return field === "" ? [] : field.split(/[;,]/).map(Number);
}

/** Reads a fixture file: `#` lines and the header are skipped, fields are tab separated. */
export function readFixtures(path: string): FixtureRow[] {
  const rows: FixtureRow[] = [];
  readFileSync(path, "utf8")
    .split("\n")
    .forEach((text, index) => {
      if (text === "" || text.startsWith("#") || text.startsWith("function\t")) {
        return;
      }
      const f = text.split("\t");
      const scale = (f[4] ?? "") === "" ? 1 : Number(f[4]);
      rows.push({
        line: index + 1,
        fn: f[0] ?? "",
        args: (f[1] ?? "").split(";"),
        error: f[2] ?? "",
        value: list(f[3] ?? ""),
        scale,
      });
    });
  return rows;
}
