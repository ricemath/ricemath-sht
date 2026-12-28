import Foundation
import RiceMathSht
import XCTest

final class Tally: @unchecked Sendable {
    private let lock = NSLock()
    private var total = 0
    private var failures: [String] = []

    func add(_ count: Int) { lock.withLock { total += count } }
    func fail(_ text: String) { lock.withLock { failures.append(text) } }
    var snapshot: (Int, [String]) { lock.withLock { (total, failures) } }
}

final class ReplayTests: XCTestCase {
    func testReplayOfTheFixtures() throws {
        let rows = try loadRows()
        XCTAssertGreaterThan(rows.count, 100)
        XCTAssertEqual(try replayAll(rows), rows.count)
        let replayed = Set(rows.map(\.function))
        let header = try Repo.text("capi/include/ricemath_sht.h")
        let names = header.matches(of: /int32_t rm_sht_(\w+?)(_f32)?\(/).map { String($0.1) }
        for name in Set(names).subtracting(replayed).sorted() {
            print("no replay data: \(name): tests/fixtures/values.tsv has no row for it")
        }
    }

    func testFloatFormsAgreeWithDoubleForms() throws {
        var w32 = [Float](repeating: 0, count: 3)
        var c32 = [Float](repeating: 0, count: 3)
        try gaussLegendreRings(cosines: &c32, weights: &w32)
        var w64 = [Double](repeating: 0, count: 3)
        var c64 = [Double](repeating: 0, count: 3)
        try gaussLegendreRings(cosines: &c64, weights: &w64)
        for i in 0..<3 {
            XCTAssertEqual(Double(w32[i]), w64[i], accuracy: 1e-6)
            XCTAssertEqual(Double(c32[i]), c64[i], accuracy: 1e-6)
        }
        var a = [Float(0)]
        var b = [0.0]
        try legendreValue(m: 0, degree: 2, x: Float(0.5), out: &a)
        try legendreValue(m: 0, degree: 2, x: 0.5, out: &b)
        XCTAssertEqual(Double(a[0]), b[0], accuracy: 1e-6)
    }

    func testZeroDeviationAndRoundTrip() throws {
        let coefficients = complexList([1.0, 0.0, 0.5, 0.0, 0.25, 0.125])
        let grid = Grid(family: .gaussLegendre, count: 2, longitudes: 5)
        var scratchLength = try gridScratchLen(grid: grid, top: 1)
        var scratch = [Double](repeating: 0, count: scratchLength)
        var map = [Double](repeating: 0, count: 10)
        try synthesis(coefficients: coefficients, top: 1, grid: grid, map: &map, scratch: &scratch)
        var map2 = [Double](repeating: 0, count: 10)
        var uncertainty = [Double](repeating: 1, count: 10)
        scratchLength = try gridScratchLen(grid: grid, top: 1)
        scratch = [Double](repeating: 0, count: scratchLength)
        try synthesisU(
            coefficients: coefficients, stdDev: [0.0], top: 1, grid: grid, map: &map2,
            uncertainty: &uncertainty, scratch: &scratch)
        XCTAssertEqual(map, map2)
        XCTAssertEqual(uncertainty, [Double](repeating: 0, count: 10))
        var back = [Complex<Double>](repeating: Complex(re: 0, im: 0), count: 6)
        try analysis(map: map, grid: grid, top: 1, coefficients: &back, scratch: &scratch)
        for (x, y) in zip(back, coefficients) {
            XCTAssertEqual(x.re, y.re, accuracy: 1e-12)
            XCTAssertEqual(x.im, y.im, accuracy: 1e-12)
        }
    }

    func testFourThreadsReplayTheFixtures() throws {
        let rows = try loadRows()
        let tally = Tally()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            do {
                tally.add(try replayAll(rows))
            } catch {
                tally.fail("\(error)")
            }
        }
        let (total, failures) = tally.snapshot
        XCTAssertEqual(failures, [])
        XCTAssertEqual(total, 4 * rows.count)
    }
}
