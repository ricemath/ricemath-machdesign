# Language coverage

Each language of this library has the same functions as the C header, `capi/include/ricemath_machdesign.h`.
Some functions are not in one language yet, and the repository lists them in one file for each language, `tools/language_gaps/LANGUAGE.txt`. After a merge conflict there, take the version of the base and run `python3 -I tools/check_language_functions.py --write`.
The list only becomes shorter. A function that a language cannot have, for a reason that you can read, is
in the table below. The table also records equivalent names in a language. When it is empty, no language needs an exception.

| language | function | reason |
|---|---|---|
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
