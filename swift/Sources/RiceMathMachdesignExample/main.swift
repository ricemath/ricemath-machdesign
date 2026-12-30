import RiceMathMachdesign

do {
    print(try Machdesign.boltTorque(k: 0.2, d: 0.01, force: 10000.0))
    let u = try Machdesign.boltTorqueU(
        k: Measured(0.2, stdDev: 0.02), d: Measured(0.01), force: Measured(10000.0, stdDev: 100.0))
    print(u.value, u.stdDev > 0, u.warning == nil)
    do {
        _ = try Machdesign.boltTorque(k: 0.2, d: 0.01, force: -1.0)
    } catch let error as MachdesignError {
        print(error.kind, error.argument ?? "none")
    }
    print(try Settings().get("constants.speed_of_light").value)
} catch {
    print("failed: \(error)")
}
