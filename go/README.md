<!-- user-page -->
# ricemath-machdesign for Go

Machine design formulas in SI units. This Go package gives the same results as the Rust crate. It uses only the Go
standard library. It has no cgo.

Status: this release has the helical spring, Hertz contact, bolt and fracture modules (without `clamped_member_stiffness`, `paris_cycles` and `paris_cycles_with_geometry`). The stress, fatigue, drive and joint modules and the settings are not in the Go package yet.

## Install

Use the source folder. In your own module, add:

```
go mod edit -require github.com/ricemath/ricemath-machdesign/go@v0.0.0
go mod edit -replace github.com/ricemath/ricemath-machdesign/go=/path/to/this/repository/go
```

Go 1.24 or later is needed.

## Example

```go
tau, _ := machdesign.HelicalSpringStress(100, 0.016, 0.002)
fmt.Printf("stress: %.4e Pa\n", tau)

_, err := machdesign.HelicalSpringStress(100, 0.016, 0)
var e *machdesign.Error
if errors.As(err, &e) {
	fmt.Println("error:", e.Kind, e.Name, "|", err)
}

u, _ := machdesign.HelicalSpringStressU(machdesign.Exact(100), machdesign.Exact(0.016),
	machdesign.Measured{Value: 0.002, StdDev: 0.00001})
fmt.Printf("uncertain: %.4e +/- %.2e Pa\n", u.Value, u.StdDev)
```

Output:

```
stress: 5.4113e+08 Pa
error: out_of_range d | argument `d` is outside its range
uncertain: 5.4113e+08 +/- 7.96e+06 Pa
```

The full program is `examples/spring/main.go`.

## Errors

Each function gives a value and an error. A plain error is `*machdesign.Error` with `Kind` and `Name` (the argument).
The kinds are `out_of_range`, `not_finite` and `bad_setting`. Use `errors.Is(err, machdesign.ErrOutOfRange)` to test
the kind, and `errors.As` to read the name.

## Uncertainty

Give each number as `machdesign.Measured{Value, StdDev}`, or `machdesign.Exact(x)` when it has no uncertainty, and call
the function with the suffix `U`. The result has `Value`, `StdDev` and `Warning`. For correlated inputs, call the
function with the suffix `Propagate`: it takes the values, the standard deviations and a correlation matrix (or nil),
and gives the output and the gradient. A bad standard deviation gives `ErrBadStdDev`. A bad matrix gives `ErrBadCorrelation`.

## Settings

The spring functions use no constant of a paper, so they have no settings argument. Settings (defaults, file,
`RICEMATH_MACHDESIGN_*` variables, YAML and describe) are not in this release.

## Functions

Lengths are in m, forces in N, stresses and moduli in Pa, density in kg/m^3, frequency in Hz.

| Function | Inputs | Result |
|---|---|---|
| `HelicalSpringDirectShearFactor(c)` | `c` = D / d, above 0 | factor K (no unit) |
| `HelicalSpringStress(force, dMean, d)` | force N; mean coil diameter and wire diameter m, above 0 | shear stress, Pa |
| `HelicalSpringStressK(force, dMean, d, k)` | as above, and the factor `k` above 0 | shear stress, Pa |
| `HelicalSpringRate(g, d, dMean, na)` | shear modulus Pa; diameters m; active coils | rate, N/m |
| `HelicalSpringActiveCoils(end, nt)` | end form; total coils | active coils |
| `HelicalSpringSolidLength(end, d, nt)` | end form; wire diameter m; total coils | solid length, m |
| `HelicalSpringSurgeFrequency(hold, g, d, dMean, na, rho)` | hold form; as above; density kg/m^3 | frequency, Hz |
| `FatigueNotchFactor(kt, q)` | `kt` at least 1; `q` from 0 to 1 | Kf = 1 + q (Kt - 1), no unit |
| `NotchSensitivityPeterson(r, a)` | notch radius `r` m above 0; material length `a` m, 0 or more | q from 0 to 1 |
| `NotchSensitivityNeuber(r, rho)` | notch radius `r` m above 0; material length `rho` m, 0 or more | q from 0 to 1 |
| `ModeIStressIntensity(sigma, a, y)` | stress Pa; crack length m; geometry factor; all above 0 | K, Pa sqrt(m) |
| `CriticalCrackLength(kic, sigma, y)` | toughness Pa sqrt(m); stress Pa; geometry factor; all above 0 | crack length, m |
| `ParisCToSI(c, m)` | `c` in mm per cycle and MPa sqrt(m), above 0; exponent `m` | `c` in SI units |
| `SinesCriterion(tauOctA, sigmaHMean, alpha, beta)` | stresses Pa; `alpha`; `beta` above 0 | safety factor |
| `CrosslandCriterion(sqrtJ2A, sigmaHMax, alpha, beta)` | stresses Pa; `alpha`; `beta` above 0 | safety factor |
| `SinesBeta(f)` | bending limit Pa, above 0 | coefficient `beta`, Pa |
| `CrosslandAlpha(t, f)` | torsion limit `t` and bending limit `f`, Pa, above 0 | coefficient `alpha` |

The spring functions up to `HelicalSpringRate`, and all the fracture functions, have the forms `U` and `Propagate`.

## Release notes

- First release: errors, uncertain numbers, the helical spring module and the fracture module (without the Paris cycle functions).
