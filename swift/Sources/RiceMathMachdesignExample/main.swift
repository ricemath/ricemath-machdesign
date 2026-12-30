import RiceMathMachdesign

do {
    print(try Machdesign.boltTorque(k: 0.2, dM: 0.01, forceN: 10000.0))
    let u = try Machdesign.boltTorqueU(
        k: Measured(0.2, stdDev: 0.02), dM: Measured(0.01), forceN: Measured(10000.0, stdDev: 100.0))
    print(u.value, u.stdDev > 0, u.warning == nil)
    do {
        _ = try Machdesign.boltTorque(k: 0.2, dM: 0.01, forceN: -1.0)
    } catch let error as MachdesignError {
        print(error.kind, error.argument ?? "none")
    }
    print(try Settings().get("constants.speed_of_light").value)
} catch {
    print("failed: \(error)")
}
