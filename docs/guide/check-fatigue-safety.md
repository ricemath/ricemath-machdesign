# Check fatigue safety

Use `modified_goodman` to find a fatigue safety factor from alternating stress and mean stress.
Give it the endurance limit for the part and the ultimate tensile strength.
It treats a compressive mean stress as zero.

## Example

All four stresses below are in Pa.
The safety factor has no unit.

<!-- examples -->
<!-- /examples -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `sa` | Pa | Finite, at least zero | `OutOfRange` if negative |
| `sm` | Pa | Any finite value | `NotFinite` |
| `se`, `sut` | Pa | Finite, above zero | `OutOfRange` if zero or negative |

## Errors and pitfalls

All inputs must be finite; otherwise Rust returns `NotFinite`.
Python raises an exception for an invalid input.
Correct the stress or strength before retrying.
Use `f64`, not `f32`, in Rust.
Keep stress amplitude separate from the full stress range.
Use Pa for both stresses and strengths.
Zero alternating stress and a nonpositive mean stress give `SafetyFactor::NoLoad` in Rust.
The plain Python call represents that case with infinity.
A fatigue factor does not check yielding.

See [modified_goodman and its forms](../pages/functions.md),
[the input specification](../../spec/functions/modified_goodman.yaml),
[combined stress](check-combined-stress.md) and the [guide index](index.md).
