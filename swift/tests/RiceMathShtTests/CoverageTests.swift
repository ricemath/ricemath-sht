import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    func testEachHeaderFunctionHasAWrapperOrAReason() throws {
        let header = try Repo.text("capi/include/ricemath_sht.h")
        let names = header.matches(of: /int32_t (rm_sht_\w+)\(/).map { String($0.1) }
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        var wrappers = ""
        let folder = Repo.root.appendingPathComponent("swift/Sources/RiceMathSht")
        for file in try FileManager.default.contentsOfDirectory(atPath: folder.path)
        where file.hasSuffix(".swift") {
            wrappers += try Repo.text("swift/Sources/RiceMathSht/" + file)
        }
        var reasons: [String: String] = [:]
        for line in try Repo.text("swift/not-in-this-package.tsv").split(separator: "\n")
        where !line.hasPrefix("#") {
            let f = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(f.count, 2, "a line of not-in-this-package.tsv needs a reason: \(line)")
            if f.count == 2 { reasons[f[0]] = f[1] }
        }
        for name in names where !wrappers.contains(" \(name)(") && reasons[name] == nil {
            XCTFail("\(name) has no call in the wrapper and no line in not-in-this-package.tsv")
        }
    }
}
