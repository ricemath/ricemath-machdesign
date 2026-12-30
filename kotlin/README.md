<!-- user-page -->
# machdesign for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The package `com.ricemath.machdesign.kotlin` is a thin layer over the Java package of this library. It gives
named and default arguments and results with field names. It makes no calculation itself. It runs on the desktop and
server JVM with Java 22 or later. It does not run on Android. All units are SI (m, kg, s, N, Pa, rad, K); an argument
in another unit has the unit in its name.

## Install

Build from the source folder with `javac` and `kotlinc`. Build the C library, compile the Java package, then the
Kotlin package:

```
cargo build --release -p ricemath-machdesign-capi
javac --release 22 -d out/java $(find java/src java/generated -name '*.java')
kotlinc -jvm-target 22 -cp out/java -d out/kotlin $(find kotlin/src/main -name '*.kt') program.kt
```

Run a program with the class folders, `kotlin-stdlib.jar` and the library file:

```
java --enable-native-access=ALL-UNNAMED -Dricemath.machdesign.library=target/release/libricemath_machdesign_capi.so -cp out/kotlin:out/java:kotlin-stdlib.jar ProgramKt
```

## A first call

The torque of a bolt for a nut factor of 0.2, a diameter of 0.01 m and a force of 10000 N.

```kotlin
// example
import com.ricemath.machdesign.kotlin.Machdesign
import com.ricemath.machdesign.kotlin.MachdesignException
import com.ricemath.machdesign.kotlin.Measured
import com.ricemath.machdesign.kotlin.Settings

fun main() {
    println(Machdesign.boltTorque(k = 0.2, d = 0.01, force = 10000.0))
    val u = Machdesign.boltTorqueU(Measured(0.2, 0.02), Measured(0.01, 0.0), Measured(10000.0, 100.0))
    println("${u.value()} ${u.stdDev() > 0}")
    try {
        Machdesign.boltTorque(k = 0.2, d = 0.01, force = -1.0)
    } catch (e: MachdesignException) {
        println("${e.kind()} ${e.argument()}")
    }
    println(Settings().get("constants.speed_of_light").value())
}
```

```text
20.0
20.0 true
OutOfRange force
2.99792458E8
```

## How to read an error

A bad argument throws `MachdesignException`. `kind()` is the name of the kind, for example `OutOfRange` or `NotFinite`.
`argument()` is the name of the argument, and `reason()` tells why. A config text error has kind `Config...` and gives
`line()`, `start()` and `end()` of the fault. The settings stay as they were after an error.

## How to read a result with a standard deviation

Use the function with the suffix `U` and give each argument as `Measured(value, stdDev)`. An exact number has a
standard deviation of 0. The result has `value()`, `stdDev()` and `warning()` (null when there is none). The note is
`warning().kind()`: `NearLimit` or `OutsideCalibration`. `warning().input()` is the input that caused it. With the
suffix `Propagate`, give the arguments as an array and a correlation matrix (or null for no correlation); the result
also has the `gradient()`, the derivative for each argument.

## Settings

A function with the name suffix `With` takes a `Settings` first. `Settings()` has the defaults. Use `get(key)`,
`set(key, value, stdDev)` and `yaml()` to read and change a setting. The other methods are the same as in the Java
package.

## Functions

Each function is a function of the object `Machdesign`. A function with the forms for uncertain numbers also has
`...U(Measured, ...)` and `...Propagate(Array<Measured>, Array<DoubleArray>?)`. An argument with a `?` can be null and
has a default. A `...Batch` function takes a list of values for each input and gives `values`, `firstBadIndex` and
`firstBadKind`. Units are SI; the unit of an input and of a result is in the table. A call that this package does
not have is in the file `kotlin/not-in-this-package.tsv` with its reason.

<!-- functions: start -->

| Function | Inputs | Result | Forms |
| --- | --- | --- | --- |
| `stressTransform2d` | sigmaX (Pa), sigmaY (Pa), tauXy (Pa), theta (rad) | sigmaX (Pa), sigmaY (Pa), tau (Pa) |  |
| `mohrCircle2d` | sigmaX (Pa), sigmaY (Pa), tauXy (Pa) | centre (Pa), radius (Pa), sigma1 (Pa), sigma2 (Pa), tauMax (Pa), thetaP (rad) |  |
| `stressInvariants3d` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | i1 (Pa), i2 (Pa2), i3 (Pa3) |  |
| `principalStresses3d` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | sigma1 (Pa), sigma2 (Pa), sigma3 (Pa) |  |
| `octahedralShearStress` | s1 (Pa), s2 (Pa), s3 (Pa) | tau (Pa) | `octahedralShearStressU`, `octahedralShearStressPropagate` |
| `vonMisesStress` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | sigma (Pa) | `vonMisesStressU`, `vonMisesStressPropagate` |
| `trescaStress` | s1 (Pa), s2 (Pa), s3 (Pa) | sigma (Pa) | `trescaStressU`, `trescaStressPropagate` |
| `vonMisesSafetyFactor` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `vonMisesSafetyFactorU`, `vonMisesSafetyFactorPropagate` |
| `trescaSafetyFactor` | s1 (Pa), s2 (Pa), s3 (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `trescaSafetyFactorU`, `trescaSafetyFactorPropagate` |
| `maxNormalStressSafetyFactor` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) | `maxNormalStressSafetyFactorU`, `maxNormalStressSafetyFactorPropagate` |
| `coulombMohrSafetyFactor` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) | `coulombMohrSafetyFactorU`, `coulombMohrSafetyFactorPropagate` |
| `modifiedMohrSafetyFactor` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) | `modifiedMohrSafetyFactorU`, `modifiedMohrSafetyFactorPropagate` |
| `enduranceLimitEstimate` | sut (Pa) | sePrime (Pa) |  |
| `enduranceLimitEstimateWith` | settings (no unit), sut (Pa) | sePrime (Pa) |  |
| `sizeFactor` | setKey (no unit), diameter (m) | kb (no unit) |  |
| `surfaceFactor` | sut (Pa), a (no unit), b (no unit) | ka (no unit) | `surfaceFactorU`, `surfaceFactorPropagate` |
| `marinEnduranceLimit` | sePrime (Pa), surface (no unit), size (no unit), load (no unit), temperature (no unit), reliability (no unit), miscellaneous (no unit) | se (Pa), used (no unit) |  |
| `basquinStrength` | cycles (no unit), sut (Pa), se (Pa), f (no unit) | strength (Pa) | `basquinStrengthU`, `basquinStrengthPropagate` |
| `basquinCycles` | saReversed (Pa), sut (Pa), se (Pa), f (no unit) | cycles (no unit), noFailure (no unit) | `basquinCyclesU`, `basquinCyclesPropagate` |
| `modifiedGoodman` | sa (Pa), sm (Pa), se (Pa), sut (Pa) | safetyFactor (no unit), noLoad (no unit) | `modifiedGoodmanU`, `modifiedGoodmanPropagate` |
| `soderberg` | sa (Pa), sm (Pa), se (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `soderbergU`, `soderbergPropagate` |
| `gerber` | sa (Pa), sm (Pa), se (Pa), sut (Pa) | safetyFactor (no unit), noLoad (no unit) | `gerberU`, `gerberPropagate` |
| `elliptic` | sa (Pa), sm (Pa), se (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `ellipticU`, `ellipticPropagate` |
| `langerFirstCycle` | sa (Pa), sm (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `langerFirstCycleU`, `langerFirstCyclePropagate` |
| `palmgrenMinerDamage` | applied (no unit), toFailure (no unit) | damage (no unit) |  |
| `hertzSphereContact` | force (N), e1 (Pa), nu1 (no unit), d1 (m), e2 (Pa), nu2 (no unit), d2 (m) | a (m), pMax (Pa), approach (m) |  |
| `hertzCylinderContact` | force (N), e1 (Pa), nu1 (no unit), d1 (m), e2 (Pa), nu2 (no unit), d2 (m), length (m) | b (m), pMax (Pa) |  |
| `boltStiffness` | ad (m2), at (m2), e (Pa), lT (m), lD (m) | kb (N/m) | `boltStiffnessU`, `boltStiffnessPropagate` |
| `clampedMemberStiffness` | d (m), dW (m), layers (no unit) | km (N/m) |  |
| `clampedMemberStiffnessWith` | settings (no unit), d (m), dW (m), layers (no unit) | km (N/m) |  |
| `boltedJoint` | kb (N/m), km (N/m), fi (N), p (N), at (m2), sp (Pa), nBolts (no unit) | c (no unit), separationFactor (no unit), boltStress (Pa), proofFactor (no unit), loadFactor (no unit) |  |
| `boltTorque` | k (no unit), d (m), force (N) | torque (N m) | `boltTorqueU`, `boltTorquePropagate` |
| `helicalSpringDirectShearFactor` | c (no unit) | ks (no unit) | `helicalSpringDirectShearFactorU`, `helicalSpringDirectShearFactorPropagate` |
| `helicalSpringStress` | force (N), dMean (m), d (m) | tau (Pa) | `helicalSpringStressU`, `helicalSpringStressPropagate` |
| `helicalSpringStressK` | force (N), dMean (m), d (m), k (no unit) | tau (Pa) | `helicalSpringStressKU`, `helicalSpringStressKPropagate` |
| `helicalSpringRate` | g (Pa), d (m), dMean (m), na (no unit) | rate (N/m) | `helicalSpringRateU`, `helicalSpringRatePropagate` |
| `helicalSpringActiveCoils` | endType (no unit), nt (no unit) | na (no unit) |  |
| `helicalSpringSolidLength` | endType (no unit), d (m), nt (no unit) | length (m) |  |
| `helicalSpringSurgeFrequency` | hold (no unit), g (Pa), d (m), dMean (m), na (no unit), rho (kg/m3) | frequency (Hz) |  |
| `shaftDiameterDeGoodman` | ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit), n (no unit) | diameter (m) | `shaftDiameterDeGoodmanU`, `shaftDiameterDeGoodmanPropagate` |
| `shaftDiameterDeElliptic` | ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit), n (no unit) | diameter (m) | `shaftDiameterDeEllipticU`, `shaftDiameterDeEllipticPropagate` |
| `shaftSafetyFactorDeGoodman` | d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit) | safetyFactor (no unit) | `shaftSafetyFactorDeGoodmanU`, `shaftSafetyFactorDeGoodmanPropagate` |
| `shaftSafetyFactorDeElliptic` | d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit) | safetyFactor (no unit) | `shaftSafetyFactorDeEllipticU`, `shaftSafetyFactorDeEllipticPropagate` |
| `gearToothBendingStress` | wt (N), b (m), m (m), y (no unit), k (no unit) | sigma (Pa) | `gearToothBendingStressU`, `gearToothBendingStressPropagate` |
| `gearToothContactStress` | wt (N), b (m), d1 (m), d2 (m), pressureAngle (rad), ze (Pa sqrt(m)), k (no unit) | sigma (Pa) | `gearToothContactStressU`, `gearToothContactStressPropagate` |
| `elasticCoefficient` | e1 (Pa), nu1 (no unit), e2 (Pa), nu2 (no unit) | ze (Pa sqrt(m)) | `elasticCoefficientU`, `elasticCoefficientPropagate` |
| `bearingEquivalentRadialLoad` | fr (N), fa (N), x (no unit), y (no unit), v (no unit) | load (N), isFloored (no unit) | `bearingEquivalentRadialLoadU`, `bearingEquivalentRadialLoadPropagate` |
| `bearingL10Life` | c10 (N), p (N), exponent (no unit) | life (million revolutions) | `bearingL10LifeU`, `bearingL10LifePropagate` |
| `bearingL10LifeWith` | settings (no unit), kind (no unit), c10 (N), p (N) | life (million revolutions) |  |
| `bearingL10Hours` | c10 (N), p (N), exponent (no unit), speedRevPerS (no unit) | hours (no unit) | `bearingL10HoursU`, `bearingL10HoursPropagate` |
| `bearingL10HoursWith` | settings (no unit), kind (no unit), c10 (N), p (N), speedRevPerS (no unit) | hours (no unit) |  |
| `fatigueNotchFactor` | kt (no unit), q (no unit) | kf (no unit) | `fatigueNotchFactorU`, `fatigueNotchFactorPropagate` |
| `notchSensitivityPeterson` | r (m), a (m) | q (no unit) | `notchSensitivityPetersonU`, `notchSensitivityPetersonPropagate` |
| `notchSensitivityNeuber` | r (m), rho (m) | q (no unit) | `notchSensitivityNeuberU`, `notchSensitivityNeuberPropagate` |
| `modeIStressIntensity` | sigma (Pa), a (m), y (no unit) | kPaSqrt (m) | `modeIStressIntensityU`, `modeIStressIntensityPropagate` |
| `criticalCrackLength` | kicPaSqrt (m), sigma (Pa), y (no unit) | a (m) | `criticalCrackLengthU`, `criticalCrackLengthPropagate` |
| `parisCToSi` | c (no unit), m (no unit) | cSi (no unit) | `parisCToSiU`, `parisCToSiPropagate` |
| `parisCycles` | a0 (m), af (m), deltaSigma (Pa), y (no unit), c (no unit), m (no unit) | cycles (no unit) | `parisCyclesU`, `parisCyclesPropagate` |
| `sinesCriterion` | tauOctA (Pa), sigmaHMean (Pa), alpha (no unit), beta (Pa) | n (no unit) | `sinesCriterionU`, `sinesCriterionPropagate` |
| `crosslandCriterion` | sqrtJ2A (Pa), sigmaHMax (Pa), alpha (no unit), beta (Pa) | n (no unit) | `crosslandCriterionU`, `crosslandCriterionPropagate` |
| `sinesBeta` | f (Pa) | beta (Pa) | `sinesBetaU`, `sinesBetaPropagate` |
| `crosslandAlpha` | t (Pa), f (Pa) | alpha (no unit) | `crosslandAlphaU`, `crosslandAlphaPropagate` |
| `curvedBeamStress` | moment (N m), force (N), area (m2), rC (m), e (m), rI (m), rO (m) | inner (Pa), outer (Pa) |  |
| `neutralRadiusRectangle` | rI (m), h (m) | r (N m) | `neutralRadiusRectangleU`, `neutralRadiusRectanglePropagate` |
| `neutralRadiusCircle` | rC (m), radius (m) | r (N m) | `neutralRadiusCircleU`, `neutralRadiusCirclePropagate` |
| `neutralRadiusTrapezoid` | rI (m), h (m), bI (m), bO (m) | r (N m) | `neutralRadiusTrapezoidU`, `neutralRadiusTrapezoidPropagate` |
| `neutralRadiusTSection` | rI (m), flangeWidth (m), flangeThickness (m), webThickness (m), webHeight (m) | r (N m) | `neutralRadiusTSectionU`, `neutralRadiusTSectionPropagate` |
| `curvedBeamEccentricityRectangle` | rI (m), h (m) | e (m) | `curvedBeamEccentricityRectangleU`, `curvedBeamEccentricityRectanglePropagate` |
| `curvedBeamEccentricityCircle` | rC (m), radius (m) | e (m) | `curvedBeamEccentricityCircleU`, `curvedBeamEccentricityCirclePropagate` |
| `interferenceFitPressure` | delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit) | pressure (Pa) | `interferenceFitPressureU`, `interferenceFitPressurePropagate` |
| `interferenceFitStresses` | delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit) | pressure (Pa), hubContactHoop (Pa), hubOuterHoop (Pa), shaftContactHoop (Pa), shaftBoreHoop (Pa) |  |
| `interferenceFitCapacity` | pressure (Pa), mu (no unit), r (m), length (m) | axialForce (N), torque (N m) |  |
| `filletWeldGroupStress` | welds (no unit), fx (N), fy (N), fz (N), mx (N m), my (N m), torsion (N m) | centroidX (m), centroidY (m), area (m2), iXx (m4), iYy (m4), iXy (m4), maxStress (Pa), pointX (m), pointY (m), weld (no unit) |  |
| `powerScrewRaiseTorque` | force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m) | torque (N m) | `powerScrewRaiseTorqueU`, `powerScrewRaiseTorquePropagate` |
| `powerScrewLowerTorque` | force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m) | torque (N m) | `powerScrewLowerTorqueU`, `powerScrewLowerTorquePropagate` |
| `powerScrewEfficiency` | force (N), lead (m), torque (N m) | efficiency (no unit) | `powerScrewEfficiencyU`, `powerScrewEfficiencyPropagate` |
| `powerScrewSelfLocking` | d (m), lead (m), mu (no unit), alpha (rad) | isSelfLocking (no unit) |  |
| `clutchTorqueUniformWear` | faces (no unit), mu (no unit), force (N), rI (m), rO (m) | torque (N m) | `clutchTorqueUniformWearU`, `clutchTorqueUniformWearPropagate` |
| `clutchTorqueUniformPressure` | faces (no unit), mu (no unit), force (N), rI (m), rO (m) | torque (N m) | `clutchTorqueUniformPressureU`, `clutchTorqueUniformPressurePropagate` |
| `octahedralShearStressBatch` | s1 (Pa), s2 (Pa), s3 (Pa) | a list of values |  |
| `trescaStressBatch` | s1 (Pa), s2 (Pa), s3 (Pa) | a list of values |  |
| `helicalSpringStressBatch` | force (N), dMean (m), d (m) | a list of values |  |
| `helicalSpringRateBatch` | g (Pa), d (m), dMean (m), na (no unit) | a list of values |  |
| `boltTorqueBatch` | k (no unit), d (m), force (N) | a list of values |  |
| `gearToothBendingStressBatch` | wt (N), b (m), m (m), y (no unit), k (no unit) | a list of values |  |
| `enduranceLimitEstimateBatch` | settings (no unit), sut (Pa) | a list of values |  |

<!-- functions: end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
