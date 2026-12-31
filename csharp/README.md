<!-- user-page -->
# Ricemath.Machdesign

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Machine design formulas for C#: failure criteria, fatigue, contact, bolts, springs, shafts, gears, bearings,
fracture and joints. Each call takes plain numbers and gives plain numbers, or an uncertain result when you give a
number with a standard deviation. The mathematics is the Rust library `ricemath-machdesign`; this assembly calls its
C library, so the results have the same bits. Units are SI (Pa, m, N, rad). The assembly needs .NET 10.

## Install

Add the package. It holds the C library for each platform, so you install no C library and no other package.

```sh
dotnet add package RiceMath.Machdesign
```

Platforms in the package: Linux x64 and arm64 (`linux-x64`, `linux-arm64`), macOS Intel and Apple silicon
(`osx-x64`, `osx-arm64`) and Windows x64 (`win-x64`). The package needs .NET 10.

To build from the source folder instead, you need the .NET 10 SDK and the Rust toolchain.

```sh
cargo build --release -p ricemath-machdesign-capi
dotnet build -c Release csharp/Ricemath.Machdesign
```

Add a project reference to `csharp/Ricemath.Machdesign/Ricemath.Machdesign.csproj`. The assembly finds the C library
(`libricemath_machdesign_capi.so`, `.dylib` or `ricemath_machdesign_capi.dll`) in this order: the file that the variable
`RICEMATH_MACHDESIGN_LIB` names, the folder of the assembly, the folder `runtimes/<rid>/native` of the assembly (the package puts the file there), then the folders `release` and `debug` of `target/`
(or of `CARGO_TARGET_DIR`), the newest first. It reads no other file and installs nothing.

## Example

```csharp
// example
using System;
using System.Globalization;
using Ricemath.Machdesign;

double stress = Machdesign.VonMisesStress(80e6, -20e6, 30e6, 25e6, -10e6, 15e6);
Console.WriteLine(stress.ToString("F1", CultureInfo.InvariantCulture));

// A Measured argument (value and standard deviation) gives an Uncertain result.
Uncertain torque = Machdesign.BoltTorque(0.2, 0.01, new Measured(1e4, 100.0));
Console.WriteLine(torque.Value.ToString("F1", CultureInfo.InvariantCulture) + " " + torque.StdDev.ToString("F2", CultureInfo.InvariantCulture));

// Settings: text of a config file, then one call with these settings.
using Settings settings = Settings.FromYaml("machdesign:\n  endurance_limit:\n    ratio: 0.45\n");
Console.WriteLine(Machdesign.EnduranceLimitEstimate(8.0e8, settings).ToString("F1", CultureInfo.InvariantCulture));

// An error has a kind, an argument and a reason.
try
{
    Machdesign.BoltTorque(0.2, 0.01, -1.0);
}
catch (MachdesignException error)
{
    Console.WriteLine(error.Kind + " " + error.Argument);
}
```

The example prints:

```text
101734949.7
20.0 0.20
360000000.0
OutOfRange force
```

## Errors

Each error is a `MachdesignException` with the properties `Kind`, `Argument` and `Reason`. A config text error also has
`Line`, `Start` and `End` (the bytes of the fault), and `File` when a file was read. `Kind` is a word, for example
`OutOfRange` (a number is outside the range of the formula), `NotFinite` (a number is NaN or infinite), `BadStdDev`,
`BadCorrelation`, `UnknownKey`, `UnknownSet`, `BadNumber` or `BadSyntax`. `Argument` is the name of the argument or the
key of the setting. When a call fails, no setting changes. A correlation matrix of the wrong size throws an
`ArgumentException`.

## Uncertain numbers

Give a `Measured(value, stdDev)` for an argument. A `double` is an exact number (standard deviation 0) and converts to
`Measured` by itself. A call with one or more `Measured` arguments gives an `Uncertain` with `Value`, `StdDev` and
`Warning` (null, or a `Kind` of `near_limit` or `outside_calibration` with the name of the `Input`). The inputs are
independent. For correlated inputs give a square matrix as the last argument, one row for each input in the order
of the arguments:

```csharp
double[,] correlation = { { 1, 0, 0 }, { 0, 1, 0 }, { 0, 0, 1 } };
Uncertain t = Machdesign.BoltTorque(0.2, new Measured(0.01, 0.001), new Measured(1e4, 100.0), correlation);
```

Only the functions that have no settings argument and no enum argument have this form. A standard deviation that is
negative or not finite gives `BadStdDev`.

## Settings

A function that uses a constant of a paper takes an optional last argument `Settings? settings`. `Settings` has:

- `new Settings()`: the defaults.
- `Settings.FromFile(path, baseSettings)`: the section `machdesign` of a config file (`.yml`).
- `Settings.FromYaml(text)` and `Settings.FromEnvText(text)`: the text of a config file or of a `.env` file.
- `Settings.FromEnvironment(variables)`: the variables `RICEMATH_MACHDESIGN_*` (the process variables when `variables` is null).
- `Get(key)`, `Set(key, value, stdDev)`, `SetFraction(key, num, den)` and `SetNamed(key, setKey)`.
- `ApplyYaml`, `ApplyEnvText` and `ApplyEnvironment`: change a `Settings` that exists.
- `Yaml()`: the settings as config text. `Fingerprint()` and `Validate()`. `Copy()`.
- `Describe()` and `DescribeText()`: for each setting the value, standard deviation, unit, citation and origin
  (`default`, `file <path>`, `.env file <path>`, `environment variable <name>` or `program`).
- `Machdesign.SetDefaultSettings(settings)`: the settings that a call without the argument uses. The library keeps a copy.

The order is: defaults, file, variables, then what the program sets. A `Settings` is not safe when two threads change it;
give each thread its own. A call that only reads it is safe. The text parser is the one of the C library. The keys are
in `docs/pages/settings.md` and the calibration sets in `docs/pages/calibrations.md`.

## Functions

The name is the Rust name in PascalCase and each argument is in camelCase. The unit of an argument follows its name
(`Pa`, `m`, `N`, `rad`). A function with more than one result gives a `readonly record struct`, for example
`MohrCircle2dResult`. A result flag such as `out_no_load` is not in the result. A function that gives only a flag
gives a `bool`. `Machdesign.Calibrations()` lists the named calibration sets with their citations.

<!-- functions:start -->
- `BasquinCycles`: Cycles to failure; `no_failure` is 1 when no failure is expected (cycles are then infinity). Units: saReversedPa: Pa; sutPa: Pa; sePa: Pa; f: 1.
- `BasquinStrength`: Fatigue strength at `cycles` (plain call). Units: cycles: 1; sutPa: Pa; sePa: Pa; f: 1.
- `BearingEquivalentRadialLoad`: Equivalent radial load in N; `is_floored` is 1 when the load is raised to `v fr_n` (plain call). Units: frN: N; faN: N; x: 1; y: 1; v: 1.
- `BearingL10Hours`: Rating life in hours (plain call). Units: c10N: N; pN: N; exponent: 1; speedRevPerS: rev/s.
- `BearingL10HoursWith`: Rating life in hours, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Takes `Settings? settings`. Units: kind: kind of rolling bearing; c10N: N; pN: N; speedRevPerS: rev/s.
- `BearingL10Life`: Rating life in 10^6 revolutions (plain call). Units: c10N: N; pN: N; exponent: 1.
- `BearingL10LifeWith`: Rating life in 10^6 revolutions, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*). Takes `Settings? settings`. Units: kind: kind of rolling bearing; c10N: N; pN: N.
- `BoltStiffness`: Stiffness of the bolt in N/m (plain call). Units: adM2: m^2; atM2: m^2; ePa: Pa; lTM: m; lDM: m.
- `BoltTorque`: Tightening torque in N m (plain call). Units: k: 1; dM: m; forceN: N.
- `ClutchTorqueUniformPressure`: Torque of a clutch in N m, uniform pressure (plain call). Units: faces: 1; mu: 1; forceN: N; rIM: m; rOM: m.
- `ClutchTorqueUniformWear`: Torque of a clutch in N m, uniform wear (plain call). Units: faces: 1; mu: 1; forceN: N; rIM: m; rOM: m.
- `CoulombMohrSafetyFactor`: Safety factor of the Coulomb-Mohr theory; `no_load` is 1 when the stress is 0. Units: s1Pa: Pa; s3Pa: Pa; sutPa: Pa; sucPa: Pa.
- `CriticalCrackLength`: Critical crack length in m (plain call). Units: kicPaSqrtM: Pa m^0.5; sigmaPa: Pa; y: 1.
- `CrosslandAlpha`: Coefficient `alpha` of the Crossland criterion from the torsion and bending limits. Units: tPa: Pa; fPa: Pa.
- `CrosslandCriterion`: Safety factor of the Crossland criterion (plain call). Units: sqrtJ2APa: Pa; sigmaHMaxPa: Pa; alpha: 1; betaPa: Pa.
- `CurvedBeamEccentricityCircle`: Eccentricity of a circle in m. Units: rCM: m; radiusM: m.
- `CurvedBeamEccentricityRectangle`: Eccentricity of a rectangle in m. Units: rIM: m; hM: m.
- `CurvedBeamStress`: Stresses at the inner and outer fibre of a curved beam in Pa (plain call). Units: momentNM: N m; forceN: N; areaM2: m^2; rCM: m; eM: m; rIM: m; rOM: m.
- `ElasticCoefficient`: Elastic coefficient of a gear pair in sqrt(Pa) (plain call). Units: e1Pa: Pa; nu1: 1; e2Pa: Pa; nu2: 1.
- `Elliptic`: Safety factor of the elliptic line; `no_load` is 1 when the stress is 0. Units: saPa: Pa; smPa: Pa; sePa: Pa; syPa: Pa.
- `EnduranceLimitEstimate`: Estimate of the endurance limit of a test bar (plain call). Takes `Settings? settings`. Units: sutPa: Pa.
- `FatigueNotchFactor`: Fatigue notch factor (plain call). Units: kt: 1; q: 1.
- `GearToothBendingStress`: Bending stress of a gear tooth in Pa (plain call). Units: wtN: N; bM: m; mM: m; y: 1; k: 1.
- `GearToothContactStress`: Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call). Units: wtN: N; bM: m; d1M: m; d2M: m; pressureAngleRad: rad; zeSqrtPa: Pa^0.5; k: 1.
- `Gerber`: Safety factor of the Gerber line; `no_load` is 1 when the stress is 0. Units: saPa: Pa; smPa: Pa; sePa: Pa; sutPa: Pa.
- `HelicalSpringActiveCoils`: Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*). Units: endType: end type of a helical spring; nt: 1.
- `HelicalSpringDirectShearFactor`: Direct shear factor of a helical spring (plain call). Units: c: 1.
- `HelicalSpringRate`: Spring rate in N/m (plain call). Units: gPa: Pa; dM: m; dMeanM: m; na: 1.
- `HelicalSpringSolidLength`: Solid length in m (`end_type`: RM_MACHDESIGN_END_*). Units: endType: end type of a helical spring; dM: m; nt: 1.
- `HelicalSpringStress`: Shear stress of a helical spring (plain call). Units: forceN: N; dMeanM: m; dM: m.
- `HelicalSpringStressK`: Shear stress of a helical spring with the factor `k` (plain call). Units: forceN: N; dMeanM: m; dM: m; k: 1.
- `HelicalSpringSurgeFrequency`: Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*). Units: hold: how the ends of a spring are held; gPa: Pa; dM: m; dMeanM: m; na: 1; rhoKgPerM3: kg/m^3.
- `InterferenceFitCapacity`: Axial force in N and torque in N m that a press fit holds (plain call). Units: pressurePa: Pa; mu: 1; rM: m; lengthM: m.
- `InterferenceFitPressure`: Pressure of a press fit in Pa (plain call). Units: deltaM: m; rM: m; rIM: m; rOM: m; eIPa: Pa; nuI: 1; eOPa: Pa; nuO: 1.
- `InterferenceFitStresses`: Pressure and hoop stresses of a press fit in Pa (plain call). Units: deltaM: m; rM: m; rIM: m; rOM: m; eIPa: Pa; nuI: 1; eOPa: Pa; nuO: 1.
- `LangerFirstCycle`: Safety factor against first-cycle yield; `no_load` is 1 when the stress is 0. Units: saPa: Pa; smPa: Pa; syPa: Pa.
- `MaxNormalStressSafetyFactor`: Safety factor of the maximum normal stress theory; `no_load` is 1 when the stress is 0. Units: s1Pa: Pa; s3Pa: Pa; sutPa: Pa; sucPa: Pa.
- `ModeIStressIntensity`: Mode I stress intensity in Pa sqrt(m) (plain call). Units: sigmaPa: Pa; aM: m; y: 1.
- `ModifiedGoodman`: Safety factor of the modified Goodman line; `no_load` is 1 when the stress is 0. Units: saPa: Pa; smPa: Pa; sePa: Pa; sutPa: Pa.
- `ModifiedMohrSafetyFactor`: Safety factor of the modified Mohr theory; `no_load` is 1 when the stress is 0. Units: s1Pa: Pa; s3Pa: Pa; sutPa: Pa; sucPa: Pa.
- `MohrCircle2d`: Mohr circle of a plane stress state (plain call). Units: sigmaXPa: Pa; sigmaYPa: Pa; tauXyPa: Pa.
- `NeutralRadiusCircle`: Neutral radius of a circle in m. Units: rCM: m; radiusM: m.
- `NeutralRadiusRectangle`: Neutral radius of a rectangle in m. Units: rIM: m; hM: m.
- `NeutralRadiusTSection`: Neutral radius of a T section in m. Units: rIM: m; flangeWidthM: m; flangeThicknessM: m; webThicknessM: m; webHeightM: m.
- `NeutralRadiusTrapezoid`: Neutral radius of a trapezoid in m. Units: rIM: m; hM: m; bIM: m; bOM: m.
- `NotchSensitivityNeuber`: Notch sensitivity of Neuber (plain call). Units: rM: m; rhoM: m.
- `NotchSensitivityPeterson`: Notch sensitivity of Peterson (plain call). Units: rM: m; aM: m.
- `OctahedralShearStress`: Octahedral shear stress (plain call). Units: s1Pa: Pa; s2Pa: Pa; s3Pa: Pa.
- `ParisCToSi`: Paris coefficient in SI units from mm per cycle and MPa sqrt(m). Units: c: 1; m: 1.
- `ParisCycles`: Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call). Units: a0M: m; afM: m; deltaSigmaPa: Pa; y: 1; c: 1; m: 1.
- `PowerScrewEfficiency`: Efficiency of a power screw. Units: forceN: N; leadM: m; torqueNM: N m.
- `PowerScrewLowerTorque`: Torque to lower the load in N m (plain call). Units: forceN: N; dM: m; leadM: m; mu: 1; alphaRad: rad; collarMu: 1; collarDM: m.
- `PowerScrewRaiseTorque`: Torque to raise the load in N m (plain call). Units: forceN: N; dM: m; leadM: m; mu: 1; alphaRad: rad; collarMu: 1; collarDM: m.
- `PowerScrewSelfLocking`: `is_self_locking` is 1 when the screw is self locking. Units: dM: m; leadM: m; mu: 1; alphaRad: rad.
- `PrincipalStresses3d`: Principal stresses, largest first (plain call). Units: sigmaXxPa: Pa; sigmaYyPa: Pa; sigmaZzPa: Pa; sigmaXyPa: Pa; sigmaYzPa: Pa; sigmaZxPa: Pa.
- `ShaftDiameterDeElliptic`: Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call). Units: maNM: N m; mmNM: N m; taNM: N m; tmNM: N m; sePa: Pa; syPa: Pa; kf: 1; kfs: 1; n: 1.
- `ShaftDiameterDeGoodman`: Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call). Units: maNM: N m; mmNM: N m; taNM: N m; tmNM: N m; sePa: Pa; sutPa: Pa; kf: 1; kfs: 1; n: 1.
- `ShaftSafetyFactorDeElliptic`: Safety factor of a given shaft diameter, elliptic line (plain call). Units: dM: m; maNM: N m; mmNM: N m; taNM: N m; tmNM: N m; sePa: Pa; syPa: Pa; kf: 1; kfs: 1.
- `ShaftSafetyFactorDeGoodman`: Safety factor of a given shaft diameter, Goodman line (plain call). Units: dM: m; maNM: N m; mmNM: N m; taNM: N m; tmNM: N m; sePa: Pa; sutPa: Pa; kf: 1; kfs: 1.
- `SinesBeta`: Coefficient `beta` of the Sines criterion from the bending limit. Units: fPa: Pa.
- `SinesCriterion`: Safety factor of the Sines criterion (plain call). Units: tauOctAPa: Pa; sigmaHMeanPa: Pa; alpha: 1; betaPa: Pa.
- `SizeFactor`: Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET. Units: setKey: key of the calibration set (see `Calibrations()`); diameterM: m.
- `Soderberg`: Safety factor of the Soderberg line; `no_load` is 1 when the stress is 0. Units: saPa: Pa; smPa: Pa; sePa: Pa; syPa: Pa.
- `StressInvariants3d`: The three invariants of a stress tensor (plain call). Units: sigmaXxPa: Pa; sigmaYyPa: Pa; sigmaZzPa: Pa; sigmaXyPa: Pa; sigmaYzPa: Pa; sigmaZxPa: Pa.
- `StressTransform2d`: Stresses on axes turned by `theta_rad` (plain call). Units: sigmaXPa: Pa; sigmaYPa: Pa; tauXyPa: Pa; thetaRad: rad.
- `SurfaceFactor`: Surface factor with the coefficients `a` and `b` (plain call). Units: sutPa: Pa; a: 1; b: 1.
- `TrescaSafetyFactor`: Tresca safety factor; `no_load` is 1 when the stress is 0. Units: s1Pa: Pa; s2Pa: Pa; s3Pa: Pa; syPa: Pa.
- `TrescaStress`: Tresca stress (plain call). Units: s1Pa: Pa; s2Pa: Pa; s3Pa: Pa.
- `VonMisesSafetyFactor`: Von Mises safety factor; `no_load` is 1 when the stress is 0 (the factor is then infinity). Units: sigmaXxPa: Pa; sigmaYyPa: Pa; sigmaZzPa: Pa; sigmaXyPa: Pa; sigmaYzPa: Pa; sigmaZxPa: Pa; syPa: Pa.
- `VonMisesStress`: Von Mises stress (plain call). Units: sigmaXxPa: Pa; sigmaYyPa: Pa; sigmaZzPa: Pa; sigmaXyPa: Pa; sigmaYzPa: Pa; sigmaZxPa: Pa.

These functions take arrays, a callback or a structure and are not in this assembly yet: `BoltedJoint`, `ClampedMemberStiffness`, `ClampedMemberStiffnessWith`, `FilletWeldGroupStress`, `HertzCylinderContact`, `HertzSphereContact`, `MarinEnduranceLimit`, `PalmgrenMinerDamage`, `ParisCyclesWithGeometry`.
<!-- functions:end -->

## Release notes

- 0.1.0: first version. All functions with plain `double` arguments, the form with `Measured` arguments, `Settings`
  and `MachdesignException`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
