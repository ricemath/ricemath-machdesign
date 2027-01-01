# Language coverage

Each language of this library has the same functions as the C header, `capi/include/ricemath_machdesign.h`.
Some functions are not in one language yet, and the repository lists them in one file for each language, `tools/language_gaps/LANGUAGE.txt`. After a merge conflict there, take the version of the base and run `python3 -I tools/check_language_functions.py --write`.
The list only becomes shorter. A function that a language cannot have, for a reason that you can read, is
in the table below. When the table is empty, no language has such a limit.

| language | function | reason |
|---|---|---|
| java | settings_apply_yaml | the name is Settings.applyYaml |
| wasm | settings_apply_yaml | the name is rm_machdesign_settings_apply_yaml, exported through the capi wildcard re-export in wasm/src/lib.rs |
| wasm | settings_info | the name is rm_machdesign_settings_info, exported through the capi wildcard re-export in wasm/src/lib.rs |
| wasm | settings_info_count | the name is rm_machdesign_settings_info_count, exported through the capi wildcard re-export in wasm/src/lib.rs |
