Start: resolve CHANGELOG merge, then inspect ada/ for settings port.
Merged parents+base. Next: write ada Settings package (table-driven), tests replaying config_cases.tsv, update docs.
Design: generated ada/src/ricemath_machdesign-settings_data.ads via tools/gen_ada_settings.py (slot table), hand-written Settings pkg (parser/yaml/env), _With(Settings,...) overloads in bolt/drive/fatigue.
Wrote generator + settings_data.ads. Now writing settings.ads/.adb (turn ~24).
- 2026-12-26T12:02:27Z launcher: no commit for 61 s; 244 s elapsed. Files changed so far: CHANGELOG.md, README.md, ada/README.md, ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, ada/src/ricemath_machdesign-settings.ads, ada/src/ricemath_machdesign-settings_data.ads, ada/src/ricemath_machdesign-stress.adb, ada/src/ricemath_machdesign-stress.ads, ada/tests/bin/result.txt, ada/tests/bin/test_runner, ada/tests/coverage_tests.adb.
settings.adb written; compiling (turn ~28)
consumer overloads done, compiles. Next: tests/settings_tests (turn ~32)
tests pass except file path; next docs/README/CHANGELOG/gate (turn ~38)
docs done; running full gate (turn ~41)
untracked build outputs (index only) so the gate check passes; dependency MACH-ADA-BUILD-OUTPUT-LEAVES-GIT does the same
- 2026-12-26T12:08:35Z launcher: no commit for 62 s; 611 s elapsed. Files changed so far: CHANGELOG.md, README.md, ada/README.md, ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, ada/src/ricemath_machdesign-bolt.adb, ada/src/ricemath_machdesign-bolt.ads, ada/src/ricemath_machdesign-drive.adb, ada/src/ricemath_machdesign-drive.ads, ada/src/ricemath_machdesign-fatigue.adb, ada/src/ricemath_machdesign-fatigue.ads, ada/src/ricemath_machdesign-settings.adb.
- 2026-12-26T12:09:35Z launcher: no commit for 60 s; 671 s elapsed. Files changed so far: CHANGELOG.md, README.md, ada/README.md, ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, ada/src/ricemath_machdesign-bolt.adb, ada/src/ricemath_machdesign-bolt.ads, ada/src/ricemath_machdesign-drive.adb, ada/src/ricemath_machdesign-drive.ads, ada/src/ricemath_machdesign-fatigue.adb, ada/src/ricemath_machdesign-fatigue.ads, ada/src/ricemath_machdesign-settings.adb.
- 2026-12-26T12:10:36Z launcher: no commit for 60 s; 732 s elapsed. Files changed so far: CHANGELOG.md, README.md, ada/README.md, ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, ada/src/ricemath_machdesign-bolt.adb, ada/src/ricemath_machdesign-bolt.ads, ada/src/ricemath_machdesign-drive.adb, ada/src/ricemath_machdesign-drive.ads, ada/src/ricemath_machdesign-fatigue.adb, ada/src/ricemath_machdesign-fatigue.ads, ada/src/ricemath_machdesign-settings.adb.
gate running in background (turn ~48); Ada build+tests green, 25/25
Ada gate ok, gens ok; full tools/gate.sh still running (octave stage slow) at turn ~52. Last note before stop.
