# Language coverage

Each language of this library has the same functions as the C header, `capi/include/ricemath_machdesign.h`.
Some functions are not in one language yet, and the repository lists them in one file for each language, `tools/language_gaps/LANGUAGE.txt`. After a merge conflict there, take the version of the base and run `python3 -I tools/check_language_functions.py --write`.
The list only becomes shorter. A function that a language cannot have, for a reason that you can read, is
in the table below. The table also records equivalent names in a language. When it is empty, no language needs an exception.

| language | function | reason |
|---|---|---|
| ada | settings_apply_yaml | the name is Ricemath_Machdesign.Settings.Apply_Yaml |
| ada | settings_default | the name is Ricemath_Machdesign.Settings.Default |
| ada | settings_fingerprint | the name is Ricemath_Machdesign.Settings.Fingerprint |
| ada | settings_get | the name is Ricemath_Machdesign.Settings.Get |
| ada | settings_info | the name is Ricemath_Machdesign.Settings.Info |
| ada | settings_info_count | the name is Ricemath_Machdesign.Settings.Info_Count |
| ada | settings_set | the name is Ricemath_Machdesign.Settings.Set |
| ada | settings_set_fraction | the name is Ricemath_Machdesign.Settings.Set_Fraction |
| ada | settings_set_named | the name is Ricemath_Machdesign.Settings.Set_Named |
| ada | settings_validate | the name is Ricemath_Machdesign.Settings.Validate |
| ada | settings_yaml | the name is Ricemath_Machdesign.Settings.Yaml |
| excel | bolt_torque_batch | the name is BOLT_TORQUE: a range in place of a number gives an array |
| excel | endurance_limit_estimate_batch | the name is ENDURANCE_LIMIT_ESTIMATE: a range in place of a number gives an array |
| excel | gear_tooth_bending_stress_batch | the name is GEAR_TOOTH_BENDING_STRESS: a range in place of a number gives an array |
| excel | helical_spring_rate_batch | the name is HELICAL_SPRING_RATE: a range in place of a number gives an array |
| excel | helical_spring_stress_batch | the name is HELICAL_SPRING_STRESS: a range in place of a number gives an array |
| excel | octahedral_shear_stress_batch | the name is OCTAHEDRAL_SHEAR_STRESS: a range in place of a number gives an array |
| excel | paris_cycles_with_geometry | the function takes a C callback for the geometry factor y(a); a cell cannot hold a function pointer |
| excel | settings_apply_yaml | the name is SETTINGS_FROM_YAML |
| excel | settings_fingerprint | the name is Settings.fingerprint (the TypeScript class exported by excel/src/index.ts) |
| excel | settings_set | the name is Settings.set (the TypeScript class exported by excel/src/index.ts) |
| excel | settings_set_fraction | the name is Settings.setFraction (the TypeScript class exported by excel/src/index.ts) |
| excel | settings_set_named | the name is Settings.setNamed (the TypeScript class exported by excel/src/index.ts) |
| excel | settings_validate | the name is Settings.validate (the TypeScript class exported by excel/src/index.ts) |
| excel | tresca_stress_batch | the name is TRESCA_STRESS: a range in place of a number gives an array |
| excel-xll | bolt_torque_batch | Excel fills a range with one call for each cell, and a worksheet function cannot take a list of calls |
| excel-xll | clamped_member_stiffness | the layer thicknesses and moduli are two lists of different length, and a worksheet function cannot take them as a typed list |
| excel-xll | clamped_member_stiffness_with | the layer thicknesses and moduli are two lists of different length, and a worksheet function cannot take them as a typed list |
| excel-xll | endurance_limit_estimate_batch | Excel fills a range with one call for each cell, and a worksheet function cannot take a list of calls |
| excel-xll | fillet_weld_group_stress | the input is a list of weld records, and a cell cannot hold a record |
| excel-xll | gear_tooth_bending_stress_batch | Excel fills a range with one call for each cell, and a worksheet function cannot take a list of calls |
| excel-xll | helical_spring_rate_batch | Excel fills a range with one call for each cell, and a worksheet function cannot take a list of calls |
| excel-xll | helical_spring_stress_batch | Excel fills a range with one call for each cell, and a worksheet function cannot take a list of calls |
| excel-xll | hertz_cylinder_contact | the diameters of each body are an optional list, and the result has several values of different kind |
| excel-xll | hertz_sphere_contact | the diameters of each body are an optional list, and the result has several values of different kind |
| excel-xll | marin_endurance_limit | each Marin factor is an optional list of coefficients, and the result has a value and a list of used flags |
| excel-xll | octahedral_shear_stress_batch | Excel fills a range with one call for each cell, and a worksheet function cannot take a list of calls |
| excel-xll | palmgren_miner_damage | the inputs are two lists of different length (applied and to failure cycles) that need a typed list |
| excel-xll | paris_cycles_with_geometry | the geometry factor is a function pointer, and a cell cannot hold a function |
| excel-xll | settings_fingerprint | the result is a 64-bit unsigned integer, and a cell holds a double that is exact only to 2^53 |
| excel-xll | settings_set | the call changes the settings buffer of the caller in place, and a worksheet function cannot change a cell that it reads |
| excel-xll | settings_set_fraction | the call changes the settings buffer of the caller in place, and a worksheet function cannot change a cell that it reads |
| excel-xll | settings_set_named | the call changes the settings buffer of the caller in place, and a worksheet function cannot change a cell that it reads |
| excel-xll | settings_validate | the call has no output value, only a status; each function of the add-in checks its settings text and shows #VALUE! when it is not valid |
| excel-xll | size_factor | the calibration set is a text key that the add-in does not pass, and a name list of the set is not a worksheet type |
| excel-xll | tresca_stress_batch | Excel fills a range with one call for each cell, and a worksheet function cannot take a list of calls |
| go | settings_apply_yaml | the name is Settings.ApplyYaml |
| go | settings_default | the name is DefaultSettings |
| go | settings_fingerprint | the name is Settings.Fingerprint |
| go | settings_get | the name is Settings.Get |
| go | settings_info | the name is DescribeSettings |
| go | settings_info_count | the name is len(DescribeSettings()) |
| go | settings_set | the name is Settings.Set |
| go | settings_set_fraction | the name is Settings.SetFraction |
| go | settings_set_named | the name is Settings.SetNamed |
| go | settings_validate | the name is Settings.Validate |
| go | settings_yaml | the name is Settings.Yaml |
| java | settings_apply_yaml | the name is Settings.applyYaml |
| matlab | bolt_torque_batch | the name is ricemath.machdesign.bolt_torque (array inputs) |
| matlab | endurance_limit_estimate_batch | the name is ricemath.machdesign.endurance_limit_estimate (array inputs) |
| matlab | endurance_limit_estimate_with | the name is ricemath.machdesign.endurance_limit_estimate (the settings name-value argument) |
| matlab | gear_tooth_bending_stress_batch | the name is ricemath.machdesign.gear_tooth_bending_stress (array inputs) |
| matlab | helical_spring_rate_batch | the name is ricemath.machdesign.helical_spring_rate (array inputs) |
| matlab | helical_spring_stress_batch | the name is ricemath.machdesign.helical_spring_stress (array inputs) |
| matlab | octahedral_shear_stress_batch | the name is ricemath.machdesign.octahedral_shear_stress (array inputs) |
| matlab | paris_cycles_with_geometry | The MEX gateway has no function-handle callback bridge; the C geometry callback has no user context parameter to carry a MATLAB handle. |
| matlab | tresca_stress_batch | the name is ricemath.machdesign.tresca_stress (array inputs) |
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
| wasm | settings_apply_yaml | the name is rm_machdesign_settings_apply_yaml, exported through the capi wildcard re-export in wasm/src/lib.rs |
| wasm | settings_info | the name is rm_machdesign_settings_info, exported through the capi wildcard re-export in wasm/src/lib.rs |
| wasm | settings_info_count | the name is rm_machdesign_settings_info_count, exported through the capi wildcard re-export in wasm/src/lib.rs |
