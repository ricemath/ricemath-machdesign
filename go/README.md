<!-- user-page -->
# ricemath-machdesign for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Machine design formulas for Go: contact pressure of curved bodies, helical springs, bolted joints, curved beams, press fits, welds, power screws, clutches, plane and 3D stress with the static failure criteria, shafts, gears, rolling bearings, notch factors, crack growth, multiaxial fatigue, and fatigue life and safety factors.
Each function gives a value and an error. This version has the modules `spring`, `contact`, `bolt`, `stress`, `fatigue`, `drive`, `fracture` and `joint`. Settings accept YAML text and expose metadata, numeric access and reproducible fingerprints; see Settings.

The library uses the Go standard library only. It has no cgo code. All units are SI: m, kg, s, N, Pa, rad, K.

## Install

Use the source folder. In your own module, add a `replace` line that points to the `go/` folder of this source tree:

```
require github.com/ricemath/ricemath-machdesign/go v0.0.0
replace github.com/ricemath/ricemath-machdesign/go => /path/to/ricemath-machdesign/go
```

Go 1.24 or newer is needed.

## Example

```go
// Command readme is the example of go/README.md.
package main

import (
	"errors"
	"fmt"

	machdesign "github.com/ricemath/ricemath-machdesign/go"
)

func main() {
	tau, err := machdesign.HelicalSpringStress(100, 0.016, 0.002)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("shear stress: %.4g Pa\n", tau)

	force, _ := machdesign.NewMeasured(100, 2)
	u, err := machdesign.HelicalSpringStressU(force, machdesign.Exact(0.016), machdesign.Exact(0.002))
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("with uncertainty: %.4g +/- %.3g Pa\n", u.Value, u.StdDev)

	_, err = machdesign.HelicalSpringStress(100, 0, 0.002)
	var e *machdesign.Error
	if errors.As(err, &e) {
		fmt.Printf("error: %v (kind %v, argument %s, out of range %t)\n",
			err, e.Kind, e.Argument, errors.Is(err, machdesign.ErrOutOfRange))
	}
}
```

Output:

```text
shear stress: 5.411e+08 Pa
with uncertainty: 5.411e+08 +/- 1.08e+07 Pa
error: argument `d_mean` is outside its range (kind OutOfRange, argument d_mean, out of range true)
```

## How to read an error

Each function gives `(value, error)`. When the error is not `nil`, ignore the value. The error is a `*machdesign.Error`:

- `errors.Is(err, machdesign.ErrOutOfRange)` tests the kind. The other kinds are `ErrNotFinite`, `ErrBadSetting`, `ErrBadStdDev`, `ErrBadCorrelation` and `ErrUnavailable`.
- `errors.As(err, &e)` with `var e *machdesign.Error` gives `e.Kind`, `e.Argument` (the name of the input that caused the error) and `e.Reason`.

`OutOfRange` means that the input is outside the range where the formula holds. `NotFinite` means that an input or the result is NaN or infinite.

## How to give an uncertainty

Make a number with a standard deviation with `machdesign.NewMeasured(value, stdDev)`. The standard deviation must be finite and not negative. `machdesign.Exact(value)` has a standard deviation of 0.

- A function with the end `U` takes `Measured` inputs and treats them as independent. It gives an `Uncertain` result: `Value`, `StdDev` and `Warning` (`nil` when there is no note).
- A function with the end `Propagate` takes arrays `values` and `stdDevs` in the order of the inputs, and a correlation matrix (`[][]float64`, `nil` for independent inputs). It gives the `Output` and the `Gradient` (the derivative of the result for each input).
- A correlation matrix must be square, symmetric, with 1 on the diagonal and positive semidefinite; if not, the error is `ErrBadCorrelation`.

The `U` and `Propagate` forms exist for `HelicalSpringDirectShearFactor`, `HelicalSpringStress`, `HelicalSpringStressK` and `HelicalSpringRate`, and for each function of the modules `bolt`, `stress`, `drive`, `fracture` and `joint` that has a number result or a group of results (see below). A `Field` of a `U` result holds either an `Uncertain` or an error of kind `ErrUnavailable` (for example, two equal principal stresses have no derivative).

## Settings

`DefaultSettings()` gives a value of type `Settings` with the library defaults. Numeric fields are `Measured` values; set fields hold their calibration names. Copies of settings are independent.

- `s.Get(key)` returns `(Measured, error)` for a numeric key; `key_sd` reads its standard deviation.
- `s.Set(key, value)` sets a `Measured` value. Use `Exact(value)` for zero uncertainty.
- `s.SetFraction(key, numerator, denominator)` sets an exact fraction. The denominator must be positive; both integers must be at most 2^53 in magnitude.
- `s.SetNamed(key, setName)` selects a named set and resets its coefficients. A set name from another field is rejected.
- `s.ApplyYaml(text)` reads the `machdesign:` section and returns `(appliedCount, error)`. It accepts nested set fields, decimal numbers and fractions. An error leaves the settings unchanged.
- `s.Validate()` checks every numeric value, uncertainty and set name.
- `s.Yaml()` writes all settings with citations. Applying this text to defaults reproduces the same settings.
- `s.Fingerprint()` returns the same 64-bit FNV-1a identifier as the Rust core for the same settings text. It is an identifier for reproducibility.
- `DescribeSettings()` returns a fresh slice of `SettingInfo` records: `Key`, `Unit`, `Citation`, `Locator`, `Exact` and `Text`. `len(DescribeSettings())` is the number of records.

Configuration faults are `*ConfigError` values with `Kind`, `Line`, `Start` and `End`. Lines start at 1; byte spans are zero-based and end-exclusive. Direct setters use line 0. File and environment access belong to the caller.

Pass settings explicitly to `ClampedMemberStiffnessWith`, `EnduranceLimitEstimateWith` and the bearing `With` calls. Changed endurance coefficients are used by `EnduranceLimitEstimateWith`. The package keeps no implicit default settings.

## Functions

Module `contact` (a diameter is a pointer: `nil` means a flat surface, a negative value means a concave surface):

- `HertzSphereContact(force, e1, nu1, d1, e2, nu2, d2)`: the contact circle radius `A` (m), the peak pressure `PMax` (Pa) and the `Approach` (m). `force` in N, `e1` and `e2` in Pa, `nu1` and `nu2` Poisson ratios (above -1, up to 0.5), `d1` and `d2` diameters in m.
- `HertzCylinderContact(force, e1, nu1, d1, e2, nu2, d2, length)`: the half width `B` (m) and the peak pressure `PMax` (Pa) of a line contact. `length` in m, above 0.

Module `spring`:

- `HelicalSpringDirectShearFactor(c)`: the direct shear factor `K = (2 C + 1) / (2 C)`, with `C = D / d` above 0. No unit.
- `HelicalSpringStress(force, dMean, d)`: shear stress in Pa with the direct shear factor. `force` in N, `dMean` and `d` in m.
- `HelicalSpringStressK(force, dMean, d, k)`: shear stress in Pa with a factor `k` that you give (above 0).
- `HelicalSpringRate(g, d, dMean, na)`: spring rate in N/m. `g` in Pa, `d` and `dMean` in m, `na` active coils.
- `HelicalSpringActiveCoils(end, nt)`: active coils from the total coils `nt` and the form of the ends (`EndPlain`, `EndPlainGround`, `EndSquared`, `EndSquaredGround`).
- `HelicalSpringSolidLength(end, d, nt)`: solid length in m.
- `HelicalSpringSurgeFrequency(hold, g, d, dMean, na, rho)`: surge frequency in Hz. `hold` is `HoldBothHeld` or `HoldOneFree`; `rho` in kg/m^3.

Module `bolt` (SI units: N, m, m^2, N/m, Pa):

- `BoltStiffness(ad, at, e, lT, lD)`: bolt stiffness `Ad At E / (Ad lT + At lD)` in N/m. `ad` and `at` (shank and thread area) in m^2, `e` in Pa, `lT` and `lD` (threaded and shank length of the grip) in m, not negative and not both 0.
- `ClampedMemberStiffness(d, dW, layers)` and `ClampedMemberStiffnessWith(settings, d, dW, layers)`: stiffness of the clamped members in N/m (cones that start at both ends and meet in the middle; the half angle is `ConeHalfAngle` of the settings). `d` and `dW` (washer face, above `d`) in m; `layers` is 1 to 8 `Layer{Thickness, E}` values (m, Pa).
- `BoltedJoint(kb, km, fi, p, at, sp, nBolts)`: the joint constant `C`, the `SeparationFactor`, the `BoltStress` (Pa), the `ProofFactor` and the `LoadFactor`. `kb` and `km` in N/m, `fi` (preload) and `p` (outside load, shared by `nBolts` bolts) in N, `at` in m^2, `sp` (proof strength) in Pa. With `p` = 0 the two factors are infinite and the `Propagate` form gives `ErrUnavailable`.
- `BoltTorque(k, d, force)`: tightening torque `K d F` in N m. `k` no unit, `d` in m, `force` in N, all above 0.

Module `stress` (stresses in Pa, angles in rad; a tensor is `StressTensor3D{XX, YY, ZZ, XY, YZ, ZX}`):

- `StressTransform2D(sigmaX, sigmaY, tauXY, theta)`: the stresses `SigmaX`, `SigmaY` and `Tau` on a plane turned by `theta`.
- `MohrCircle2D(sigmaX, sigmaY, tauXY)`: `Centre`, `Radius`, `Sigma1`, `Sigma2`, `TauMax` and `ThetaP` (0 when the radius is 0).
- `StressInvariants3D(tensor)`: the invariants `I1`, `I2` and `I3`.
- `PrincipalStresses3D(tensor)`: the three principal stresses, largest first.
- `OctahedralShearStress(s1, s2, s3)`, `VonMisesStress(tensor)` and `TrescaStress(s1, s2, s3)`: equivalent stresses (the Tresca stress takes the three stresses in any order).
- `VonMisesSafetyFactor(tensor, sy)` and `TrescaSafetyFactor(s1, s2, s3, sy)`: `sy` divided by the equivalent stress. `sy` above 0. The result is a `SafetyFactor` with `NoLoad` true when the load is 0.
- `MaxNormalStressSafetyFactor(s1, s3, sut, suc)`, `CoulombMohrSafetyFactor(s1, s3, sut, suc)` and `ModifiedMohrSafetyFactor(s1, s3, sut, suc)`: safety factors of the static criteria. `s1` is not below `s3`; `sut` and `suc` (strengths in tension and compression) are above 0, and for the modified Mohr criterion `suc` is not below `sut`.

Module `fatigue` (stresses in Pa, diameters in m; `sa` is the alternating stress, `sm` the mean stress, `se` the corrected endurance limit; each function also has the `U` and `Propagate` forms except `EnduranceLimitEstimateWith`):

- `EnduranceLimitEstimate(sut)` and `EnduranceLimitEstimateWith(settings, sut)`: `Se'` in Pa, 0.5 `sut` up to 1400 MPa, else 700 MPa (set `nasa_rp1123_endurance`). `sut` above 0. The `U` and `Propagate` forms take the settings as the first argument.
- `SizeFactor(set, diameter)`: the size factor `kb` (no unit) for a diameter above 0 and at most 0.25 m. `set` is `SizeFactorNASARP1123` or `SizeFactorByKey("nasa_rp1123")`.
- `SurfaceFactor(sut, a, b)`: `a (sut in MPa)^b`, at most 1. `a` above 0; `a` and `b` have no default.
- `MarinEnduranceLimit(sePrime, factors)`: `sePrime` (Pa) times the factors of `MarinFactors` that are not `nil` (each above 0 and at most 1.5). The result `Marin` has `Value` and `Used` (names in `MarinNames`). The `U` form takes `[6]*Measured`; the `Propagate` form takes the seven inputs and `used`.
- `BasquinStrength(cycles, sut, se, f)`: the strength in Pa on the Basquin line for 10^3 to 10^6 cycles. `f` (0.5 to 1) has no default.
- `BasquinCycles(saReversed, sut, se, f)`: the cycles to failure as `Life{Cycles}`; a stress below `se` gives `NoFailureExpected` true (the `U` and `Propagate` forms give `ErrUnavailable`).
- `ModifiedGoodman(sa, sm, se, sut)`, `Soderberg(sa, sm, se, sy)`, `Gerber(sa, sm, se, sut)` and `Elliptic(sa, sm, se, sy)`: the safety factor of each line as a `SafetyFactor`. A mean stress below 0 counts as 0. No stress gives `NoLoad` true.
- `LangerFirstCycle(sa, sm, sy)`: `sy / (sa + |sm|)`, the safety factor against yield in the first cycle.
- `PalmgrenMinerDamage(applied, toFailure)`: `sum n_i / N_i` for two lists of the same length (the `U` form takes lists of `Measured`).

Module `drive` (moments in N m, stresses in Pa, lengths in m, loads in N, angles in rad, speed in 1/s):

- `ShaftDiameterDeGoodman(ma, mm, ta, tm, se, sut, kf, kfs, n)` and `ShaftDiameterDeElliptic(ma, mm, ta, tm, se, sy, kf, kfs, n)`: the diameter in m of a solid round shaft (distortion energy; Goodman line or elliptic line). `ma`, `mm` (bending) and `ta`, `tm` (torsion) are alternating and mean moments; `se` (endurance limit), `sut` (tensile strength) and `sy` (yield strength) in Pa; `kf`, `kfs` and `n` above 0. Four loads of 0 give `ErrOutOfRange` with the argument `loads`.
- `ShaftSafetyFactorDeGoodman(d, ma, mm, ta, tm, se, sut, kf, kfs)` and `ShaftSafetyFactorDeElliptic(d, ma, mm, ta, tm, se, sy, kf, kfs)`: the safety factor of a given diameter `d` in m (above 0).
- `GearToothBendingStress(wt, b, m, y, k)`: Lewis stress `k Wt / (b m Y)` in Pa. `wt` in N, `b` and `m` in m; `y` (form factor) and `k` (load factors) are arguments; all above 0.
- `GearToothContactStress(wt, b, d1, d2, pressureAngle, ze, k)`: Hertz stress in Pa at the pitch point of two spur gears. `d1` and `d2` pitch diameters in m (an internal gear has a negative `d2`), `pressureAngle` in rad (above 0, below pi/2), `ze` in sqrt(Pa).
- `ElasticCoefficient(e1, nu1, e2, nu2)`: `ZE` in sqrt(Pa). `e1` and `e2` in Pa, `nu1` and `nu2` above -1 and up to 0.5.
- `BearingEquivalentRadialLoad(fr, fa, x, y, v)`: the `Load` in N, `X V Fr + Y Fa` but not below `V Fr`; `Floored` is true when `V Fr` was used. `fr`, `fa`, `x`, `y` at least 0, `v` above 0. The `U` and `Propagate` results carry the warning `WarningNearLimit` near the lower bound.
- `BearingL10Life(c10, p, exponent)`: rating life `(C/P)^a` in millions of revolutions. `c10` and `p` in N, all above 0.
- `BearingL10Hours(c10, p, exponent, speed)`: life in hours; `speed` in 1/s, above 0.
- `BearingExponent(settings, kind)`, `BearingL10LifeWith(settings, kind, c10, p)`, `BearingL10LifeWithU(settings, kind, c10, p)` and `BearingL10HoursWith(settings, kind, c10, p, speed)`: the same with the exponent of the settings. `kind` is `BearingBall` (3) or `BearingRoller` (10/3). A value outside 3 to 4 gives `ErrBadSetting`.

Module `fracture` (stresses in Pa, lengths in m, stress intensity in Pa sqrt(m)):

- `FatigueNotchFactor(kt, q)`: `Kf = 1 + q (Kt - 1)`. `kt` at least 1, `q` from 0 to 1.
- `NotchSensitivityPeterson(r, a)` and `NotchSensitivityNeuber(r, rho)`: the notch sensitivity `q`. `r` the notch radius in m (above 0); `a` and `rho` are lengths of the material in m (at least 0) that you give.
- `ModeIStressIntensity(sigma, a, y)`: `Y sigma sqrt(pi a)`. `CriticalCrackLength(kic, sigma, y)`: `(KIc/(Y sigma))^2/pi` in m. All above 0.
- `ParisCToSi(c, m)`: converts `C` from mm per cycle and MPa sqrt(m) to m per cycle and Pa sqrt(m).
- `ParisCycles(a0, af, deltaSigma, y, c, m)`: cycles from `a0` to `af` (above `a0`, in m) for `da/dN = C dK^m` with a constant `y`; stable near `m` = 2.
- `ParisCyclesWithGeometry(a0, af, deltaSigma, c, m, kic, intervals, y)`: cycles with a geometry factor `y(a)` (a Go function of the crack length). `kic` is a pointer: when it is not `nil`, an `af` at or above the critical length is refused. `intervals` is above 0. This function has the plain call only.
- `SinesCriterion(tauOctA, sigmaHMean, alpha, beta)` and `CrosslandCriterion(sqrtJ2A, sigmaHMax, alpha, beta)`: safety factors of the two multiaxial fatigue criteria; `beta` above 0. `SinesBeta(f)` and `CrosslandAlpha(t, f)` give the coefficients from the bending limit `f` and the torsion limit `t` (Pa).

Module `joint` (SI units: N, N m, m, m^2, Pa, rad; each function has the `U` and `Propagate` forms except `FilletWeldGroupStress` and `PowerScrewSelfLocking`):

- `CurvedBeamStress(moment, force, area, rC, e, rI, rO)`: the stresses `Inner` and `Outer` (Pa) at the inner and outer fibre of a curved beam. `moment` in N m, `force` in N, `area` in m^2, `rC` (centroid radius), `e` (eccentricity), `rI` and `rO` in m.
- `NeutralRadiusRectangle(rI, h)`, `NeutralRadiusCircle(rC, radius)`, `NeutralRadiusTrapezoid(rI, h, bI, bO)` and `NeutralRadiusTSection(rI, flangeWidth, flangeThickness, webThickness, webHeight)`: the neutral radius in m of a curved beam of that section (the flange of the T is at the inner fibre). All lengths in m.
- `CurvedBeamEccentricityRectangle(rI, h)` and `CurvedBeamEccentricityCircle(rC, radius)`: the eccentricity `e = rC - rN` in m.
- `InterferenceFitPressure(delta, r, rI, rO, eI, nuI, eO, nuO)`: the contact pressure of a press fit in Pa. `delta` (radial interference), `r` (contact radius), `rI` (bore of the shaft, 0 for a solid shaft) and `rO` (outer radius of the hub) in m, `eI` and `eO` in Pa, `nuI` and `nuO` Poisson ratios.
- `InterferenceFitStresses(...)`: the same inputs; the `Pressure`, `HubContactHoop`, `HubOuterHoop`, `ShaftContactHoop` and `ShaftBoreHoop` stresses in Pa.
- `InterferenceFitCapacity(pressure, mu, r, length)`: the `AxialForce` (N) and the `Torque` (N m) that the fit carries. `pressure` in Pa, `mu` no unit, `r` and `length` in m.
- `FilletWeldGroupStress(welds, force, moment, torsion)`: the largest stress (`MaxStress`, Pa) at the ends of a group of straight fillet welds, with the centroid, the area and the second moments. A `Weld` is `{X1, Y1, X2, Y2, Leg}` in m; `force` is `[3]float64` in N, `moment` is `[2]float64` and `torsion` in N m.
- `PowerScrewRaiseTorque(force, d, lead, mu, alpha, collarMu, collarD)` and `PowerScrewLowerTorque(...)`: the torque in N m to raise or lower the load (a negative lowering torque means that the screw overhauls). `force` in N, `d` and `lead` in m, `mu` and `collarMu` no unit, `alpha` (thread half angle) in rad, `collarD` in m.
- `PowerScrewEfficiency(force, lead, torque)`: the efficiency (no unit).
- `PowerScrewSelfLocking(d, lead, mu, alpha)`: true when the screw holds its load.
- `ClutchTorqueUniformWear(faces, mu, force, rI, rO)` and `ClutchTorqueUniformPressure(...)`: the torque in N m of a disc clutch. `faces` is the number of friction faces, `force` in N, `rI` and `rO` in m.

When not to use these: gear or bearing choice for a product (use the full standard and the data of the maker), springs that buckle, springs that work hot, Hertz contact with plastic deformation, a joint with a soft gasket or a joint that slips, and a ductile material with a brittle criterion or the reverse.

Batch calls take one slice for each input and write into the caller's `out` slice. Every result has the same bits as its scalar call. All slices must have the same length; empty slices succeed. A `*LengthMismatchError` names the first input with a different length and gives `Expected` (the output length) and `Found` (the input length); it writes nothing. Use `errors.Is(err, machdesign.ErrLengthMismatch)` to check this kind.

An invalid element is filled with NaN, and the batch continues. A `*BatchElementError` reports the first invalid element's zero-based `Index` and wraps its scalar error, so `errors.Is` and `errors.As` work as for a scalar call. Inputs and output must not overlap in memory.

| Batch function (returns `error`) | Scalar function |
|---|---|
| `OctahedralShearStressBatch(s1, s2, s3, out)` | `OctahedralShearStress` |
| `TrescaStressBatch(s1, s2, s3, out)` | `TrescaStress` |
| `HelicalSpringStressBatch(force, dMean, d, out)` | `HelicalSpringStress` |
| `HelicalSpringRateBatch(g, d, dMean, na, out)` | `HelicalSpringRate` |
| `BoltTorqueBatch(k, d, force, out)` | `BoltTorque` |
| `GearToothBendingStressBatch(wt, b, m, y, k, out)` | `GearToothBendingStress` |
| `EnduranceLimitEstimateBatch(settings, sut, out)` | `EnduranceLimitEstimateWith` |

`EnduranceLimitEstimateBatch` takes a `Settings` value; use `DefaultSettings()` for the plain scalar defaults. Invalid settings give NaN for each element and report the first element's `ErrBadSetting`. An empty batch evaluates no elements and succeeds even with invalid settings.

## What is open

Settings from a text, a file or the environment, YAML output and `describe` are not in the Go library yet.

## Release notes

- Unreleased: the modules `spring`, `contact`, `bolt`, `stress`, `fatigue`, `drive`, `fracture` and `joint`, errors with kind and argument, the settings record, the `U` and `Propagate` forms, and seven batch calls with caller-provided output slices.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
