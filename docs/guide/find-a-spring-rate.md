# Find a spring rate

Use `helical_spring_rate` to find the force per deflection of a helical spring in N/m.
Give it the shear modulus, wire diameter, mean coil diameter and active turn count.

## Example

The modulus is in Pa.
Both diameters are in m.
The printed rate is in N/m.

<!-- examples -->
```rust
use ricemath_machdesign::spring::helical_spring_rate;

fn main() -> Result<(), String> {
    let result = helical_spring_rate(80000000000.0, 0.002, 0.016, 10.0).map_err(|e| e.to_string())?;
    println!("{result:.6} N/m");
    Ok(())
}
```

```text
3906.250000 N/m
```

```python
from pyrmathmachdesign import helical_spring_rate

result = helical_spring_rate(80000000000.0, 0.002, 0.016, 10.0)
print(f"{result:.6f} N/m")
```

```text
3906.250000 N/m
```
<!-- /examples -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `g` | Pa | Finite, above zero | `OutOfRange` if zero or negative |
| `d` | m | Finite, above zero | `OutOfRange` if zero or negative |
| `d_mean` | m | Finite, above zero | `OutOfRange` if zero or negative |
| `na` | 1 | Finite, above zero | `OutOfRange` if zero or negative |

## Errors and pitfalls

Rust returns `NotFinite` for NaN or infinity.
Python raises an exception for an invalid input.
Correct the geometry or modulus before retrying.
Use `f64`, not `f32`, in Rust.
Convert mm to m before the call.
Use the mean coil diameter rather than the outside diameter.
Count active turns rather than all turns.
The function checks positive inputs; it does not choose a spring geometry.

See [helical_spring_rate and its forms](../pages/functions.md),
[the input specification](../../spec/functions/helical_spring_rate.yaml),
[settings](../pages/settings.md) and the [guide index](index.md).
