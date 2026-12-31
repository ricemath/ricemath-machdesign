# Check combined stress

Use `von_mises_stress` to turn a stress tensor into one equivalent stress in Pa.
Compare it with the yield strength for a ductile material.
The result alone is not a safety factor.

## Example

All tensor components below are in Pa.
The printed result is in Pa.

<!-- examples -->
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
