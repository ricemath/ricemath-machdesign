# Check combined stress

Use `von_mises_stress` to turn a stress tensor into one equivalent stress in Pa.
Compare it with the yield strength for a ductile material.
The result alone is not a safety factor.

## Example

All tensor components below are in Pa.
The printed result is in Pa.

<!-- examples -->
```rust
use ricemath_machdesign::stress::{von_mises_stress, StressTensor3D};

fn main() -> Result<(), String> {
    let stress = StressTensor3D { xx: 80000000.0, yy: -20000000.0, zz: 30000000.0, xy: 25000000.0, yz: -10000000.0, zx: 15000000.0 }; // Pa
    let result = von_mises_stress(&stress).map_err(|e| e.to_string())?;
    println!("{result:.6} Pa");
    Ok(())
}
```

```text
101734949.746879 Pa
```

```python
from pyrmathmachdesign import von_mises_stress

result = von_mises_stress(80000000.0, -20000000.0, 30000000.0, 25000000.0, -10000000.0, 15000000.0)
print(f"{result:.6f} Pa")
```

```text
101734949.746879 Pa
```
<!-- /examples -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `xx`, `yy`, `zz` | Pa | Any finite normal stress | `NotFinite` |
| `xy`, `yz`, `zx` | Pa | Any finite shear stress | `NotFinite` |

## Errors and pitfalls

Rust returns `Result`; Python raises an exception for an invalid input.
Replace NaN or infinity with a valid stress before retrying.
Use `f64`, not `f32`, in Rust.
Convert MPa to Pa before the call.
Use tensor shear stress, not engineering shear strain.
Equal normal stresses with no shear give zero equivalent stress.
The uncertainty forms cannot take a derivative at that zero-stress state.

See [von_mises_stress and its forms](../pages/functions.md),
[the input specification](../../spec/functions/von_mises_stress.yaml),
[fatigue safety](check-fatigue-safety.md) and the [guide index](index.md).
