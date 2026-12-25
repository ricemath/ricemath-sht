import * as wasm from "../../wasm/js/index.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as fns from "./functions.ts";

// Ambient declarations of the Office.js parts that this page uses. No typings package.
declare const Office: { onReady(callback?: () => void): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

/** Name of the module file. The build writes it next to the page. */
const MODULE_FILE = "ricemath_sht_wasm.wasm";

/** Every function id of functions.json, with its function. */
export const ASSOCIATIONS = {
  LEGENDRE_COLUMN: fns.legendreColumn,
  LEGENDRE_VALUE: fns.legendreValue,
  GAUSS_LEGENDRE_RINGS: fns.gaussLegendreRings,
  POLAR: fns.polar,
  WIGNER_D: fns.wignerD,
  ROTATE: fns.rotate,
  ROTATE_U: fns.rotateU,
  POWER_SPECTRUM: fns.powerSpectrum,
  POWER_SPECTRUM_U: fns.powerSpectrumU,
  SPIN_COLUMN: fns.spinColumn,
  SPIN_VALUE: fns.spinValue,
  EQUAL_AREA_RINGS: fns.equalAreaRings,
  SPIN_SCRATCH_LEN: fns.spinScratchLen,
  EQUAL_AREA_PIXELS: fns.equalAreaPixels,
  SPIN_COEFFICIENT_INDEX: fns.spinCoefficientIndex,
  SPIN_SYNTHESIS: fns.spinSynthesis,
  SPIN_SYNTHESIS_U: fns.spinSynthesisU,
  SPIN_ANALYSIS: fns.spinAnalysis,
  SPIN_ANALYSIS_U: fns.spinAnalysisU,
  SPIN_ANALYSIS_REFINED: fns.spinAnalysisRefined,
  RING_WEIGHTS: fns.ringWeights,
  COEFFICIENT_INDEX: fns.coefficientIndex,
  SYNTHESIS_AT: fns.synthesisAt,
  SYNTHESIS: fns.synthesis,
  SYNTHESIS_U: fns.synthesisU,
  ANALYSIS: fns.analysis,
  ANALYSIS_U: fns.analysisU,
  GRADIENT_FIELD: fns.gradientField,
  VECTOR_SYNTHESIS: fns.vectorSynthesis,
  VECTOR_ANALYSIS: fns.vectorAnalysis,
  DIVERGENCE: fns.divergence,
  VERTICAL_CURL: fns.verticalCurl,
  LAPLACIAN: fns.laplacian,
  LAPLACIAN_U: fns.laplacianU,
  INVERSE_LAPLACIAN: fns.inverseLaplacian,
  INVERSE_LAPLACIAN_U: fns.inverseLaplacianU,
  GAUSSIAN_SMOOTH: fns.gaussianSmooth,
  GAUSSIAN_SMOOTH_U: fns.gaussianSmoothU,
  WIGNER_3J: fns.wigner3j,
  WIGNER_3J_RANGE: fns.wigner3jRange,
  WIGNER_3J_ALL: fns.wigner3jAll,
  CLEBSCH_GORDAN: fns.clebschGordan,
  GAUNT: fns.gaunt,
  MASK_COUPLING: fns.maskCoupling,
  BIN_MATRIX: fns.binMatrix,
  BIN_SPECTRUM: fns.binSpectrum,
  DECOUPLE: fns.decouple,
  DECOUPLE_U: fns.decoupleU,
  APODISED_CAP: fns.apodisedCap,
  APODISED_CAP_SPECTRUM: fns.apodisedCapSpectrum,
} as const;

function excelCode(code: ExcelErrorCode): string {
  const codes = CustomFunctions.ErrorCode;
  if (code === "#NUM!") {
    return codes.invalidNumber;
  }
  return code === "#N/A" ? codes.notAvailable : codes.invalidValue;
}

/** Loads the module, sets the engine and the error factory, then associates every id. */
export async function register(): Promise<void> {
  await Office.onReady();
  await wasm.init(fetch(new URL(MODULE_FILE, import.meta.url)));
  setEngine({ f64: wasm });
  setErrorFactory((code, message) => new CustomFunctions.Error(excelCode(code), message));
  for (const [id, fn] of Object.entries(ASSOCIATIONS)) {
    CustomFunctions.associate(id, fn);
  }
}

void register();
