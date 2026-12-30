import CRiceMathMachdesign

/// The functions of machine design. All units are SI. The functions are in extensions of this type.
public enum Machdesign {
    /// Plain spring end.
    public static let endPlain: Int32 = 0
    /// Plain and ground spring end.
    public static let endPlainGround: Int32 = 1
    /// Squared spring end.
    public static let endSquared: Int32 = 2
    /// Squared and ground spring end.
    public static let endSquaredGround: Int32 = 3
    /// Both spring ends held.
    public static let holdBothHeld: Int32 = 0
    /// One spring end free.
    public static let holdOneFree: Int32 = 1
    /// Ball bearing.
    public static let bearingBall: Int32 = 0
    /// Roller bearing.
    public static let bearingRoller: Int32 = 1
}

/// The kind of an error. The raw value is the status code of the C library.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case nullPointer = 1
    case internalError = 2
    case badUtf8 = 3
    case badArgument = 4
    case lengthMismatch = 5
    case outOfRange = 10
    case notFinite = 11
    case badSetting = 12
    case badStdDev = 20
    case badCorrelation = 21
    case unavailable = 22
    case configUnknownKey = 30
    case configUnknownSet = 31
    case configBadNumber = 32
    case configOutOfRange = 33
    case configNegativeStdDev = 34
    case configBadSyntax = 35
    case configTooDeep = 36
    case configDuplicateKey = 37
    case configDuplicateSection = 38
    case configNotSupported = 39
    case unknown = 99
}

/// The error that a function throws.
public struct MachdesignError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library.
    public let status: Int32
    /// The name of the argument, or nil.
    public let argument: String?
    /// The reason, or nil.
    public let reason: String?
    /// The line of a config text error (0 when none).
    public let line: Int
    /// The first byte of the fault of a config text error.
    public let start: Int
    /// The byte after the fault of a config text error.
    public let end: Int

    init(status: Int32, argument: String? = nil, reason: String? = nil,
         position: (line: Int, start: Int, end: Int) = (0, 0, 0)) {
        self.kind = ErrorKind(rawValue: status) ?? .unknown
        self.status = status
        self.argument = argument
        self.reason = reason
        self.line = position.line
        self.start = position.start
        self.end = position.end
    }

    public var description: String {
        var text = "\(kind)"
        if let argument { text += " \(argument)" }
        if let reason { text += ": \(reason)" }
        return text
    }
}

/// A number with a standard deviation. A standard deviation of 0 is an exact number.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// The kind of a warning of an uncertain result.
public enum WarningKind: Int32, Sendable {
    case nearLimit = 1
    case outsideCalibration = 2
}

/// A warning of an uncertain result: its kind and the name of the input that caused it.
public struct Warning: Sendable, Equatable {
    public let kind: WarningKind
    public let input: String?
}

/// An uncertain result: a value, a standard deviation and a note (the warning, or nil).
public struct Uncertain: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let warning: Warning?
}

/// An uncertain result with the derivative for each input.
public struct Propagated: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let warning: Warning?
    public let gradient: [Double]
}

/// The result of a call for a whole column. A bad element does not throw: it is named here.
public struct BatchResult: Sendable, Equatable {
    /// One result for each element (the value of a bad element is not defined).
    public let values: [Double]
    /// The index of the first bad element, or nil when all are good.
    public let firstBadIndex: Int?
    /// The kind of the error of the first bad element, or nil.
    public let firstBadKind: ErrorKind?
}

/// A layer of a clamped joint: thickness in m and modulus in Pa.
public struct Layer: Sendable, Equatable {
    public var thicknessM: Double
    public var modulusPa: Double

    public init(thicknessM: Double, modulusPa: Double) {
        self.thicknessM = thicknessM
        self.modulusPa = modulusPa
    }
}

/// A fillet weld: end points in m and the leg in m.
public struct Weld: Sendable, Equatable {
    public var x1M: Double
    public var y1M: Double
    public var x2M: Double
    public var y2M: Double
    public var legM: Double

    public init(x1M: Double, y1M: Double, x2M: Double, y2M: Double, legM: Double) {
        self.x1M = x1M
        self.y1M = y1M
        self.x2M = x2M
        self.y2M = y2M
        self.legM = legM
    }
}

/// The description of one setting.
public struct SettingInfo: Sendable, Equatable {
    public let key: String
    public let unit: String
    public let citation: String
    public let locator: String
    public let text: String
    public let isExact: Bool
}

func staticText(_ pointer: UnsafePointer<UInt8>?, _ count: Int) -> String? {
    guard let pointer else { return nil }
    return String(decoding: UnsafeBufferPointer(start: pointer, count: count), as: UTF8.self)
}

func makeError(_ status: Int32, _ detail: rm_machdesign_detail) -> MachdesignError {
    MachdesignError(
        status: status,
        argument: staticText(detail.argument, detail.argument_len),
        reason: staticText(detail.reason, detail.reason_len),
        position: (Int(detail.line), Int(detail.start), Int(detail.end)))
}

func check(_ status: Int32, _ detail: rm_machdesign_detail) throws {
    if status != 0 { throw makeError(status, detail) }
}

func makeWarning(_ kind: Int32, _ input: UnsafePointer<UInt8>?, _ count: Int) -> Warning? {
    guard let known = WarningKind(rawValue: kind) else { return nil }
    return Warning(kind: known, input: staticText(input, count))
}

func makeUncertain(_ raw: rm_machdesign_uncertain) -> Uncertain {
    Uncertain(
        value: raw.value, stdDev: raw.std_dev,
        warning: makeWarning(raw.warning_kind, raw.warning_input, raw.warning_input_len))
}

func withText<R>(_ text: String, _ body: (UnsafePointer<UInt8>, Int) -> R) -> R {
    var bytes = Array(text.utf8)
    let count = bytes.count
    bytes.append(0)
    return bytes.withUnsafeBufferPointer { body($0.baseAddress!, count) }
}

func withArray<R>(_ values: [Double], _ body: (UnsafePointer<Double>, Int) -> R) -> R {
    let padded = values.isEmpty ? [0.0] : values
    return padded.withUnsafeBufferPointer { body($0.baseAddress!, values.count) }
}

func withOptional<R>(_ value: Double?, _ body: (UnsafePointer<Double>?) -> R) -> R {
    guard var value else { return body(nil) }
    return withUnsafePointer(to: &value) { body($0) }
}

func withOptionalArray<R>(_ values: [Double]?, _ body: (UnsafePointer<Double>?) -> R) -> R {
    guard let values else { return body(nil) }
    return values.withUnsafeBufferPointer { body($0.baseAddress) }
}

func withSettings<R>(_ settings: Settings, _ body: (UnsafePointer<UInt8>) -> R) -> R {
    settings.storage.withUnsafeBytes { body($0.baseAddress!.assumingMemoryBound(to: UInt8.self)) }
}

func withLayers<R>(
    _ layers: [Layer], _ body: (UnsafePointer<Double>, UnsafePointer<Double>, Int) -> R
) -> R {
    withArray(layers.map(\.thicknessM)) { thickness, count in
        withArray(layers.map(\.modulusPa)) { modulus, _ in body(thickness, modulus, count) }
    }
}

func withWelds<R>(_ welds: [Weld], _ body: (UnsafePointer<rm_machdesign_weld>, Int) -> R) -> R {
    var raw = welds.map {
        rm_machdesign_weld(x1_m: $0.x1M, y1_m: $0.y1M, x2_m: $0.x2M, y2_m: $0.y2M, leg_m: $0.legM)
    }
    if raw.isEmpty { raw.append(rm_machdesign_weld()) }
    return raw.withUnsafeBufferPointer { body($0.baseAddress!, welds.count) }
}

func uncertainInputs(_ inputs: [Measured], expected: Int) throws -> [Measured] {
    guard inputs.count == expected else {
        throw MachdesignError(
            status: ErrorKind.lengthMismatch.rawValue, argument: "inputs",
            reason: "the function takes \(expected) inputs")
    }
    return inputs
}

func correlationMatrix(_ correlation: [[Double]]?, count: Int) throws -> [Double]? {
    guard let correlation else { return nil }
    guard correlation.count == count, correlation.allSatisfy({ $0.count == count }) else {
        throw MachdesignError(
            status: ErrorKind.badCorrelation.rawValue, argument: "correlation",
            reason: "the matrix must be \(count) by \(count)")
    }
    return correlation.flatMap { $0 }
}

func batchLength(_ columns: [[Double]]) throws -> Int {
    let length = columns.first?.count ?? 0
    guard columns.allSatisfy({ $0.count == length }) else {
        throw MachdesignError(
            status: ErrorKind.lengthMismatch.rawValue, argument: "columns",
            reason: "the columns have different lengths")
    }
    return length
}

func batchResult(
    _ status: Int32, _ detail: rm_machdesign_detail, _ values: [Double], _ bad: (Int, Int32)
) throws -> BatchResult {
    if bad.1 != 0 {
        return BatchResult(
            values: values, firstBadIndex: bad.0,
            firstBadKind: ErrorKind(rawValue: bad.1) ?? .unknown)
    }
    try check(status, detail)
    return BatchResult(values: values, firstBadIndex: nil, firstBadKind: nil)
}

/// A block of settings: the constants that a paper measured or a designer chose, with their
/// standard deviations. A new value has the defaults.
public struct Settings: Sendable {
    var storage: [UInt64]

    /// Make the default settings.
    public init() throws {
        var detail = rm_machdesign_detail()
        let size = rm_machdesign_settings_size()
        guard rm_machdesign_settings_align() <= MemoryLayout<UInt64>.alignment else {
            throw MachdesignError(
                status: ErrorKind.badArgument.rawValue, argument: "settings",
                reason: "the alignment of the settings block is too large")
        }
        storage = [UInt64](repeating: 0, count: (size + 7) / 8)
        let status = storage.withUnsafeMutableBytes {
            rm_machdesign_settings_default(
                $0.baseAddress!.assumingMemoryBound(to: UInt8.self), &detail)
        }
        try check(status, detail)
    }

    /// Read a setting by key: `name`, `field.coefficient`, or the same with `_sd`.
    public func get(_ key: String) throws -> Measured {
        var detail = rm_machdesign_detail()
        var out = rm_machdesign_measured()
        let status = withSettings(self) { block in
            withText(key) { rm_machdesign_settings_get(block, $0, $1, &out, &detail) }
        }
        try check(status, detail)
        return Measured(out.value, stdDev: out.std_dev)
    }

    /// Set a setting to a value with a standard deviation.
    public mutating func set(_ key: String, value: Double, stdDev: Double = 0) throws {
        var detail = rm_machdesign_detail()
        let status = storage.withUnsafeMutableBytes { raw in
            withText(key) {
                rm_machdesign_settings_set(
                    raw.baseAddress!.assumingMemoryBound(to: UInt8.self),
                    $0, $1, value, stdDev, &detail)
            }
        }
        try check(status, detail)
    }

    /// Set a setting to the exact fraction `numerator / denominator`.
    public mutating func setFraction(_ key: String, numerator: Int64, denominator: Int64) throws {
        var detail = rm_machdesign_detail()
        let status = storage.withUnsafeMutableBytes { raw in
            withText(key) {
                rm_machdesign_settings_set_fraction(
                    raw.baseAddress!.assumingMemoryBound(to: UInt8.self),
                    $0, $1, numerator, denominator, &detail)
            }
        }
        try check(status, detail)
    }

    /// Select a named set for a set field.
    public mutating func setNamed(_ key: String, set: String) throws {
        var detail = rm_machdesign_detail()
        let status = storage.withUnsafeMutableBytes { raw in
            withText(key) { keyPointer, keyCount in
                withText(set) {
                    rm_machdesign_settings_set_named(
                        raw.baseAddress!.assumingMemoryBound(to: UInt8.self),
                        keyPointer, keyCount, $0, $1, &detail)
                }
            }
        }
        try check(status, detail)
    }

    /// Apply the section `machdesign` of a YAML text. It returns the number of lines applied.
    @discardableResult
    public mutating func applyYaml(_ text: String) throws -> Int {
        var detail = rm_machdesign_detail()
        var applied = 0
        let status = storage.withUnsafeMutableBytes { raw in
            withText(text) {
                rm_machdesign_settings_apply_yaml(
                    raw.baseAddress!.assumingMemoryBound(to: UInt8.self),
                    $0, $1, &applied, &detail)
            }
        }
        try check(status, detail)
        return applied
    }

    /// Apply the text of a `.env` file. It returns the number of lines applied.
    @discardableResult
    public mutating func applyEnvText(_ text: String) throws -> Int {
        var detail = rm_machdesign_detail()
        var applied = 0
        let status = storage.withUnsafeMutableBytes { raw in
            withText(text) {
                rm_machdesign_settings_apply_env_text(
                    raw.baseAddress!.assumingMemoryBound(to: UInt8.self),
                    $0, $1, &applied, &detail)
            }
        }
        try check(status, detail)
        return applied
    }

    /// Apply one environment variable. It returns false when the name is not for this library.
    @discardableResult
    public mutating func applyEnvVar(name: String, value: String) throws -> Bool {
        var detail = rm_machdesign_detail()
        var used: Int32 = 0
        let status = storage.withUnsafeMutableBytes { raw in
            withText(name) { namePointer, nameCount in
                withText(value) {
                    rm_machdesign_settings_apply_env_var(
                        raw.baseAddress!.assumingMemoryBound(to: UInt8.self),
                        namePointer, nameCount, $0, $1, &used, &detail)
                }
            }
        }
        try check(status, detail)
        return used != 0
    }

    /// Write the settings as config text.
    public func yaml() throws -> String {
        var capacity = 65536
        while true {
            var detail = rm_machdesign_detail()
            var needed = 0
            var buffer = [UInt8](repeating: 0, count: capacity)
            let status = withSettings(self) { block in
                rm_machdesign_settings_yaml(block, &buffer, capacity, &needed, &detail)
            }
            if needed > capacity {
                capacity = needed
                continue
            }
            try check(status, detail)
            return String(decoding: buffer.prefix(needed), as: UTF8.self)
        }
    }

    /// A number (FNV-1a, 64 bit) that is the same for the same settings.
    public func fingerprint() throws -> UInt64 {
        var detail = rm_machdesign_detail()
        var out: UInt64 = 0
        let status = withSettings(self) { rm_machdesign_settings_fingerprint($0, &out, &detail) }
        try check(status, detail)
        return out
    }

    /// Check that all settings are finite and in range.
    public func validate() throws {
        var detail = rm_machdesign_detail()
        let status = withSettings(self) { rm_machdesign_settings_validate($0, &detail) }
        try check(status, detail)
    }

    /// Describe each setting with its unit, citation and text.
    public static func describe() throws -> [SettingInfo] {
        var list: [SettingInfo] = []
        for index in 0..<rm_machdesign_settings_info_count() {
            var detail = rm_machdesign_detail()
            var raw = rm_machdesign_setting_info()
            try check(rm_machdesign_settings_info(index, &raw, &detail), detail)
            list.append(
                SettingInfo(
                    key: staticText(raw.key, raw.key_len) ?? "",
                    unit: staticText(raw.unit, raw.unit_len) ?? "",
                    citation: staticText(raw.citation, raw.citation_len) ?? "",
                    locator: staticText(raw.locator, raw.locator_len) ?? "",
                    text: staticText(raw.text, raw.text_len) ?? "",
                    isExact: raw.exact != 0))
        }
        return list
    }
}
