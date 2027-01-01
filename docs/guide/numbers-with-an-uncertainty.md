# Numbers with an uncertainty

Start with the plain call. It takes numbers and gives one number.
`helical_spring_stress` turns a spring force, a mean coil diameter and a wire diameter into a shear stress in Pa.
Every length is in m and the force is in N.

## Without uncertainty nothing changes

The plain call does not change when you use this library only with plain numbers.
You do not need `std_dev` and you do not need a new type.
The uncertain form is a second call with the suffix `_u`. It is there when you want to know how far a result may be wrong.

## What this library has

This library has the first form: a call with one standard deviation for each input.
You give each input as a `Measured` number (a value and its `std_dev`), and the result holds its own `std_dev`.
It has no form with an array of standard deviations beside the data.

Use it when an input comes from a measurement or from a tolerance, and you want the spread of the result.

`std_dev` is the standard deviation of an input: a typical size of its error, in the unit of the input.
About two thirds of the real values lie within one `std_dev` of the stated value.
A `std_dev` of 0 is an exact number. Make one with `Measured::exact(value)`.
When all inputs are exact, the result has `std_dev` 0.

## Example

A spring carries 100 N with a standard deviation of 2 N.
The coil diameter 0.02 m and the wire diameter 0.002 m are exact.
The plain call and the uncertain call are side by side.
The value of the uncertain result is the value of the plain result.

<!-- examples -->
```rust
use ricemath_machdesign::spring::{helical_spring_stress, helical_spring_stress_u};
use ricemath_machdesign::Measured;

fn main() -> Result<(), String> {
    let plain = helical_spring_stress(100.0, 0.02, 0.002).map_err(|e| e.to_string())?;
    println!("{plain:.1} Pa");
    let force = Measured::new(100.0, 2.0).map_err(|e| e.to_string())?;
    let exact = Measured::exact(0.02);
    let wire = Measured::exact(0.002);
    let r = helical_spring_stress_u(force, exact, wire).map_err(|e| e.to_string())?;
    println!("{:.1} Pa, std_dev {:.1} Pa", r.value, r.std_dev);
    Ok(())
}
```

```text
668450761.0 Pa
668450761.0 Pa, std_dev 13369015.2 Pa
```

```python
from pyrmathmachdesign import Measured, helical_spring_stress

plain = helical_spring_stress(100.0, 0.02, 0.002)
print(f"{plain:.1f} Pa")
result = helical_spring_stress(Measured(100.0, 2.0), 0.02, 0.002)
print(f"{result.value:.1f} Pa, std_dev {result.std_dev:.1f} Pa")
```

```text
668450761.0 Pa
668450761.0 Pa, std_dev 13369015.2 Pa
```
<!-- /examples -->

## Warnings and unavailable results

A result has a `warning` field. `near_limit` means that an input, plus or minus 2 `std_dev`, leaves the range of that input.
`outside_calibration` means that an input is outside the range where a calibration set was fitted.
The result is complete in both cases; the warning names the input.
The plain call has no place for a warning.
A result is `Unavailable`, with a reason, when the formula has no single finite derivative at the point
(for example a square root at 0) and an input with `std_dev` above 0 needs it.
The same happens at a place where the formula changes and the step is larger than 1 % of the `std_dev`.
The library never returns an infinite or NaN `std_dev`.

## Inputs that depend on each other

The call with one `Measured` for each input treats the inputs as independent.
When two inputs move together (two readings from one instrument), use the `_propagate` form of the function.
It takes a correlation matrix: symmetric, with a diagonal of 1 and no negative eigenvalue.
Python takes it as `correlation=`. A matrix that breaks these rules is refused.

## How exact is the method

The method is first order: the result `std_dev` comes from the exact derivatives of the formula at the nominal values.
It is good when the `std_dev` is small against the scale on which the formula bends.
For a large `std_dev` the true spread of the result can differ.

## Exact and measured settings

A number that a paper measured or fitted is a field of `Settings` or of a calibration set, with its own `std_dev`.
Exact settings have `std_dev` 0. Measured settings add their part to the variance of the result, independent of the inputs.
See [settings](../pages/settings.md) and [calibrations](../pages/calibrations.md) for which is which.

See also [the function forms](../pages/functions.md), [a spring rate](find-a-spring-rate.md) and the [guide index](index.md).
