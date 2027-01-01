# Ada language coverage

The package `Ricemath_Machdesign.Batch` adds seven procedures. Each accepts
`Batch.Values` input arrays, then `Output : in out Result_Array`,
`Status : out Result` and `First_Bad : out Natural`:

| Procedure | Inputs before Output |
|---|---|
| Octahedral_Shear_Stress_Batch | S1, S2, S3 |
| Tresca_Stress_Batch | S1, S2, S3 |
| Helical_Spring_Stress_Batch | Force, D_Mean, D |
| Helical_Spring_Rate_Batch | G, D, D_Mean, Na |
| Bolt_Torque_Batch | K, D, Force |
| Gear_Tooth_Bending_Stress_Batch | Wt, B, M, Y, K |
| Endurance_Limit_Estimate_Batch | S : Settings_Record; Sut |

These procedures call the existing Ada scalar functions; no formula or numeric
coefficient was added. Length errors preserve output. Element errors retain the
scalar error record and do not prevent later elements from being evaluated.
Array bounds may differ. All storage is supplied by the caller.

`ada/tests/batch_tests.adb` replays the applicable rows from `tests/data/stress.tsv`,
`mach_cbs.tsv`, `mach_drive.tsv` and `fatigue.tsv`. Every comparison passed within
`128 * Long_Float'Model_Epsilon * max(1, abs(reference))`. For the large SI values
in these rows this is a relative bound of about 2.85e-14. Distinct middle-lane
values also equal their scalar results exactly, including error records. Tests
cover empty arrays, every input length mismatch, shifted bounds, non-finite
inputs in each argument, first-error reporting, and changed/invalid endurance
settings. All 29 Ada AUnit tests passed with no assertion failures or errors.

The eleven settings operations already existed in `Ricemath_Machdesign.Settings`.
Their Ada names are recorded individually in `docs/language-coverage.md`; their
existing settings replay and round-trip tests remain the evidence. The generated
Ada settings and uncertainty files are unchanged. The language checker now has
no Ada gap file, down from eighteen names on the task base; other language gap
files are unchanged.

No Rust calculation, C export, calibration or uncertain form was changed.
The full project gate is reserved for merge testing by the task instructions.
