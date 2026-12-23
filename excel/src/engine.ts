import type * as Wasm from "../../wasm/js/index.d.ts";

/** The wasm wrapper, the f64 side. */
export type F64Api = typeof Wasm;

/** The engine that the custom functions call. */
export interface Engine {
  readonly f64: F64Api;
}

/** Error codes of Excel that the functions give back. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** Makes an Excel error. Part 3 passes `CustomFunctions.Error`. */
export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Engine | undefined;
let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Sets the engine. */
export function setEngine(value: Engine): void {
  current = value;
}

/** Gives the engine. It throws before `setEngine`. */
export function engine(): Engine {
  if (current === undefined) {
    throw new Error("engine is not set: call setEngine first");
  }
  return current;
}

/** Sets the factory of Excel errors. */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

function isShtError(
  value: unknown,
): value is Error & { kind: string; argument: string; reason: string } {
  return (
    value instanceof Error &&
    typeof (value as { kind?: unknown }).kind === "string" &&
    typeof (value as { argument?: unknown }).argument === "string"
  );
}

/** Runs a wrapper call. A library error becomes an Excel error; other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!isShtError(error)) {
      throw error;
    }
    const message = `${error.argument}: ${error.reason}`;
    if (error.kind === "invalid" || error.kind === "null") {
      throw makeError("#NUM!", message);
    }
    throw makeError("#VALUE!", message);
  }
}
