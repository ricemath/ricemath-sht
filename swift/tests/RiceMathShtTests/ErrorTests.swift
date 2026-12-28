import RiceMathSht
import XCTest

final class ErrorTests: XCTestCase {
    private func rejected(_ call: () throws -> Void) throws -> ShtError {
        do {
            try call()
        } catch let error as ShtError {
            return error
        }
        throw ReplayFailure(description: "expected a ShtError")
    }

    func testWrongLengthNamesTheArgument() throws {
        let grid = Grid(family: .gaussLegendre, count: 2, longitudes: 5)
        var map = [Double](repeating: 0, count: 10)
        var scratch = [Double](repeating: 0, count: try gridScratchLen(grid: grid, top: 1))
        let coefficients = [Complex<Double>](repeating: Complex(re: 0, im: 0), count: 2)
        let error = try rejected {
            try synthesis(
                coefficients: coefficients, top: 1, grid: grid, map: &map, scratch: &scratch)
        }
        XCTAssertEqual(error.kind, .length)
        XCTAssertEqual(error.argument, "coefficients")
        XCTAssertFalse(error.reason.isEmpty)
    }

    func testFloatFormGivesTheSameKind() throws {
        let grid = Grid(family: .gaussLegendre, count: 2, longitudes: 5)
        var map = [Float](repeating: 0, count: 10)
        var scratch = [Float](repeating: 0, count: try gridScratchLenF32(grid: grid, top: 1))
        let coefficients = [Complex<Float>](repeating: Complex(re: 0, im: 0), count: 2)
        let error = try rejected {
            try synthesis(
                coefficients: coefficients, top: 1, grid: grid, map: &map, scratch: &scratch)
        }
        XCTAssertEqual(error.kind, .length)
    }

    func testPolarOfZeroWithinUncertaintyIsInvalid() throws {
        var out = [PolarResult<Double>(amplitude: 0, amplitudeStdDev: 0, phase: 0, phaseStdDev: 0)]
        let error = try rejected {
            try polar(
                value: Complex(re: 0.01, im: 0.0),
                variance: ComplexVariance(re: 0.01, im: 0.01, covariance: 0.0), out: &out)
        }
        XCTAssertEqual(error.kind, .invalid)
    }

    func testBadStdDevNamesStdDev() throws {
        var out = [0.0]
        var uncertainty = [0.0]
        var bias = [0.0]
        let error = try rejected {
            try powerSpectrumU(
                coefficients: [Complex(re: 1.0, im: 0.0)], stdDev: [-1.0], top: 0, out: &out,
                uncertainty: &uncertainty, noiseBias: &bias)
        }
        XCTAssertEqual(error.argument, "std_dev")
    }

    func testTheProcessGoesOnAfterAnError() throws {
        var out = [0.0]
        try legendreValue(m: 0, degree: 0, x: 0.5, out: &out)
        XCTAssertGreaterThan(out[0], 0.0)
    }
}
