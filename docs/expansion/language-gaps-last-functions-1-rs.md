# Settings coverage in language packages

Fortran adds `settings_info_count() -> integer` and
`settings_info(index, info, stat, errmsg)` with `type(setting_info)` and one-based indices.
Python adds `Settings.validate() -> None`, reporting native settings errors.
COBOL documents the existing get, fraction and named-set calls and supplies their argument storage.
Java `Settings.applyYaml` and the raw WebAssembly settings exports already provide the requested calls.

Metadata is compared field by field with `spec/settings.tsv`; config cases use the existing shared replay data.
These calls forward data and validation to the C library and introduce no numerical approximation.
No Rust formulas or C signatures change. Other language gaps remain outside this task.
