import Foundation
import RiceMathSht

/// Paths of the repository, found from the place of this file.
enum Repo {
    static let root: URL = {
        var url = URL(fileURLWithPath: #filePath)
        for _ in 0..<4 {
            url.deleteLastPathComponent()
        }
        return url
    }()

    static func text(_ relative: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(relative), encoding: .utf8)
    }
}

/// One row of tests/fixtures/values.tsv.
struct Row: Sendable {
    let function: String
    let args: [String]
    let want: [Double]
    let scale: Double
}

struct ReplayFailure: Error, CustomStringConvertible {
    let description: String
}

func numbers(_ text: String) -> [Double] {
    text.split(separator: ",").compactMap { Double($0) }
}

func loadRows() throws -> [Row] {
    var rows: [Row] = []
    for line in try Repo.text("tests/fixtures/values.tsv").split(separator: "\n") {
        if line.hasPrefix("#") || line.hasPrefix("function\t") {
            continue
        }
        let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        guard f.count == 5, f[2].isEmpty else {
            throw ReplayFailure(description: "fixture row \(line)")
        }
        let args = f[1].split(separator: ";", omittingEmptySubsequences: false).map(String.init)
        rows.append(Row(function: f[0], args: args, want: numbers(f[3]), scale: Double(f[4]) ?? 1.0))
    }
    return rows
}

func complexList(_ values: [Double]) -> [Complex<Double>] {
    stride(from: 0, to: values.count, by: 2).map { Complex(re: values[$0], im: values[$0 + 1]) }
}

func family(_ name: String) throws -> Grid.Family {
    switch name {
    case "gauss_legendre": return .gaussLegendre
    case "clenshaw_curtis": return .clenshawCurtis
    case "fejer": return .fejer
    case "driscoll_healy": return .driscollHealy
    default: throw ReplayFailure(description: "unknown family \(name)")
    }
}

func int(_ text: String) throws -> Int {
    guard let value = Int(text) else { throw ReplayFailure(description: "not an integer: \(text)") }
    return value
}

func real(_ text: String) throws -> Double {
    guard let value = Double(text) else { throw ReplayFailure(description: "not a number: \(text)") }
    return value
}

/// Evaluate one fixture row with the Double functions.
func evaluate(_ name: String, _ a: [String]) throws -> [Double] {
    switch name {
    case "gauss_legendre_rings":
        let n = try int(a[0])
        var c = [Double](repeating: 0, count: n)
        var w = [Double](repeating: 0, count: n)
        try gaussLegendreRings(cosines: &c, weights: &w)
        return c + w
    case "legendre_column":
        let m = try int(a[0])
        var out = [Double](repeating: 0, count: try int(a[1]) - m + 1)
        try legendreColumn(m: m, cosine: try real(a[2]), out: &out)
        return out
    case "legendre_value":
        var out = [0.0]
        try legendreValue(m: try int(a[0]), degree: try int(a[1]), x: try real(a[2]), out: &out)
        return out
    case "ring_weights":
        let n = try int(a[1])
        var c = [Double](repeating: 0, count: n)
        var w = [Double](repeating: 0, count: n)
        let grid = Grid(family: try family(a[0]), count: n, longitudes: 0)
        try ringWeights(rings: grid, cosines: &c, weights: &w)
        return w
    case "synthesis_at":
        var out = [0.0]
        try synthesisAt(
            coefficients: complexList(numbers(a[3])), top: try int(a[0]),
            longitude: try real(a[1]), cosine: try real(a[2]), out: &out)
        return out
    case "wigner_d":
        let l = try int(a[0])
        var out = [Double](repeating: 0, count: (2 * l + 1) * (2 * l + 1))
        try wignerD(l: l, beta: try real(a[1]), out: &out)
        return out
    case "rotate":
        let top = try int(a[0])
        var coefficients = complexList(numbers(a[4]))
        var scratch = [Double](repeating: 0, count: (2 * top + 1) * (2 * top + 1) + 2 * (top + 1))
        try rotate(
            coefficients: &coefficients, top: top, alpha: try real(a[1]), beta: try real(a[2]),
            gamma: try real(a[3]), scratch: &scratch)
        return coefficients.flatMap { [$0.re, $0.im] }
    case "power_spectrum":
        let top = try int(a[0])
        var out = [Double](repeating: 0, count: top + 1)
        try powerSpectrum(coefficients: complexList(numbers(a[1])), top: top, out: &out)
        return out
    case "spin_value":
        var out = [0.0]
        try spinValue(
            spin: Int32(try int(a[0])), m: Int32(try int(a[1])), degree: try int(a[2]),
            theta: try real(a[3]), out: &out)
        return out
    case "equal_area_rings":
        let n = try int(a[0])
        var out = [Double](repeating: 0, count: 3 * (4 * n - 1))
        try equalAreaRings(nSide: n, out: &out)
        return out
    case "polar":
        var out = [PolarResult<Double>(amplitude: 0, amplitudeStdDev: 0, phase: 0, phaseStdDev: 0)]
        let variance = ComplexVariance(
            re: try real(a[2]), im: try real(a[3]), covariance: try real(a[4]))
        try polar(
            value: Complex(re: try real(a[0]), im: try real(a[1])), variance: variance, out: &out)
        return [out[0].amplitude, out[0].amplitudeStdDev, out[0].phase, out[0].phaseStdDev]
    default:
        throw ReplayFailure(description: "unknown fixture function \(name)")
    }
}

/// Replay every row at the tolerance of the Java replay test. Return the number of rows.
func replayAll(_ rows: [Row]) throws -> Int {
    for row in rows {
        let got = try evaluate(row.function, row.args)
        guard got.count == row.want.count else {
            throw ReplayFailure(description: "\(row.function) length \(got.count)")
        }
        let tolerance = row.function.hasPrefix("legendre_") ? 32768 * Double.ulpOfOne : 1e-12
        for (i, pair) in zip(got, row.want).enumerated()
        where abs(pair.0 - pair.1) > tolerance * max(1.0, row.scale) {
            throw ReplayFailure(
                description: "\(row.function) \(row.args) item \(i): \(pair.0) vs \(pair.1)")
        }
    }
    return rows.count
}
