<!-- user-page -->
# machdesign for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Machine design formulas for Visual Basic (VB.NET): failure criteria, fatigue, contact, bolts, springs, shafts, gears,
bearings, fracture and joints. A Visual Basic program calls the C# assembly `Ricemath.Machdesign`, which calls the C
library of the Rust library `ricemath-machdesign`. The results have the same bits as in the other languages. Units are
SI (Pa, m, N, rad). The page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: use the page
[Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md).

## Install

You need the .NET 10 SDK and the Rust toolchain. Build the C library, then add a project reference to the C# assembly:

```sh
cargo build --release -p ricemath-machdesign-capi
```

```xml
<ItemGroup>
  <ProjectReference Include="csharp/Ricemath.Machdesign/Ricemath.Machdesign.csproj" />
</ItemGroup>
```

Set the variable `RICEMATH_MACHDESIGN_LIB` to the built C library (`libricemath_machdesign_capi.so`, `.dylib` or
`ricemath_machdesign_capi.dll`). Without it, the assembly looks in the folder of the assembly and in `target/release`.

## Example

```vb
' example
Imports System
Imports System.Globalization
Imports Ricemath.Machdesign

Module Program
    Sub Main()
        Dim stress As Double = Machdesign.VonMisesStress(80.0E6, -20.0E6, 30.0E6, 25.0E6, -10.0E6, 15.0E6)
        Console.WriteLine(stress.ToString("F1", CultureInfo.InvariantCulture))

        ' A Measured argument (value and standard deviation) gives an Uncertain result.
        Dim torque As Uncertain = Machdesign.BoltTorque(0.2, 0.01, New Measured(10000.0, 100.0))
        Console.WriteLine(torque.Value.ToString("F1", CultureInfo.InvariantCulture) & " " & torque.StdDev.ToString("F2", CultureInfo.InvariantCulture))

        ' An error has a kind, an argument and a reason.
        Try
            Machdesign.BoltTorque(0.2, 0.01, -1.0)
        Catch failure As MachdesignException
            Console.WriteLine(failure.Kind & " " & failure.Argument)
        End Try
    End Sub
End Module
```

The example prints:

```text
101734949.7
20.0 0.20
OutOfRange force
```

## Errors

Each error is a `MachdesignException` with the properties `Kind`, `Argument` and `Reason`. Use `Try` and `Catch` to read
them. `Kind` is a word, for example `OutOfRange` (a number is outside the range of the formula), `NotFinite` (a number is
NaN or infinite), `BadStdDev` or `BadCorrelation`. `Argument` is the name of the argument. A correlation matrix of the
wrong size throws an `ArgumentException`.

## Numbers with a standard deviation

Give a `Measured(value, stdDev)` for an argument. A `Double` is an exact number (standard deviation 0). A call with a
`Measured` argument gives an `Uncertain` with `Value`, `StdDev` and `Warning`. `Warning` is `Nothing`, or a note with a
`Kind` of `near_limit` or `outside_calibration` and the name of the `Input`. The inputs are independent. For correlated
inputs give a square `Double(,)` matrix as the last argument, one row for each input. A standard deviation that is
negative or not finite gives `BadStdDev`.

## Functions

The name is the Rust name in PascalCase and each argument is in camelCase. The unit of an argument follows its name.
A function with more than one result gives a structure, for example `Machdesign.MohrCircle2dResult`. The page
[C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) has the settings.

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

These functions take arrays, a callback or a structure and are not in this assembly yet, so not in Visual Basic: `BoltedJoint`, `ClampedMemberStiffness`, `ClampedMemberStiffnessWith`, `FilletWeldGroupStress`, `HertzCylinderContact`, `HertzSphereContact`, `MarinEnduranceLimit`, `PalmgrenMinerDamage`, `ParisCyclesWithGeometry`.
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
