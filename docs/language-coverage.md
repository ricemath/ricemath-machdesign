# Language coverage

Each language of this library has the same functions as the C header, `capi/include/ricemath_machdesign.h`.
Some functions are not in one language yet, and the repository lists them in one file for each language, `tools/language_gaps/LANGUAGE.txt`. After a merge conflict there, take the version of the base and run `python3 -I tools/check_language_functions.py --write`.
The list only becomes shorter. A function that a language cannot have, for a reason that you can read, is
in the table below. When the table is empty, no language has such a limit.

| language | function | reason |
|---|---|---|
| matlab | bolt_torque_batch | the name is ricemath.machdesign.bolt_torque (array inputs) |
| matlab | endurance_limit_estimate_batch | the name is ricemath.machdesign.endurance_limit_estimate (array inputs) |
| matlab | endurance_limit_estimate_with | the name is ricemath.machdesign.endurance_limit_estimate (the settings name-value argument) |
| matlab | gear_tooth_bending_stress_batch | the name is ricemath.machdesign.gear_tooth_bending_stress (array inputs) |
| matlab | helical_spring_rate_batch | the name is ricemath.machdesign.helical_spring_rate (array inputs) |
| matlab | helical_spring_stress_batch | the name is ricemath.machdesign.helical_spring_stress (array inputs) |
| matlab | octahedral_shear_stress_batch | the name is ricemath.machdesign.octahedral_shear_stress (array inputs) |
| matlab | paris_cycles_with_geometry | The MEX gateway has no function-handle callback bridge; the C geometry callback has no user context parameter to carry a MATLAB handle. |
| matlab | tresca_stress_batch | the name is ricemath.machdesign.tresca_stress (array inputs) |
