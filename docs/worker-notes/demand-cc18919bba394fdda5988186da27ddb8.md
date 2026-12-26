Start: resolve CHANGELOG merge, then inspect ada/ for settings port.
Merged parents+base. Next: write ada Settings package (table-driven), tests replaying config_cases.tsv, update docs.
Design: generated ada/src/ricemath_machdesign-settings_data.ads via tools/gen_ada_settings.py (slot table), hand-written Settings pkg (parser/yaml/env), _With(Settings,...) overloads in bolt/drive/fatigue.
Wrote generator + settings_data.ads. Now writing settings.ads/.adb (turn ~24).
