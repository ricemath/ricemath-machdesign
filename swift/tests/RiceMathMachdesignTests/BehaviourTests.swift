import Foundation
import RiceMathMachdesign
import XCTest

/// Errors, uncertain forms, batch calls, settings and four threads.
final class BehaviourTests: XCTestCase {
    func testPlainCallAndFloatForm() throws {
        XCTAssertEqual(try Machdesign.boltTorque(k: 0.2, d: 0.01, force: 10000.0), 20.0, accuracy: 1e-12)
        let single: Float = try Machdesign.boltTorque(k: 0.2 as Float, d: 0.01 as Float, force: 10000 as Float)
        XCTAssertEqual(single, 20.0, accuracy: 1e-3)
    }

    func testOutOfRangeNamesTheArgument() {
        XCTAssertThrowsError(try Machdesign.boltTorque(k: 0.2, d: 0.01, force: -1.0)) { error in
            let failure = error as? MachdesignError
            XCTAssertEqual(failure?.kind, .outOfRange)
            XCTAssertEqual(failure?.argument, "force")
            XCTAssertTrue(failure?.description.contains("force") ?? false)
        }
    }

    func testNotFiniteIsAnError() {
        XCTAssertThrowsError(try Machdesign.boltTorque(k: 0.2, d: 0.01, force: .nan)) { error in
            XCTAssertEqual((error as? MachdesignError)?.kind, .notFinite)
        }
    }

    func testUncertainFormWithNoSpread() throws {
        let plain = try Machdesign.boltTorque(k: 0.2, d: 0.01, force: 10000.0)
        let exact = try Machdesign.boltTorqueU(k: Measured(0.2), d: Measured(0.01), force: Measured(10000.0))
        XCTAssertEqual(exact.value, plain, accuracy: 1e-12)
        XCTAssertEqual(exact.stdDev, 0.0)
        XCTAssertNil(exact.warning)
        let spread = try Machdesign.boltTorqueU(
            k: Measured(0.2, stdDev: 0.02), d: Measured(0.01), force: Measured(10000.0, stdDev: 100.0))
        XCTAssertGreaterThan(spread.stdDev, 0)
    }

    func testPropagateGivesAGradientAndChecksTheInputs() throws {
        let inputs = [Measured(0.2, stdDev: 0.02), Measured(0.01), Measured(10000.0, stdDev: 100.0)]
        let result = try Machdesign.boltTorquePropagate(inputs)
        XCTAssertEqual(result.gradient.count, 3)
        XCTAssertEqual(result.gradient[0], 0.01 * 10000.0, accuracy: 1e-9)
        XCTAssertThrowsError(try Machdesign.boltTorquePropagate([Measured(1)])) { error in
            XCTAssertEqual((error as? MachdesignError)?.kind, .lengthMismatch)
        }
        XCTAssertThrowsError(try Machdesign.boltTorquePropagate(inputs, correlation: [[1.0]])) { error in
            XCTAssertEqual((error as? MachdesignError)?.kind, .badCorrelation)
        }
        let identity = [[1.0, 0, 0], [0, 1.0, 0], [0, 0, 1.0]]
        let same = try Machdesign.boltTorquePropagate(inputs, correlation: identity)
        XCTAssertEqual(same.stdDev, result.stdDev, accuracy: 1e-12)
    }

    func testBatchNamesTheFirstBadElement() throws {
        let good = try Machdesign.boltTorqueBatch(k: [0.2, 0.3], d: [0.01, 0.02], force: [1.0, 2.0])
        XCTAssertEqual(good.values.count, 2)
        XCTAssertNil(good.firstBadIndex)
        let bad = try Machdesign.boltTorqueBatch(k: [0.2, 0.3], d: [0.01, 0.02], force: [1.0, -2.0])
        XCTAssertEqual(bad.firstBadIndex, 1)
        XCTAssertEqual(bad.firstBadKind, .outOfRange)
        XCTAssertThrowsError(try Machdesign.boltTorqueBatch(k: [0.2], d: [0.01, 0.02], force: [1.0])) {
            XCTAssertEqual(($0 as? MachdesignError)?.kind, .lengthMismatch)
        }
        XCTAssertEqual(try Machdesign.boltTorqueBatch(k: [], d: [], force: []).values, [])
    }

    func testSettings() throws {
        var settings = try Settings()
        try settings.validate()
        let list = try Settings.describe()
        XCTAssertFalse(list.isEmpty)
        XCTAssertEqual(try settings.get("constants.speed_of_light").value, 299_792_458.0)
        let before = try settings.fingerprint()
        XCTAssertEqual(try Settings().fingerprint(), before)
        XCTAssertFalse(try settings.yaml().isEmpty)
        XCTAssertThrowsError(try settings.get("no.such.key")) { error in
            XCTAssertNotNil(error as? MachdesignError)
        }
        let unchanged = try settings.fingerprint()
        XCTAssertEqual(unchanged, before, "settings stay as they were after an error")
        var text = try settings.yaml()
        let applied = try settings.applyYaml(text)
        XCTAssertGreaterThanOrEqual(applied, 0)
        text.removeAll()
    }

    func testFourThreadsGiveTheSameResults() {
        let results = Locked([Double]())
        let done = DispatchGroup()
        for _ in 0..<4 {
            done.enter()
            Thread.detachNewThread {
                var sum = 0.0
                for step in 1...2000 {
                    sum += (try? Machdesign.boltTorque(k: 0.2, d: 0.01, force: Double(step))) ?? .nan
                }
                _ = try? Settings().fingerprint()
                results.append(sum)
                done.leave()
            }
        }
        done.wait()
        let sums = results.values
        XCTAssertEqual(sums.count, 4)
        XCTAssertEqual(Set(sums).count, 1, "four threads gave different sums: \(sums)")
        XCTAssertFalse(sums[0].isNaN)
    }
}

/// A list that four threads can write.
final class Locked: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [Double]

    init(_ items: [Double]) { self.items = items }

    func append(_ item: Double) {
        lock.lock()
        defer { lock.unlock() }
        items.append(item)
    }

    var values: [Double] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}
