# Go settings operations

The Go settings API adds `Get(key) (Measured, error)`, `Set(key, Measured) error`,
`SetFraction(key, int64, int64) error`, `SetNamed(key, string) error`,
`ApplyYaml(string) (int, error)`, `Yaml() string`, `Fingerprint() uint64`, and
`DescribeSettings() []SettingInfo`. Existing `DefaultSettings() Settings` and
`Validate() error` complete the eleven C-header operations; metadata count is
`len(DescribeSettings())`.

The replay checks shared YAML and fraction cases from `spec/config_cases.tsv`,
metadata and numeric defaults from `spec/settings.tsv`, exact round trips, and
atomic errors. The repository Rust test compares default YAML and its fingerprint
with the Rust core, with exact text and integer equality. The language's existing
numerical replay tests also run with the Go race detector.

File and environment loaders are outside this task. The parser accepts the
specified YAML subset, rather than general YAML. No Rust or C result is changed.
