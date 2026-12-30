import Foundation
import XCTest

/// Replay of the reference data of tests/data/*.tsv (the files that the Java tests read). Each row
/// whose name is a function with only number arguments is called and compared with the reference
/// at the tolerance of the Java test: 1e-9 of the value (or 1e-9 times 1e-12 for a value near 0).
/// A `Float` form has about 7 digits, and a function with a difference of two close numbers
/// magnifies the rounding of the inputs. So the `Float` form is compared with the `Double` form
/// for the inputs after they are rounded to `Float`, at 1e-6 of the value.
final class ReplayTests: XCTestCase {
    static let doubleTolerance = 1e-9
    static let floatTolerance = 1e-6

    func close(_ got: Double, _ want: Double, tolerance: Double) -> Bool {
        abs(got - want) <= tolerance * max(abs(want), 1e-12)
    }

    func testReplayOfReferenceData() throws {
        let folder = Repo.root.appendingPathComponent("tests/data")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".tsv") }.sorted()
        XCTAssertFalse(files.isEmpty, "no reference file in tests/data")
        var rows = 0
        var floatRows = 0
        var withData = Set<String>()
        for file in files {
            let text = try String(contentsOf: folder.appendingPathComponent(file), encoding: .utf8)
            for line in text.split(separator: "\n") where !line.hasPrefix("#") {
                let fields = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                guard fields.count >= 3 else { continue }
                let name = fields[0].replacingOccurrences(
                    of: "\\d+$", with: "", options: .regularExpression)
                let inputs = fields[1].split(separator: ",").compactMap { Double($0) }
                guard let entry = replayTable[name], entry.count == inputs.count else { continue }
                let want = fields[2].split(separator: ",").compactMap { Double($0) }
                let got = try entry.double(inputs)
                XCTAssertGreaterThanOrEqual(got.count, want.count, "\(fields[0]): too few outputs")
                for (index, expected) in want.enumerated() where index < got.count {
                    XCTAssertTrue(
                        close(got[index], expected, tolerance: Self.doubleTolerance),
                        "\(fields[0])[\(index)]: \(got[index]) vs \(expected)")
                }
                rows += 1
                withData.insert(name)
                if let float = entry.float {
                    let single = try float(inputs)
                    let rounded = try entry.double(inputs.map { Double(Float($0)) })
                    for (index, expected) in rounded.enumerated() where index < single.count {
                        XCTAssertTrue(
                            close(single[index], expected, tolerance: Self.floatTolerance),
                            "\(fields[0]) as Float [\(index)]: \(single[index]) vs \(expected)")
                    }
                    floatRows += 1
                }
            }
        }
        XCTAssertGreaterThan(rows, 0, "no reference row matched a function")
        print("replay: \(rows) reference rows, \(floatRows) of them also as Float")
        try reportFunctionsWithoutData(withData)
    }

    /// Name each function that has no replay data, with the reason. It is not a failure.
    func reportFunctionsWithoutData(_ withData: Set<String>) throws {
        for name in try Repo.headerNames().sorted()
        where !name.hasPrefix("settings_") && !name.hasSuffix("_u") && !name.hasSuffix("_propagate")
            && !withData.contains(name) {
            let reason = replayTable[name] == nil
                ? "the inputs are not plain numbers (list, text, settings or enum)"
                : "no row in tests/data"
            print("no replay data: \(name): \(reason)")
        }
    }
}
