<!-- user-page -->
# machdesign for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The Swift package `RiceMathMachdesign` calls a C library. It is for Swift 6 on Linux and has no other
dependency. The parts for iPhone and Mac are not in this release. All units are SI (m, kg, s, N, Pa, rad, K); an
argument in another unit has the unit in its name.

## Install

Build the C library from the source folder with cargo. Then use a path dependency on the `swift/` folder.

```
cargo build --release -p ricemath-machdesign-capi
```

In the `Package.swift` of your program:

```
dependencies: [.package(path: "path/to/ricemath-machdesign/swift")],
targets: [.executableTarget(name: "Program", dependencies: [
    .product(name: "RiceMathMachdesign", package: "swift")])]
```

Build your program with the folder of the C library, and run it with the same folder in the library path:

```
swift build -Xlinker -L -Xlinker path/to/target/release -Xlinker -rpath -Xlinker path/to/target/release
```

## A first call

The torque of a bolt for a nut factor of 0.2, a diameter of 0.01 m and a force of 10000 N.

```swift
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
```

```text
20.0
20.0 true true
outOfRange force
299792458.0
```

## How to read an error

A bad argument throws `MachdesignError`. `kind` is a value of `ErrorKind`, for example `.outOfRange` or `.notFinite`.
`argument` is the name of the argument, and `reason` tells why. A config text error has a kind that starts with
`config` and gives `line`, `start` and `end` of the fault. The settings stay as they were after an error.

## How to read a result with a standard deviation

Use the function with the suffix `U` and give each argument as `Measured(value, stdDev:)`. An exact number has a
standard deviation of 0. The result has `value`, `stdDev` and `warning` (`nil` when there is none). The note
`warning` has a `kind` (`.nearLimit` or `.outsideCalibration`) and the name of the input that caused it. With the
suffix `Propagate`, give the arguments as an array and a correlation matrix (or `nil` for no correlation); the
result also has the `gradient`, the derivative for each argument.

## Settings

A function that uses a constant of a paper has a form with a first argument `settings` of type `Settings`.

- `try Settings()` has the defaults. `applyYaml(text)` reads the section `machdesign` of a YAML text.
  `applyEnvText(text)` reads `.env` text, and `applyEnvVar(name:value:)` reads one variable.
- `get(key)`, `set(key, value:stdDev:)`, `setFraction(key, numerator:denominator:)` and `setNamed(key, set:)` read
  and change a setting.
- `yaml()` writes the settings as text, `Settings.describe()` lists each setting with its unit and citation, and
  `fingerprint()` gives a number for the settings.

## Calls for a whole column

A function with the suffix `Batch` takes one array for each argument. All arrays must have the same length. The
result is a `BatchResult` with `values`, the index of the first bad element (`firstBadIndex`, `nil` when all are
good) and its kind (`firstBadKind`). A bad element does not throw.

## Functions

Each function is a static function of `Machdesign`. A function with a `Float` form takes `Float` numbers and gives
a `Float` number (or the same result type, when the result has more than one number). Results with more than one
number are structs with one field for each number. Units are SI; the unit of an argument is in the list. An
argument of type `Double?` can be `nil`. The call `parisCyclesWithGeometry` is not in this release: it needs a
function pointer in C. The list of such calls is in `swift/not-in-this-package.tsv`.

<!-- functions:begin -->

| Function | Inputs | Result | Forms | What it does |
| --- | --- | --- | --- | --- |
| `stressTransform2d` | `sigmaX` (Pa), `sigmaY` (Pa), `tauXy` (Pa), `theta` (rad) | `sigmaX` (Pa), `sigmaY` (Pa), `tau` (Pa) | Double, Float | plane stress. Result types `Transform2D` and `MohrCircle2D`. |
| `mohrCircle2d` | `sigmaX` (Pa), `sigmaY` (Pa), `tauXy` (Pa) | `centre` (Pa), `radius` (Pa), `sigma1` (Pa), `sigma2` (Pa), `tauMax` (Pa), `thetaP` (rad) | Double, Float | plane stress. Result types `Transform2D` and `MohrCircle2D`. |
| `stressInvariants3d` | `sigmaXx` (Pa), `sigmaYy` (Pa), `sigmaZz` (Pa), `sigmaXy` (Pa), `sigmaYz` (Pa), `sigmaZx` (Pa) | `i1` (Pa), `i2` (Pa2), `i3` (Pa3) | Double, Float | from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small. |
| `principalStresses3d` | `sigmaXx` (Pa), `sigmaYy` (Pa), `sigmaZz` (Pa), `sigmaXy` (Pa), `sigmaYz` (Pa), `sigmaZx` (Pa) | `sigma1` (Pa), `sigma2` (Pa), `sigma3` (Pa) | Double, Float | from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small. |
| `octahedralShearStress` | `s1` (Pa), `s2` (Pa), `s3` (Pa) | `tau` (Pa) | Double, Float, U, Propagate |  |
| `vonMisesStress` | `sigmaXx` (Pa), `sigmaYy` (Pa), `sigmaZz` (Pa), `sigmaXy` (Pa), `sigmaYz` (Pa), `sigmaZx` (Pa) | `sigma` (Pa) | Double, Float, U, Propagate |  |
| `trescaStress` | `s1` (Pa), `s2` (Pa), `s3` (Pa) | `sigma` (Pa) | Double, Float, U, Propagate |  |
| `vonMisesSafetyFactor` | `sigmaXx` (Pa), `sigmaYy` (Pa), `sigmaZz` (Pa), `sigmaXy` (Pa), `sigmaYz` (Pa), `sigmaZx` (Pa), `sy` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `trescaSafetyFactor` | `s1` (Pa), `s2` (Pa), `s3` (Pa), `sy` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `maxNormalStressSafetyFactor` | `s1` (Pa), `s3` (Pa), `sut` (Pa), `suc` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `coulombMohrSafetyFactor` | `s1` (Pa), `s3` (Pa), `sut` (Pa), `suc` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `modifiedMohrSafetyFactor` | `s1` (Pa), `s3` (Pa), `sut` (Pa), `suc` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `enduranceLimitEstimate` | `sut` (Pa) | `sePrime` (Pa) | Double, Float |  |
| `enduranceLimitEstimate` | `settings`, `settings` (no unit), `sut` (Pa) | `sePrime` (Pa) | Double, Float |  |
| `sizeFactor` | `setKey` (no unit), `diameter` (m) | `kb` (no unit) | Double |  |
| `surfaceFactor` | `sut` (Pa), `a` (no unit), `b` (no unit) | `ka` (no unit) | Double, Float, U, Propagate |  |
| `marinEnduranceLimit` | `sePrime` (Pa), `surface` (nil for none, no unit), `size` (nil for none, no unit), `load` (nil for none, no unit), `temperature` (nil for none, no unit), `reliability` (nil for none, no unit), `miscellaneous` (nil for none, no unit) | `se` (Pa), `used` (no unit) | Double |  |
| `basquinStrength` | `cycles` (no unit), `sut` (Pa), `se` (Pa), `f` (no unit) | `strength` (Pa) | Double, Float, U, Propagate |  |
| `basquinCycles` | `saReversed` (Pa), `sut` (Pa), `se` (Pa), `f` (no unit) | `cycles` (no unit), `noFailure` (no unit) | Double, Float, U, Propagate |  |
| `modifiedGoodman` | `sa` (Pa), `sm` (Pa), `se` (Pa), `sut` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `soderberg` | `sa` (Pa), `sm` (Pa), `se` (Pa), `sy` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `gerber` | `sa` (Pa), `sm` (Pa), `se` (Pa), `sut` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `elliptic` | `sa` (Pa), `sm` (Pa), `se` (Pa), `sy` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `langerFirstCycle` | `sa` (Pa), `sm` (Pa), `sy` (Pa) | `safetyFactor` (no unit), `noLoad` (no unit) | Double, Float, U, Propagate |  |
| `palmgrenMinerDamage` | `applied` (no unit), `toFailure` (no unit) | `damage` (no unit) | Double |  |
| `hertzSphereContact` | `force` (N), `e1` (Pa), `nu1` (no unit), `d1` (nil for none, m), `e2` (Pa), `nu2` (no unit), `d2` (nil for none, m) | `a` (m), `pMax` (Pa), `approach` (m) | Double |  |
| `hertzCylinderContact` | `force` (N), `e1` (Pa), `nu1` (no unit), `d1` (nil for none, m), `e2` (Pa), `nu2` (no unit), `d2` (nil for none, m), `length` (m) | `b` (m), `pMax` (Pa) | Double |  |
| `boltStiffness` | `ad` (m2), `at` (m2), `e` (Pa), `lT` (m), `lD` (m) | `kb` (N/m) | Double, Float, U, Propagate |  |
| `clampedMemberStiffness` | `d` (m), `dW` (m), `layers` (no unit) | `km` (N/m) | Double |  |
| `clampedMemberStiffness` | `settings`, `settings` (no unit), `d` (m), `dW` (m), `layers` (no unit) | `km` (N/m) | Double |  |
| `boltedJoint` | `kb` (N/m), `km` (N/m), `fi` (N), `p` (N), `at` (m2), `sp` (Pa), `nBolts` (no unit) | `c` (no unit), `separationFactor` (no unit), `boltStress` (Pa), `proofFactor` (no unit), `loadFactor` (no unit) | Double, Float |  |
| `boltTorque` | `k` (no unit), `d` (m), `force` (N) | `torque` (N m) | Double, Float, U, Propagate |  |
| `helicalSpringDirectShearFactor` | `c` (no unit) | `ks` (no unit) | Double, Float, U, Propagate |  |
| `helicalSpringStress` | `force` (N), `dMean` (m), `d` (m) | `tau` (Pa) | Double, Float, U, Propagate |  |
| `helicalSpringStressK` | `force` (N), `dMean` (m), `d` (m), `k` (no unit) | `tau` (Pa) | Double, Float, U, Propagate |  |
| `helicalSpringRate` | `g` (Pa), `d` (m), `dMean` (m), `na` (no unit) | `rate` (N/m) | Double, Float, U, Propagate |  |
| `helicalSpringActiveCoils` | `endType` (no unit), `nt` (no unit) | `na` (no unit) | Double, Float |  |
| `helicalSpringSolidLength` | `endType` (no unit), `d` (m), `nt` (no unit) | `length` (m) | Double, Float |  |
| `helicalSpringSurgeFrequency` | `hold` (no unit), `g` (Pa), `d` (m), `dMean` (m), `na` (no unit), `rho` (kg/m3) | `frequency` (Hz) | Double, Float |  |
| `shaftDiameterDeGoodman` | `ma` (N m), `mm` (N m), `ta` (N m), `tm` (N m), `se` (Pa), `sut` (Pa), `kf` (no unit), `kfs` (no unit), `n` (no unit) | `diameter` (m) | Double, Float, U, Propagate |  |
| `shaftDiameterDeElliptic` | `ma` (N m), `mm` (N m), `ta` (N m), `tm` (N m), `se` (Pa), `sy` (Pa), `kf` (no unit), `kfs` (no unit), `n` (no unit) | `diameter` (m) | Double, Float, U, Propagate |  |
| `shaftSafetyFactorDeGoodman` | `d` (m), `ma` (N m), `mm` (N m), `ta` (N m), `tm` (N m), `se` (Pa), `sut` (Pa), `kf` (no unit), `kfs` (no unit) | `safetyFactor` (no unit) | Double, Float, U, Propagate |  |
| `shaftSafetyFactorDeElliptic` | `d` (m), `ma` (N m), `mm` (N m), `ta` (N m), `tm` (N m), `se` (Pa), `sy` (Pa), `kf` (no unit), `kfs` (no unit) | `safetyFactor` (no unit) | Double, Float, U, Propagate |  |
| `gearToothBendingStress` | `wt` (N), `b` (m), `m` (m), `y` (no unit), `k` (no unit) | `sigma` (Pa) | Double, Float, U, Propagate |  |
| `gearToothContactStress` | `wt` (N), `b` (m), `d1` (m), `d2` (m), `pressureAngle` (rad), `ze` (Pa sqrt(m)), `k` (no unit) | `sigma` (Pa) | Double, Float, U, Propagate |  |
| `elasticCoefficient` | `e1` (Pa), `nu1` (no unit), `e2` (Pa), `nu2` (no unit) | `ze` (Pa sqrt(m)) | Double, Float, U, Propagate |  |
| `bearingEquivalentRadialLoad` | `fr` (N), `fa` (N), `x` (no unit), `y` (no unit), `v` (no unit) | `load` (N), `isFloored` (no unit) | Double, Float, U, Propagate |  |
| `bearingL10Life` | `c10` (N), `p` (N), `exponent` (no unit) | `life` (million revolutions) | Double, Float, U, Propagate |  |
| `bearingL10Life` | `settings`, `settings` (no unit), `kind` (no unit), `c10` (N), `p` (N) | `life` (million revolutions) | Double, Float |  |
| `bearingL10Hours` | `c10` (N), `p` (N), `exponent` (no unit), `speedRevPerS` (no unit) | `hours` (no unit) | Double, Float, U, Propagate |  |
| `bearingL10Hours` | `settings`, `settings` (no unit), `kind` (no unit), `c10` (N), `p` (N), `speedRevPerS` (no unit) | `hours` (no unit) | Double, Float |  |
| `fatigueNotchFactor` | `kt` (no unit), `q` (no unit) | `kf` (no unit) | Double, Float, U, Propagate |  |
| `notchSensitivityPeterson` | `r` (m), `a` (m) | `q` (no unit) | Double, Float, U, Propagate |  |
| `notchSensitivityNeuber` | `r` (m), `rho` (m) | `q` (no unit) | Double, Float, U, Propagate |  |
| `modeIStressIntensity` | `sigma` (Pa), `a` (m), `y` (no unit) | `kPaSqrt` (m) | Double, Float, U, Propagate |  |
| `criticalCrackLength` | `kicPaSqrt` (m), `sigma` (Pa), `y` (no unit) | `a` (m) | Double, Float, U, Propagate |  |
| `parisCToSi` | `c` (no unit), `m` (no unit) | `cSi` (no unit) | Double, Float, U, Propagate |  |
| `parisCycles` | `a0` (m), `af` (m), `deltaSigma` (Pa), `y` (no unit), `c` (no unit), `m` (no unit) | `cycles` (no unit) | Double, Float, U, Propagate |  |
| `sinesCriterion` | `tauOctA` (Pa), `sigmaHMean` (Pa), `alpha` (no unit), `beta` (Pa) | `n` (no unit) | Double, Float, U, Propagate |  |
| `crosslandCriterion` | `sqrtJ2A` (Pa), `sigmaHMax` (Pa), `alpha` (no unit), `beta` (Pa) | `n` (no unit) | Double, Float, U, Propagate |  |
| `sinesBeta` | `f` (Pa) | `beta` (Pa) | Double, Float, U, Propagate |  |
| `crosslandAlpha` | `t` (Pa), `f` (Pa) | `alpha` (no unit) | Double, Float, U, Propagate |  |
| `curvedBeamStress` | `moment` (N m), `force` (N), `area` (m2), `rC` (m), `e` (m), `rI` (m), `rO` (m) | `inner` (Pa), `outer` (Pa) | Double, Float |  |
| `neutralRadiusRectangle` | `rI` (m), `h` (m) | `r` (N m) | Double, Float, U, Propagate |  |
| `neutralRadiusCircle` | `rC` (m), `radius` (m) | `r` (N m) | Double, Float, U, Propagate |  |
| `neutralRadiusTrapezoid` | `rI` (m), `h` (m), `bI` (m), `bO` (m) | `r` (N m) | Double, Float, U, Propagate |  |
| `neutralRadiusTSection` | `rI` (m), `flangeWidth` (m), `flangeThickness` (m), `webThickness` (m), `webHeight` (m) | `r` (N m) | Double, Float, U, Propagate |  |
| `curvedBeamEccentricityRectangle` | `rI` (m), `h` (m) | `e` (m) | Double, Float, U, Propagate |  |
| `curvedBeamEccentricityCircle` | `rC` (m), `radius` (m) | `e` (m) | Double, Float, U, Propagate |  |
| `interferenceFitPressure` | `delta` (m), `r` (m), `rI` (m), `rO` (m), `eI` (Pa), `nuI` (no unit), `eO` (Pa), `nuO` (no unit) | `pressure` (Pa) | Double, Float, U, Propagate |  |
| `interferenceFitStresses` | `delta` (m), `r` (m), `rI` (m), `rO` (m), `eI` (Pa), `nuI` (no unit), `eO` (Pa), `nuO` (no unit) | `pressure` (Pa), `hubContactHoop` (Pa), `hubOuterHoop` (Pa), `shaftContactHoop` (Pa), `shaftBoreHoop` (Pa) | Double, Float |  |
| `interferenceFitCapacity` | `pressure` (Pa), `mu` (no unit), `r` (m), `length` (m) | `axialForce` (N), `torque` (N m) | Double, Float |  |
| `filletWeldGroupStress` | `welds` (no unit), `fx` (N), `fy` (N), `fz` (N), `mx` (N m), `my` (N m), `torsion` (N m) | `centroidX` (m), `centroidY` (m), `area` (m2), `iXx` (m4), `iYy` (m4), `iXy` (m4), `maxStress` (Pa), `pointX` (m), `pointY` (m), `weld` (no unit) | Double |  |
| `powerScrewRaiseTorque` | `force` (N), `d` (m), `lead` (m), `mu` (no unit), `alpha` (rad), `collarMu` (no unit), `collarD` (m) | `torque` (N m) | Double, Float, U, Propagate |  |
| `powerScrewLowerTorque` | `force` (N), `d` (m), `lead` (m), `mu` (no unit), `alpha` (rad), `collarMu` (no unit), `collarD` (m) | `torque` (N m) | Double, Float, U, Propagate |  |
| `powerScrewEfficiency` | `force` (N), `lead` (m), `torque` (N m) | `efficiency` (no unit) | Double, Float, U, Propagate |  |
| `powerScrewSelfLocking` | `d` (m), `lead` (m), `mu` (no unit), `alpha` (rad) | `isSelfLocking` (no unit) | Double, Float |  |
| `clutchTorqueUniformWear` | `faces` (no unit), `mu` (no unit), `force` (N), `rI` (m), `rO` (m) | `torque` (N m) | Double, Float, U, Propagate |  |
| `clutchTorqueUniformPressure` | `faces` (no unit), `mu` (no unit), `force` (N), `rI` (m), `rO` (m) | `torque` (N m) | Double, Float, U, Propagate |  |
| `octahedralShearStressBatch` | `s1` (Pa), `s2` (Pa), `s3` (Pa) | a `BatchResult` with a list of values | Double |  |
| `trescaStressBatch` | `s1` (Pa), `s2` (Pa), `s3` (Pa) | a `BatchResult` with a list of values | Double |  |
| `helicalSpringStressBatch` | `force` (N), `dMean` (m), `d` (m) | a `BatchResult` with a list of values | Double |  |
| `helicalSpringRateBatch` | `g` (Pa), `d` (m), `dMean` (m), `na` (no unit) | a `BatchResult` with a list of values | Double |  |
| `boltTorqueBatch` | `k` (no unit), `d` (m), `force` (N) | a `BatchResult` with a list of values | Double |  |
| `gearToothBendingStressBatch` | `wt` (N), `b` (m), `m` (m), `y` (no unit), `k` (no unit) | a `BatchResult` with a list of values | Double |  |
| `enduranceLimitEstimateBatch` | `settings` (no unit), `sut` (Pa) | a `BatchResult` with a list of values | Double |  |

<!-- functions:end -->

## Release notes

- 0.1.0: the first version. It has the calls of the C library, settings and uncertain numbers, for Swift 6 on
  Linux. The parts for iPhone and Mac are not in this release. The package is not in a package index: use a path
  dependency.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
