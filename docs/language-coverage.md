# Language coverage

Each language of this library has the same functions as the C header, `capi/include/ricemath_machdesign.h`.
Some functions are not in one language yet, and the repository lists them in one file for each language, `tools/language_gaps/LANGUAGE.txt`. After a merge conflict there, take the version of the base and run `python3 -I tools/check_language_functions.py --write`.
The list only becomes shorter. A function that a language cannot have, for a reason that you can read, is
in the table below. When the table is empty, no language has such a limit.

| language | function | reason |
|---|---|---|
| excel | bolt_torque_batch | the name is BOLT_TORQUE: a range in place of a number gives an array |
| excel | endurance_limit_estimate_batch | the name is ENDURANCE_LIMIT_ESTIMATE: a range in place of a number gives an array |
| excel | gear_tooth_bending_stress_batch | the name is GEAR_TOOTH_BENDING_STRESS: a range in place of a number gives an array |
| excel | helical_spring_rate_batch | the name is HELICAL_SPRING_RATE: a range in place of a number gives an array |
| excel | helical_spring_stress_batch | the name is HELICAL_SPRING_STRESS: a range in place of a number gives an array |
| excel | octahedral_shear_stress_batch | the name is OCTAHEDRAL_SHEAR_STRESS: a range in place of a number gives an array |
| excel | paris_cycles_with_geometry | the function takes a C callback for the geometry factor y(a); a cell cannot hold a function pointer |
| excel | settings_apply_yaml | the name is SETTINGS_FROM_YAML |
| excel | settings_fingerprint | the name is SETTINGS_SET_DEFAULT: its result is the fingerprint of the settings |
| excel | settings_info | the name is SETTINGS_DESCRIBE: a table with one row for each setting |
| excel | settings_info_count | the name is SETTINGS_DESCRIBE: the number of its rows is the count |
| excel | settings_set | the settings are config text in a cell and a function cannot change a value in place; SETTINGS_GET reads a key and the text is the input of each call |
| excel | settings_set_fraction | the settings are config text in a cell and a function cannot change a value in place; the text is the input of each call |
| excel | settings_set_named | the settings are config text in a cell and a function cannot change a value in place; the text is the input of each call |
| excel | settings_validate | the name is SETTINGS_YAML: the parser checks the text and a bad line gives #VALUE! with its reason |
| excel | tresca_stress_batch | the name is TRESCA_STRESS: a range in place of a number gives an array |
