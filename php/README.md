<!-- user-page -->
# machdesign for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The package `ricemath/machdesign` (namespace `RiceMath\Machdesign`) calls a C library with the FFI extension of
PHP. It needs PHP 8.2 or later and `ext-ffi`, and has no other package. All units are SI (m, kg, s, N, Pa, rad, K);
an argument in another unit has the unit in its name.

## Install

Copy the folder `php/` into your project. Build the C library with cargo, and put the file in `php/lib/`:

```
cargo build --release -p ricemath-machdesign-capi
cp target/release/libricemath_machdesign_capi.so php/lib/
```

Add the folder as a Composer path repository in the `composer.json` of your project:

```
{
    "repositories": [{ "type": "path", "url": "php" }],
    "require": { "ricemath/machdesign": "*@dev" }
}
```

Then run `composer update ricemath/machdesign`. Without Composer, use `require_once 'php/src/autoload.php';`.

The package looks for the library in this order: the file in the variable `RICEMATH_MACHDESIGN_LIB`, the folder
`php/lib/`, then the system search. When it finds no library, `MachdesignException` (kind `Library`) names each file
that it tried.

### The setting ffi.enable

The FFI extension must be on. The command line has `ffi.enable=preload` by default, and the call `FFI::cdef` works
there. For a web server (PHP-FPM, Apache) the value `preload` does not allow `FFI::cdef` in a request. Use one of these:

- Set `ffi.enable=1` in `php.ini`. This is the simple way for a server that only you use.
- Keep `ffi.enable=preload` and load the package in a preload script (`opcache.preload`) that calls
  `RiceMath\Machdesign\Native::ffi()`. The FFI object then lives for all requests.

For a quick test, run `php -d ffi.enable=1 program.php`.

## A first call

The torque of a bolt for a nut factor of 0.2, a diameter of 0.01 m and a force of 10000 N.

```php
<?php

declare(strict_types=1);

require_once 'vendor/autoload.php';

use RiceMath\Machdesign\Machdesign;
use RiceMath\Machdesign\MachdesignException;
use RiceMath\Machdesign\Measured;
use RiceMath\Machdesign\Settings;

printf("%.1f\n", Machdesign::boltTorque(0.2, 0.01, 10000.0));
$u = Machdesign::boltTorqueU([new Measured(0.2, 0.02), new Measured(0.01), new Measured(10000.0, 100.0)]);
printf("%.1f %.4f\n", $u->value, $u->stdDev);
try {
    Machdesign::boltTorque(0.2, 0.01, -1.0);
} catch (MachdesignException $e) {
    echo $e->kind->name, ' ', $e->argument, "\n";
}
printf("%.0f\n", (new Settings())->get('constants.speed_of_light')->value);
```

```text
20.0
20.0 2.0100
OutOfRange force
299792458
```

## How to read an error

A bad argument throws `MachdesignException`. `$e->kind` is a case of the enum `ErrorKind`, for example `OutOfRange` or
`NotFinite`. `$e->argument` is the name of the argument and `$e->reason` tells why (each can be null). A config text
error has a kind that starts with `Config` and gives `$e->configLine`, `$e->start` and `$e->end` of the fault. The kind
`Library` means that the library did not load. The settings stay as they were after an error.

## How to read a result with a standard deviation

Use the method with the suffix `U` and give each argument as `new Measured(value, stdDev)`. An exact number has a
standard deviation of 0. The result is an `Uncertain` object with `value`, `stdDev` and `warning`.

The `warning` is the note of the result. It is null when there is none. Otherwise it has `kind` (`NearLimit` or
`OutsideCalibration`) and `input`, the name of the input that caused it. `NearLimit` means that an input is near the
end of its range. `OutsideCalibration` means that an input is outside the range of the data of its calibration set.

With the suffix `Propagate`, give the arguments as a list of `Measured` and a square correlation matrix (or null for no
correlation). The result is a `Propagated` object: `result` is the `Uncertain` object and `gradient` is the list of
derivatives, one for each argument.

## Settings

A function that uses a constant of a paper has a form with the suffix `With` and a first argument of type `Settings`.

- `new Settings()` has the defaults. `Settings::fromYaml($text)` reads the section `machdesign` of a YAML text.
  `Settings::fromEnvText($text)` reads `.env` text. `Settings::fromEnvironment(getenv())` reads the variables
  `RICEMATH_MACHDESIGN_*`.
- `get($key)`, `set($key, $value, $stdDev)`, `setFraction($key, $num, $den)` and `setNamed($key, $set)` read and change
  a setting.
- `yaml()` writes the settings as text, `Settings::describe()` lists each setting with its unit and citation,
  `fingerprint()` gives a number for the settings and `validate()` checks them.

## Lists of values

A call with the suffix `Batch` takes lists of the same length and gives a `BatchResult`: `values` has one number for
each element. An element that the library refuses gets NaN. `firstBadIndex` and `firstBadKind` name the first one (both
are null when all elements are good). Lists of different lengths throw the kind `LengthMismatch`.

## Functions

Each function is a static method of `Machdesign`. A function with a `With` form takes a `Settings` first. A function
with the form for uncertain numbers also has `...U` and `...Propagate` on the same line. A result with more than one
number is an object with a property for each number. An argument with the type `?float` can be null (the library does
not use it). The unit of an argument is in the list; `no unit` means a pure number. The table comes from the C header.
The constants `END_*`, `HOLD_*` and `BEARING_*` of `Machdesign` name the values of the arguments `endType`, `hold` and
`kind`.

<!-- functions:begin -->
| Method | Inputs | Result |
| --- | --- | --- |
| `stressTransform2d` | sigmaX (Pa), sigmaY (Pa), tauXy (Pa), theta (rad) | sigmaX (Pa), sigmaY (Pa), tau (Pa) |
| `mohrCircle2d` | sigmaX (Pa), sigmaY (Pa), tauXy (Pa) | centre (Pa), radius (Pa), sigma1 (Pa), sigma2 (Pa), tauMax (Pa), thetaP (rad) |
| `stressInvariants3d` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | i1 (Pa), i2 (Pa2), i3 (Pa3) |
| `principalStresses3d` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | sigma1 (Pa), sigma2 (Pa), sigma3 (Pa) |
| `octahedralShearStress`, `octahedralShearStressU`, `octahedralShearStressPropagate` | s1 (Pa), s2 (Pa), s3 (Pa) | tau (Pa) |
| `vonMisesStress`, `vonMisesStressU`, `vonMisesStressPropagate` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | sigma (Pa) |
| `trescaStress`, `trescaStressU`, `trescaStressPropagate` | s1 (Pa), s2 (Pa), s3 (Pa) | sigma (Pa) |
| `vonMisesSafetyFactor`, `vonMisesSafetyFactorU`, `vonMisesSafetyFactorPropagate` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `trescaSafetyFactor`, `trescaSafetyFactorU`, `trescaSafetyFactorPropagate` | s1 (Pa), s2 (Pa), s3 (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `maxNormalStressSafetyFactor`, `maxNormalStressSafetyFactorU`, `maxNormalStressSafetyFactorPropagate` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `coulombMohrSafetyFactor`, `coulombMohrSafetyFactorU`, `coulombMohrSafetyFactorPropagate` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `modifiedMohrSafetyFactor`, `modifiedMohrSafetyFactorU`, `modifiedMohrSafetyFactorPropagate` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `enduranceLimitEstimate` | sut (Pa) | sePrime (Pa) |
| `enduranceLimitEstimateWith` | sut (Pa) | sePrime (Pa) |
| `sizeFactor` | setKey (text), diameter (m) | kb (no unit) |
| `surfaceFactor`, `surfaceFactorU`, `surfaceFactorPropagate` | sut (Pa), a (no unit), b (no unit) | ka (no unit) |
| `marinEnduranceLimit` | sePrime (Pa), surface (or null, no unit), size (or null, no unit), load (or null, no unit), temperature (or null, no unit), reliability (or null, no unit), miscellaneous (or null, no unit) | se (Pa), used (no unit) |
| `basquinStrength`, `basquinStrengthU`, `basquinStrengthPropagate` | cycles (no unit), sut (Pa), se (Pa), f (no unit) | strength (Pa) |
| `basquinCycles`, `basquinCyclesU`, `basquinCyclesPropagate` | saReversed (Pa), sut (Pa), se (Pa), f (no unit) | cycles (no unit), noFailure (no unit) |
| `modifiedGoodman`, `modifiedGoodmanU`, `modifiedGoodmanPropagate` | sa (Pa), sm (Pa), se (Pa), sut (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `soderberg`, `soderbergU`, `soderbergPropagate` | sa (Pa), sm (Pa), se (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `gerber`, `gerberU`, `gerberPropagate` | sa (Pa), sm (Pa), se (Pa), sut (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `elliptic`, `ellipticU`, `ellipticPropagate` | sa (Pa), sm (Pa), se (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `langerFirstCycle`, `langerFirstCycleU`, `langerFirstCyclePropagate` | sa (Pa), sm (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) |
| `palmgrenMinerDamage` | applied (list, no unit), toFailure (list, no unit) | damage (no unit) |
| `hertzSphereContact` | force (N), e1 (Pa), nu1 (no unit), d1 (or null, m), e2 (Pa), nu2 (no unit), d2 (or null, m) | a (m), pMax (Pa), approach (m) |
| `hertzCylinderContact` | force (N), e1 (Pa), nu1 (no unit), d1 (or null, m), e2 (Pa), nu2 (no unit), d2 (or null, m), length (m) | b (m), pMax (Pa) |
| `boltStiffness`, `boltStiffnessU`, `boltStiffnessPropagate` | ad (m2), at (m2), e (Pa), lT (m), lD (m) | kb (N/m) |
| `clampedMemberStiffness` | d (m), dW (m), layerThickness (list, m), layerModulus (list, Pa) | km (N/m) |
| `clampedMemberStiffnessWith` | d (m), dW (m), layerThickness (list, m), layerModulus (list, Pa) | km (N/m) |
| `boltedJoint` | kb (N/m), km (N/m), fi (N), p (N), at (m2), sp (Pa), nBolts (no unit) | c (no unit), separationFactor (no unit), boltStress (Pa), proofFactor (no unit), loadFactor (no unit) |
| `boltTorque`, `boltTorqueU`, `boltTorquePropagate` | k (no unit), d (m), force (N) | torque (N m) |
| `helicalSpringDirectShearFactor`, `helicalSpringDirectShearFactorU`, `helicalSpringDirectShearFactorPropagate` | c (no unit) | ks (no unit) |
| `helicalSpringStress`, `helicalSpringStressU`, `helicalSpringStressPropagate` | force (N), dMean (m), d (m) | tau (Pa) |
| `helicalSpringStressK`, `helicalSpringStressKU`, `helicalSpringStressKPropagate` | force (N), dMean (m), d (m), k (no unit) | tau (Pa) |
| `helicalSpringRate`, `helicalSpringRateU`, `helicalSpringRatePropagate` | g (Pa), d (m), dMean (m), na (no unit) | rate (N/m) |
| `helicalSpringActiveCoils` | endType (no unit), nt (no unit) | na (no unit) |
| `helicalSpringSolidLength` | endType (no unit), d (m), nt (no unit) | length (m) |
| `helicalSpringSurgeFrequency` | hold (no unit), g (Pa), d (m), dMean (m), na (no unit), rho (kg/m3) | frequency (Hz) |
| `shaftDiameterDeGoodman`, `shaftDiameterDeGoodmanU`, `shaftDiameterDeGoodmanPropagate` | ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit), n (no unit) | diameter (m) |
| `shaftDiameterDeElliptic`, `shaftDiameterDeEllipticU`, `shaftDiameterDeEllipticPropagate` | ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit), n (no unit) | diameter (m) |
| `shaftSafetyFactorDeGoodman`, `shaftSafetyFactorDeGoodmanU`, `shaftSafetyFactorDeGoodmanPropagate` | d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit) | safetyFactor (no unit) |
| `shaftSafetyFactorDeElliptic`, `shaftSafetyFactorDeEllipticU`, `shaftSafetyFactorDeEllipticPropagate` | d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit) | safetyFactor (no unit) |
| `gearToothBendingStress`, `gearToothBendingStressU`, `gearToothBendingStressPropagate` | wt (N), b (m), m (m), y (no unit), k (no unit) | sigma (Pa) |
| `gearToothContactStress`, `gearToothContactStressU`, `gearToothContactStressPropagate` | wt (N), b (m), d1 (m), d2 (m), pressureAngle (rad), ze (Pa sqrt(m)), k (no unit) | sigma (Pa) |
| `elasticCoefficient`, `elasticCoefficientU`, `elasticCoefficientPropagate` | e1 (Pa), nu1 (no unit), e2 (Pa), nu2 (no unit) | ze (Pa sqrt(m)) |
| `bearingEquivalentRadialLoad`, `bearingEquivalentRadialLoadU`, `bearingEquivalentRadialLoadPropagate` | fr (N), fa (N), x (no unit), y (no unit), v (no unit) | load (N), isFloored (no unit) |
| `bearingL10Life`, `bearingL10LifeU`, `bearingL10LifePropagate` | c10 (N), p (N), exponent (no unit) | life (million revolutions) |
| `bearingL10LifeWith` | kind (no unit), c10 (N), p (N) | life (million revolutions) |
| `bearingL10Hours`, `bearingL10HoursU`, `bearingL10HoursPropagate` | c10 (N), p (N), exponent (no unit), speedRevPerS (no unit) | hours (no unit) |
| `bearingL10HoursWith` | kind (no unit), c10 (N), p (N), speedRevPerS (no unit) | hours (no unit) |
| `fatigueNotchFactor`, `fatigueNotchFactorU`, `fatigueNotchFactorPropagate` | kt (no unit), q (no unit) | kf (no unit) |
| `notchSensitivityPeterson`, `notchSensitivityPetersonU`, `notchSensitivityPetersonPropagate` | r (m), a (m) | q (no unit) |
| `notchSensitivityNeuber`, `notchSensitivityNeuberU`, `notchSensitivityNeuberPropagate` | r (m), rho (m) | q (no unit) |
| `modeIStressIntensity`, `modeIStressIntensityU`, `modeIStressIntensityPropagate` | sigma (Pa), a (m), y (no unit) | k (Pa sqrt(m)) |
| `criticalCrackLength`, `criticalCrackLengthU`, `criticalCrackLengthPropagate` | kic (Pa sqrt(m)), sigma (Pa), y (no unit) | a (m) |
| `parisCToSi`, `parisCToSiU`, `parisCToSiPropagate` | c (no unit), m (no unit) | cSi (no unit) |
| `parisCycles`, `parisCyclesU`, `parisCyclesPropagate` | a0 (m), af (m), deltaSigma (Pa), y (no unit), c (no unit), m (no unit) | cycles (no unit) |
| `parisCyclesWithGeometry` | a0 (m), af (m), deltaSigma (Pa), c (no unit), m (no unit), kic (or null, Pa sqrt(m)), intervals (no unit), y (function of a, no unit) | cycles (no unit) |
| `sinesCriterion`, `sinesCriterionU`, `sinesCriterionPropagate` | tauOctA (Pa), sigmaHMean (Pa), alpha (no unit), beta (Pa) | n (no unit) |
| `crosslandCriterion`, `crosslandCriterionU`, `crosslandCriterionPropagate` | sqrtJ2A (Pa), sigmaHMax (Pa), alpha (no unit), beta (Pa) | n (no unit) |
| `sinesBeta`, `sinesBetaU`, `sinesBetaPropagate` | f (Pa) | beta (Pa) |
| `crosslandAlpha`, `crosslandAlphaU`, `crosslandAlphaPropagate` | t (Pa), f (Pa) | alpha (no unit) |
| `curvedBeamStress` | moment (N m), force (N), area (m2), rC (m), e (m), rI (m), rO (m) | inner (Pa), outer (Pa) |
| `neutralRadiusRectangle`, `neutralRadiusRectangleU`, `neutralRadiusRectanglePropagate` | rI (m), h (m) | r (N m) |
| `neutralRadiusCircle`, `neutralRadiusCircleU`, `neutralRadiusCirclePropagate` | rC (m), radius (m) | r (N m) |
| `neutralRadiusTrapezoid`, `neutralRadiusTrapezoidU`, `neutralRadiusTrapezoidPropagate` | rI (m), h (m), bI (m), bO (m) | r (N m) |
| `neutralRadiusTSection`, `neutralRadiusTSectionU`, `neutralRadiusTSectionPropagate` | rI (m), flangeWidth (m), flangeThickness (m), webThickness (m), webHeight (m) | r (N m) |
| `curvedBeamEccentricityRectangle`, `curvedBeamEccentricityRectangleU`, `curvedBeamEccentricityRectanglePropagate` | rI (m), h (m) | e (m) |
| `curvedBeamEccentricityCircle`, `curvedBeamEccentricityCircleU`, `curvedBeamEccentricityCirclePropagate` | rC (m), radius (m) | e (m) |
| `interferenceFitPressure`, `interferenceFitPressureU`, `interferenceFitPressurePropagate` | delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit) | pressure (Pa) |
| `interferenceFitStresses` | delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit) | pressure (Pa), hubContactHoop (Pa), hubOuterHoop (Pa), shaftContactHoop (Pa), shaftBoreHoop (Pa) |
| `interferenceFitCapacity` | pressure (Pa), mu (no unit), r (m), length (m) | axialForce (N), torque (N m) |
| `filletWeldGroupStress` | welds (list of welds), fx (N), fy (N), fz (N), mx (N m), my (N m), torsion (N m) | centroidX (m), centroidY (m), area (m2), iXx (m4), iYy (m4), iXy (m4), maxStress (Pa), pointX (m), pointY (m), weld (no unit) |
| `powerScrewRaiseTorque`, `powerScrewRaiseTorqueU`, `powerScrewRaiseTorquePropagate` | force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m) | torque (N m) |
| `powerScrewLowerTorque`, `powerScrewLowerTorqueU`, `powerScrewLowerTorquePropagate` | force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m) | torque (N m) |
| `powerScrewEfficiency`, `powerScrewEfficiencyU`, `powerScrewEfficiencyPropagate` | force (N), lead (m), torque (N m) | efficiency (no unit) |
| `powerScrewSelfLocking` | d (m), lead (m), mu (no unit), alpha (rad) | isSelfLocking (no unit) |
| `clutchTorqueUniformWear`, `clutchTorqueUniformWearU`, `clutchTorqueUniformWearPropagate` | faces (no unit), mu (no unit), force (N), rI (m), rO (m) | torque (N m) |
| `clutchTorqueUniformPressure`, `clutchTorqueUniformPressureU`, `clutchTorqueUniformPressurePropagate` | faces (no unit), mu (no unit), force (N), rI (m), rO (m) | torque (N m) |
| `octahedralShearStressBatch` | s1 (list, Pa), s2 (list, Pa), s3 (list, Pa) | a list of values, the first refused element |
| `trescaStressBatch` | s1 (list, Pa), s2 (list, Pa), s3 (list, Pa) | a list of values, the first refused element |
| `helicalSpringStressBatch` | force (list, N), dMean (list, m), d (list, m) | a list of values, the first refused element |
| `helicalSpringRateBatch` | g (list, Pa), d (list, m), dMean (list, m), na (list, no unit) | a list of values, the first refused element |
| `boltTorqueBatch` | k (list, no unit), d (list, m), force (list, N) | a list of values, the first refused element |
| `gearToothBendingStressBatch` | wt (list, N), b (list, m), m (list, m), y (list, no unit), k (list, no unit) | a list of values, the first refused element |
| `enduranceLimitEstimateBatch` | sut (list, Pa) | a list of values, the first refused element |
<!-- functions:end -->

## Release notes

- 0.1.0: the first version. It has the calls of the C library, settings, uncertain numbers and batch calls.
- This package is not in a package index. Install it from the source folder as shown above.
- The C library has no `float` form, so each call uses the PHP type `float` (a C `double`).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
