import Foundation

/// Small helpers of the tests. A missing file is a failure of the test, never a skip.
enum Repo {
    /// The root folder of the repository, found from the place of this file.
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static func text(_ relative: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(relative), encoding: .utf8)
    }

    /// The names of the calls in the C header, without the prefix. Empty when none is found.
    static func headerNames() throws -> [String] {
        let prefix = "int32_t rm_machdesign_"
        return try text("capi/include/ricemath_machdesign.h").split(separator: "\n").compactMap {
            guard $0.hasPrefix(prefix), let end = $0.firstIndex(of: "(") else { return nil }
            return String($0[$0.index($0.startIndex, offsetBy: prefix.count)..<end])
        }
    }

    /// All the Swift source text of the wrapper.
    static func wrapperSource() throws -> String {
        let folder = root.appendingPathComponent("swift/Sources/RiceMathMachdesign")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.sorted().map {
            try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8)
        }.joined(separator: "\n")
    }
}
