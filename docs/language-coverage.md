# Language coverage

Each language of this library has the same functions as the C header, `capi/include/ricemath_machdesign.h`.
Some functions are not in one language yet, and the repository lists them in one file for each language, `tools/language_gaps/LANGUAGE.txt`. After a merge conflict there, take the version of the base and run `python3 -I tools/check_language_functions.py --write`.
The list only becomes shorter. A function that a language cannot have, for a reason that you can read, is
in the table below. When the table is empty, no language has such a limit.

| language | function | reason |
|---|---|---|
| r | bolt_torque_batch | the name is bolt_torque (every R function takes vectors and recycles them, so the call is already a batch) |
| r | bolted_joint | the C function has five results and an unsigned bolt count, a shape that the call table of the package (doubles in, one result column per output) does not pass |
| r | clamped_member_stiffness | the C function takes arrays (pointer and length) that the scalar call table of the package cannot pass |
| r | clamped_member_stiffness_with | the C function takes arrays (pointer and length) that the scalar call table of the package cannot pass |
| r | endurance_limit_estimate_batch | the name is endurance_limit_estimate (every R function takes vectors and recycles them, so the call is already a batch) |
| r | fillet_weld_group_stress | the C function takes an array of weld records (a C struct) that an R value cannot hold |
| r | gear_tooth_bending_stress_batch | the name is gear_tooth_bending_stress (every R function takes vectors and recycles them, so the call is already a batch) |
| r | helical_spring_rate_batch | the name is helical_spring_rate (every R function takes vectors and recycles them, so the call is already a batch) |
| r | helical_spring_stress_batch | the name is helical_spring_stress (every R function takes vectors and recycles them, so the call is already a batch) |
| r | hertz_cylinder_contact | the C function takes optional diameters as null pointers (null means a flat plane); the call table passes no pointer arguments |
| r | hertz_sphere_contact | the C function takes optional diameters as null pointers (null means a flat plane); the call table passes no pointer arguments |
| r | marin_endurance_limit | the C function takes six optional factors as null pointers and returns a used-factor mask; the call table passes no pointer arguments |
| r | octahedral_shear_stress_batch | the name is octahedral_shear_stress (every R function takes vectors and recycles them, so the call is already a batch) |
| r | palmgren_miner_damage | the C function takes arrays (pointer and length) that the scalar call table of the package cannot pass |
| r | paris_cycles_with_geometry | the C function takes a C callback for the geometry factor, which the R package cannot pass without unsafe closure code in the C shim |
| r | tresca_stress_batch | the name is tresca_stress (every R function takes vectors and recycles them, so the call is already a batch) |
