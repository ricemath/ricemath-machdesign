<!-- user-page -->
# ricemath-machdesign for Go

Machine design formulas for Go: contact pressure of curved bodies, helical springs, bolted joints and plane and 3D stress with the static failure criteria.
Each function gives a value and an error. This version has the modules `spring`, `contact`, `bolt` and `stress`. The other modules are not in the Go library yet (see "What is open").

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

The `U` and `Propagate` forms exist for `HelicalSpringDirectShearFactor`, `HelicalSpringStress`, `HelicalSpringStressK` and `HelicalSpringRate`, and for each function of the modules `bolt` and `stress` that has a number result or a group of results (see below). A `Field` of a `U` result holds either an `Uncertain` or an error of kind `ErrUnavailable` (for example, two equal principal stresses have no derivative).

## Settings

A function that uses a constant of a paper takes settings. `DefaultSettings()` gives the `Settings` record with the defaults of the library (`ConeHalfAngle`, `BearingExponentBall`, `BearingExponentRoller` as `Measured` numbers, and the names of the calibration sets). `Validate()` checks it. The form `ClampedMemberStiffnessWith` takes the settings. Settings from a text, from a file, from the variables `RICEMATH_MACHDESIGN_*`, a default that you set, YAML output and `describe` are not in the Go library yet.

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

When not to use these: springs that buckle, springs that work hot, and Hertz contact with plastic deformation.

## What is open

The modules stress, fatigue, bolt, drive, fracture and joint, the settings calls, and the batch calls are not in the Go library yet.

## Release notes

- Unreleased: the modules `spring` and `contact`, errors with kind and argument, and the `U` and `Propagate` forms of the spring functions.
