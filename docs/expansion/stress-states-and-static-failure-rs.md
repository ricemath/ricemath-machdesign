# Stress states and static failure (Rust)

## New signatures
Module `stress`. Types: `StressTensor3D<T = f64>`, `SafetyFactor` (`Finite`, `NoLoad`), `Transform2D<T>`,
`MohrCircle2D<T>`, `Invariants<T>`.
- `stress_transform_2d(sigma_x, sigma_y, tau_xy, theta) -> Result<Transform2D, Error>` and `_u`.
- `mohr_circle_2d(sigma_x, sigma_y, tau_xy) -> Result<MohrCircle2D, Error>` and `_u`.
- `stress_invariants_3d(&tensor)`, `principal_stresses_3d(&tensor) -> [f64; 3]` and `_u`.
- `octahedral_shear_stress(s1, s2, s3)`, `von_mises_stress(&tensor)`, `tresca_stress(s1, s2, s3)`: plain, `_u`, `_propagate`.
- `von_mises_safety_factor(&tensor, sy)`, `tresca_safety_factor(s1, s2, s3, sy)`,
  `max_normal_stress_safety_factor`, `coulomb_mohr_safety_factor`, `modified_mohr_safety_factor` (`s1, s3, sut, suc`):
  plain `-> Result<SafetyFactor, Error>`, `_u`, `_propagate`.

No function uses a setting (no `_with` form, no new line in spec/settings.tsv). No calibration set is shipped.

## Sources
All formulas are derived from the definitions and the equations of the task text; no source document was read
and no source code of another library was used. The task text gives the modified Mohr second part
(Suc - Sut) s1/(Suc Sut) - s3/Suc; the owner brief has the Coulomb-Mohr form there, which jumps at |s3| = s1. This
module uses the first reading (both readings are recorded here). For both stresses in tension the criteria use
n = Sut/s1, and for both in compression n = Suc/|s3|.

## Method
Principal stresses use cyclic Jacobi rotations (not the trigonometric cubic), which keeps the digits when two
roots are close. The fixtures in tests/data/stress.tsv come from tools/oracle/stress.py (mpmath, 50 digits,
eigsy and numerical differentiation at 50 digits; no code shared with the crate).

## Measured accuracy
Values agree with the oracle to a relative 1e-12 (tested); gradients to 1e-9 of the largest entry. The task's
tensor gives 88.5546961234, 30.3623326286, -28.917028752 MPa and a von Mises stress of 101.734949747 MPa.
One fixed-seed Monte Carlo test (von Mises, correlated xx and yy, 100000 samples) agrees within 2 %.

## Left out, with the reason
- `_propagate` forms for the functions with several outputs (`stress_transform_2d`, `mohr_circle_2d`,
  `stress_invariants_3d`, `principal_stresses_3d`): `Propagated` holds one output; they have `_u` forms.
- `_with` forms: no setting is used.
- At a seam the spec asks for the side with the larger standard deviation when the step is small. The
  criteria are continuous at their seams (step 0); this module gives the used part and `near_limit`, and does
  not choose the larger side. Tresca ties between the two largest or smallest stresses give no warning.
- Per-function calibration data: none read, none shipped.
