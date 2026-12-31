# Language coverage

Each language of this library has the same functions as the C header, `capi/include/ricemath_machdesign.h`.
Some functions are not in one language yet, and the repository lists them in one file for each language, `tools/language_gaps/LANGUAGE.txt`. After a merge conflict there, take the version of the base and run `python3 -I tools/check_language_functions.py --write`.
The list only becomes shorter. A function that a language cannot have, for a reason that you can read, is
in the table below. When the table is empty, no language has such a limit.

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
