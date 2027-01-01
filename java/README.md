<!-- user-page -->
# machdesign for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The package `com.ricemath.machdesign` calls a C library with the Foreign Function and Memory API. It needs
Java 22 or later and has no other dependency. All units are SI (m, kg, s, N, Pa, rad, K); an argument in another unit
has the unit in its name.

## Install

Add one dependency. The jar has the native libraries inside; no C library is to be installed.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-machdesign</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle:

```kotlin
implementation("com.ricemath:ricemath-machdesign:0.1.0")
```

Run a program with native access allowed:

```
java --enable-native-access=ALL-UNNAMED -cp ricemath-machdesign-0.1.0.jar:out Program
```

The jar holds the library for these platforms:

- linux-x86_64 and linux-aarch64
- macos-x86_64 and macos-aarch64
- windows-x86_64

With no setting, the package copies the library of your platform to a private temporary folder, loads it and removes
it when the program ends. To use another library file, set the property `-Dricemath.machdesign.library=<file>` or the
variable `RICEMATH_MACHDESIGN_LIB`; this goes first. A platform that the jar does not hold gives an error that names
the platform and the property.

To build from the source folder instead, build the C library, then compile the package:

```
cargo build --release -p ricemath-machdesign-capi
javac --release 22 -d out $(find java/src java/generated -name '*.java')
java --enable-native-access=ALL-UNNAMED -Dricemath.machdesign.library=target/release/libricemath_machdesign_capi.so -cp out Program
```

## A first call

The torque of a bolt for a nut factor of 0.2, a diameter of 0.01 m and a force of 10000 N.

```java
// example
import com.ricemath.machdesign.Machdesign;
import com.ricemath.machdesign.MachdesignException;
import com.ricemath.machdesign.Settings;
import com.ricemath.machdesign.Types.Measured;

public class Example {
    public static void main(String[] args) {
        System.out.println(Machdesign.boltTorque(0.2, 0.01, 10000.0));
        var u = Machdesign.boltTorqueU(new Measured(0.2, 0.02), new Measured(0.01, 0.0), new Measured(10000.0, 100.0));
        System.out.println(u.value() + " " + (u.stdDev() > 0));
        try {
            Machdesign.boltTorque(0.2, 0.01, -1.0);
        } catch (MachdesignException e) {
            System.out.println(e.kind() + " " + e.argument());
        }
        System.out.println(new Settings().get("constants.speed_of_light").value());
    }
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

## How to give an uncertainty

Use the method with the suffix `U` and give each argument as `new Measured(value, stdDev)`. An exact number has a
standard deviation of 0. The result has `value()`, `stdDev()` and `warning()` (null when there is none). With the
suffix `Propagate`, give the arguments as an array and a correlation matrix (or null for no correlation); the result
also has the `gradient()`, the derivative for each argument.

## Settings

A function that uses a constant of a paper has a form with a first argument of type `Settings`.

- `new Settings()` has the defaults. `Settings.fromYaml(text)` and `Settings.fromFile(path)` read the section
  `machdesign` of a YAML text. `Settings.fromEnvText(text)` reads `.env` text.
- `settings.applyYaml(text)` applies YAML to existing settings and returns the number of lines applied.
- `Settings.fromEnvironment(System.getenv())` reads the variables `RICEMATH_MACHDESIGN_*`.
- `get(key)`, `set(key, value, stdDev)`, `setFraction(key, num, den)` and `setNamed(key, set)` read and change a setting.
- `Settings.setDefault(settings)` sets the settings that the calls without a settings argument use.
- `yaml()` writes the settings as text, `describe()` lists each setting with its unit and citation, and
  `fingerprint()` gives a number for the settings.

## Functions

Each function is a static method of `Machdesign`. A function with a `_with` form takes a `Settings` first. A function with the form for uncertain numbers also has `...U(Measured, ...)` and `...Propagate(Measured[], double[][])`. Units are SI; the unit of an argument is in the list. An argument of type `Double` can be null.

- `stressTransform2d`: inputs sigmaX (Pa), sigmaY (Pa), tauXy (Pa), theta (rad). Result: sigmaX (Pa), sigmaY (Pa), tau (Pa). plane stress. Result types `Transform2D` and `MohrCircle2D`.
- `mohrCircle2d`: inputs sigmaX (Pa), sigmaY (Pa), tauXy (Pa). Result: centre (Pa), radius (Pa), sigma1 (Pa), sigma2 (Pa), tauMax (Pa), thetaP (rad). plane stress. Result types `Transform2D` and `MohrCircle2D`.
- `stressInvariants3d`: inputs sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa). Result: i1 (Pa), i2 (Pa2), i3 (Pa3). from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
- `principalStresses3d`: inputs sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa). Result: sigma1 (Pa), sigma2 (Pa), sigma3 (Pa). from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
- `octahedralShearStress`: inputs s1 (Pa), s2 (Pa), s3 (Pa). Result: tau (Pa). Also `U` and `Propagate`.
- `vonMisesStress`: inputs sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa). Result: sigma (Pa). Also `U` and `Propagate`.
- `trescaStress`: inputs s1 (Pa), s2 (Pa), s3 (Pa). Result: sigma (Pa). Also `U` and `Propagate`.
- `vonMisesSafetyFactor`: inputs sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa), sy (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `trescaSafetyFactor`: inputs s1 (Pa), s2 (Pa), s3 (Pa), sy (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `maxNormalStressSafetyFactor`: inputs s1 (Pa), s3 (Pa), sut (Pa), suc (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `coulombMohrSafetyFactor`: inputs s1 (Pa), s3 (Pa), sut (Pa), suc (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `modifiedMohrSafetyFactor`: inputs s1 (Pa), s3 (Pa), sut (Pa), suc (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `enduranceLimitEstimate`: inputs sut (Pa). Result: sePrime (Pa).
- `enduranceLimitEstimateWith`: inputs settings (no unit), sut (Pa). Result: sePrime (Pa).
- `sizeFactor`: inputs setKey (no unit), diameter (m). Result: kb (no unit).
- `surfaceFactor`: inputs sut (Pa), a (no unit), b (no unit). Result: ka (no unit). Also `U` and `Propagate`.
- `marinEnduranceLimit`: inputs sePrime (Pa), surface (no unit), size (no unit), load (no unit), temperature (no unit), reliability (no unit), miscellaneous (no unit). Result: se (Pa), used (no unit).
- `basquinStrength`: inputs cycles (no unit), sut (Pa), se (Pa), f (no unit). Result: strength (Pa). Also `U` and `Propagate`.
- `basquinCycles`: inputs saReversed (Pa), sut (Pa), se (Pa), f (no unit). Result: cycles (no unit), noFailure (no unit). Also `U` and `Propagate`.
- `modifiedGoodman`: inputs sa (Pa), sm (Pa), se (Pa), sut (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `soderberg`: inputs sa (Pa), sm (Pa), se (Pa), sy (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `gerber`: inputs sa (Pa), sm (Pa), se (Pa), sut (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `elliptic`: inputs sa (Pa), sm (Pa), se (Pa), sy (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `langerFirstCycle`: inputs sa (Pa), sm (Pa), sy (Pa). Result: safetyFactor (no unit), noLoad (no unit). Also `U` and `Propagate`.
- `palmgrenMinerDamage`: inputs applied (no unit), toFailure (no unit). Result: damage (no unit).
- `hertzSphereContact`: inputs force (N), e1 (Pa), nu1 (no unit), d1 (m), e2 (Pa), nu2 (no unit), d2 (m). Result: a (m), pMax (Pa), approach (m).
- `hertzCylinderContact`: inputs force (N), e1 (Pa), nu1 (no unit), d1 (m), e2 (Pa), nu2 (no unit), d2 (m), length (m). Result: b (m), pMax (Pa).
- `boltStiffness`: inputs ad (m2), at (m2), e (Pa), lT (m), lD (m). Result: kb (N/m). Also `U` and `Propagate`.
- `clampedMemberStiffness`: inputs d (m), dW (m), layers (no unit). Result: km (N/m).
- `clampedMemberStiffnessWith`: inputs settings (no unit), d (m), dW (m), layers (no unit). Result: km (N/m).
- `boltedJoint`: inputs kb (N/m), km (N/m), fi (N), p (N), at (m2), sp (Pa), nBolts (no unit). Result: c (no unit), separationFactor (no unit), boltStress (Pa), proofFactor (no unit), loadFactor (no unit).
- `boltTorque`: inputs k (no unit), d (m), force (N). Result: torque (N m). Also `U` and `Propagate`.
- `helicalSpringDirectShearFactor`: inputs c (no unit). Result: ks (no unit). Also `U` and `Propagate`.
- `helicalSpringStress`: inputs force (N), dMean (m), d (m). Result: tau (Pa). Also `U` and `Propagate`.
- `helicalSpringStressK`: inputs force (N), dMean (m), d (m), k (no unit). Result: tau (Pa). Also `U` and `Propagate`.
- `helicalSpringRate`: inputs g (Pa), d (m), dMean (m), na (no unit). Result: rate (N/m). Also `U` and `Propagate`.
- `helicalSpringActiveCoils`: inputs endType (no unit), nt (no unit). Result: na (no unit).
- `helicalSpringSolidLength`: inputs endType (no unit), d (m), nt (no unit). Result: length (m).
- `helicalSpringSurgeFrequency`: inputs hold (no unit), g (Pa), d (m), dMean (m), na (no unit), rho (kg/m3). Result: frequency (Hz).
- `shaftDiameterDeGoodman`: inputs ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit), n (no unit). Result: diameter (m). Also `U` and `Propagate`.
- `shaftDiameterDeElliptic`: inputs ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit), n (no unit). Result: diameter (m). Also `U` and `Propagate`.
- `shaftSafetyFactorDeGoodman`: inputs d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit). Result: safetyFactor (no unit). Also `U` and `Propagate`.
- `shaftSafetyFactorDeElliptic`: inputs d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit). Result: safetyFactor (no unit). Also `U` and `Propagate`.
- `gearToothBendingStress`: inputs wt (N), b (m), m (m), y (no unit), k (no unit). Result: sigma (Pa). Also `U` and `Propagate`.
- `gearToothContactStress`: inputs wt (N), b (m), d1 (m), d2 (m), pressureAngle (rad), ze (Pa sqrt(m)), k (no unit). Result: sigma (Pa). Also `U` and `Propagate`.
- `elasticCoefficient`: inputs e1 (Pa), nu1 (no unit), e2 (Pa), nu2 (no unit). Result: ze (Pa sqrt(m)). Also `U` and `Propagate`.
- `bearingEquivalentRadialLoad`: inputs fr (N), fa (N), x (no unit), y (no unit), v (no unit). Result: load (N), isFloored (no unit). Also `U` and `Propagate`.
- `bearingL10Life`: inputs c10 (N), p (N), exponent (no unit). Result: life (million revolutions). Also `U` and `Propagate`.
- `bearingL10LifeWith`: inputs settings (no unit), kind (no unit), c10 (N), p (N). Result: life (million revolutions).
- `bearingL10Hours`: inputs c10 (N), p (N), exponent (no unit), speedRevPerS (no unit). Result: hours (no unit). Also `U` and `Propagate`.
- `bearingL10HoursWith`: inputs settings (no unit), kind (no unit), c10 (N), p (N), speedRevPerS (no unit). Result: hours (no unit).
- `fatigueNotchFactor`: inputs kt (no unit), q (no unit). Result: kf (no unit). Also `U` and `Propagate`.
- `notchSensitivityPeterson`: inputs r (m), a (m). Result: q (no unit). Also `U` and `Propagate`.
- `notchSensitivityNeuber`: inputs r (m), rho (m). Result: q (no unit). Also `U` and `Propagate`.
- `modeIStressIntensity`: inputs sigma (Pa), a (m), y (no unit). Result: kPaSqrt (m). Also `U` and `Propagate`.
- `criticalCrackLength`: inputs kicPaSqrt (m), sigma (Pa), y (no unit). Result: a (m). Also `U` and `Propagate`.
- `parisCToSi`: inputs c (no unit), m (no unit). Result: cSi (no unit). Also `U` and `Propagate`.
- `parisCycles`: inputs a0 (m), af (m), deltaSigma (Pa), y (no unit), c (no unit), m (no unit). Result: cycles (no unit). Also `U` and `Propagate`.
- `sinesCriterion`: inputs tauOctA (Pa), sigmaHMean (Pa), alpha (no unit), beta (Pa). Result: n (no unit). Also `U` and `Propagate`.
- `crosslandCriterion`: inputs sqrtJ2A (Pa), sigmaHMax (Pa), alpha (no unit), beta (Pa). Result: n (no unit). Also `U` and `Propagate`.
- `sinesBeta`: inputs f (Pa). Result: beta (Pa). Also `U` and `Propagate`.
- `crosslandAlpha`: inputs t (Pa), f (Pa). Result: alpha (no unit). Also `U` and `Propagate`.
- `curvedBeamStress`: inputs moment (N m), force (N), area (m2), rC (m), e (m), rI (m), rO (m). Result: inner (Pa), outer (Pa).
- `neutralRadiusRectangle`: inputs rI (m), h (m). Result: r (N m). Also `U` and `Propagate`.
- `neutralRadiusCircle`: inputs rC (m), radius (m). Result: r (N m). Also `U` and `Propagate`.
- `neutralRadiusTrapezoid`: inputs rI (m), h (m), bI (m), bO (m). Result: r (N m). Also `U` and `Propagate`.
- `neutralRadiusTSection`: inputs rI (m), flangeWidth (m), flangeThickness (m), webThickness (m), webHeight (m). Result: r (N m). Also `U` and `Propagate`.
- `curvedBeamEccentricityRectangle`: inputs rI (m), h (m). Result: e (m). Also `U` and `Propagate`.
- `curvedBeamEccentricityCircle`: inputs rC (m), radius (m). Result: e (m). Also `U` and `Propagate`.
- `interferenceFitPressure`: inputs delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit). Result: pressure (Pa). Also `U` and `Propagate`.
- `interferenceFitStresses`: inputs delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit). Result: pressure (Pa), hubContactHoop (Pa), hubOuterHoop (Pa), shaftContactHoop (Pa), shaftBoreHoop (Pa).
- `interferenceFitCapacity`: inputs pressure (Pa), mu (no unit), r (m), length (m). Result: axialForce (N), torque (N m).
- `filletWeldGroupStress`: inputs welds (no unit), fx (N), fy (N), fz (N), mx (N m), my (N m), torsion (N m). Result: centroidX (m), centroidY (m), area (m2), iXx (m4), iYy (m4), iXy (m4), maxStress (Pa), pointX (m), pointY (m), weld (no unit).
- `powerScrewRaiseTorque`: inputs force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m). Result: torque (N m). Also `U` and `Propagate`.
- `powerScrewLowerTorque`: inputs force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m). Result: torque (N m). Also `U` and `Propagate`.
- `powerScrewEfficiency`: inputs force (N), lead (m), torque (N m). Result: efficiency (no unit). Also `U` and `Propagate`.
- `powerScrewSelfLocking`: inputs d (m), lead (m), mu (no unit), alpha (rad). Result: isSelfLocking (no unit).
- `clutchTorqueUniformWear`: inputs faces (no unit), mu (no unit), force (N), rI (m), rO (m). Result: torque (N m). Also `U` and `Propagate`.
- `clutchTorqueUniformPressure`: inputs faces (no unit), mu (no unit), force (N), rI (m), rO (m). Result: torque (N m). Also `U` and `Propagate`.
- `octahedralShearStressBatch`: inputs s1 (Pa), s2 (Pa), s3 (Pa). Result: a list of values.
- `trescaStressBatch`: inputs s1 (Pa), s2 (Pa), s3 (Pa). Result: a list of values.
- `helicalSpringStressBatch`: inputs force (N), dMean (m), d (m). Result: a list of values.
- `helicalSpringRateBatch`: inputs g (Pa), d (m), dMean (m), na (no unit). Result: a list of values.
- `boltTorqueBatch`: inputs k (no unit), d (m), force (N). Result: a list of values.
- `gearToothBendingStressBatch`: inputs wt (N), b (m), m (m), y (no unit), k (no unit). Result: a list of values.
- `enduranceLimitEstimateBatch`: inputs settings (no unit), sut (Pa). Result: a list of values.

## Release notes

- 0.1.0: the first version. It has the calls of the C library, settings and uncertain numbers.
- Not in this version: `parisCyclesWithGeometry` (it needs a function pointer).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
