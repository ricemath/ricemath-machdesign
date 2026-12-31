# Find a bolt torque

Use `bolt_torque` to estimate tightening torque in N m for a target preload.
Supply the torque coefficient for your joint.
The library has no default coefficient for this call.

## Example

The bolt diameter is in m and the preload is in N.
The coefficient has no unit.
The printed torque is in N m.

<!-- examples -->
```rust
use ricemath_machdesign::bolt::bolt_torque;

fn main() -> Result<(), String> {
    let result = bolt_torque(0.2, 0.01, 20000.0).map_err(|e| e.to_string())?;
    println!("{result:.6} N m");
    Ok(())
}
```

```text
40.000000 N m
```

```python
from pyrmathmachdesign import bolt_torque

result = bolt_torque(0.2, 0.01, 20000.0)
print(f"{result:.6f} N m")
```

```text
40.000000 N m
```
<!-- /examples -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `k` | 1 | Finite, above zero | `OutOfRange` if zero or negative |
| `d` | m | Finite, above zero | `OutOfRange` if zero or negative |
| `force` | N | Finite, above zero | `OutOfRange` if zero or negative |

## Errors and pitfalls

Rust returns `NotFinite` for NaN or infinity.
Python raises an exception for an invalid input.
Correct the coefficient, diameter or preload before retrying.
Use `f64`, not `f32`, in Rust.
Convert mm to m before the call.
Zero preload is outside the accepted range.
A coefficient depends on the joint conditions; this example does not select one for your joint.
This call does not check bolt proof strength or joint separation.

See [bolt_torque and bolted_joint](../pages/functions.md),
[the input specification](../../spec/functions/bolt_torque.yaml),
[settings](../pages/settings.md) and the [guide index](index.md).
