import XCTest

/// Each call of the C header has a call in the wrapper, or a line with its reason in
/// swift/not-in-this-package.tsv.
final class CoverageTests: XCTestCase {
    /// The names that have neither a call in the wrapper source nor a line in the list.
    static func missing(names: [String], wrapper: String, listed: Set<String>) -> [String] {
        names.filter { !wrapper.contains("rm_machdesign_\($0)(") && !listed.contains($0) }
    }

    static func listedNames() throws -> [String: String] {
        var found: [String: String] = [:]
        for line in try Repo.text("swift/not-in-this-package.tsv").split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line needs a function, a tab and a reason: \(line)")
            if parts.count == 2 { found[parts[0]] = parts[1] }
        }
        return found
    }

    func testEveryHeaderFunctionIsWrappedOrListed() throws {
        let names = try Repo.headerNames()
        XCTAssertFalse(names.isEmpty, "no function name found in the C header")
        let listed = try Self.listedNames()
        let missing = Self.missing(
            names: names, wrapper: try Repo.wrapperSource(), listed: Set(listed.keys))
        XCTAssertEqual(missing, [], "no Swift call and no line in not-in-this-package.tsv")
        for (name, reason) in listed {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names no function: \(name)")
            XCTAssertFalse(reason.isEmpty, "no reason for \(name)")
        }
    }

    func testUncertainFormsComeInPairs() throws {
        let names = Set(try Repo.headerNames())
        XCTAssertFalse(names.isEmpty)
        for name in names where name.hasSuffix("_u") {
            XCTAssertTrue(names.contains(String(name.dropLast(2))), "_u without a plain call: \(name)")
            XCTAssertTrue(names.contains(String(name.dropLast(2)) + "_propagate"), "no _propagate: \(name)")
        }
    }

    func testAFunctionWithNoCallAndNoLineIsNamed() {
        let wrapper = "rm_machdesign_known(1)"
        let found = Self.missing(
            names: ["known", "unknown_function"], wrapper: wrapper, listed: [])
        XCTAssertEqual(found, ["unknown_function"])
        XCTAssertEqual(
            Self.missing(names: ["unknown_function"], wrapper: wrapper, listed: ["unknown_function"]),
            [])
    }
}
