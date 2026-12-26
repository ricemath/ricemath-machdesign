# Worker notes: MACH-ADA-BUILD-OUTPUT-LEAVES-GIT
- Gate fails at tools/gate.sh step 1: git tracks two Ada build outputs (ada/lib/*.ali).
- .gitignore already excludes *.ali, so the fix is to untrack them (git rm --cached); files stay on disk.
- Then run tools/gate.sh (or the relevant check) to confirm the gate is green.
- Committed untrack of the two .ali files. Next: run tools/gate.sh.
- 2026-12-26T12:20:20Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, docs/worker-notes/demand-c65ec742976e4c3d9babb9c24c4ec0b2.md.
- 2026-12-26T12:21:21Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, docs/worker-notes/demand-c65ec742976e4c3d9babb9c24c4ec0b2.md.
- 2026-12-26T12:22:26Z launcher: no commit for 62 s; 215 s elapsed. Files changed so far: ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, docs/worker-notes/demand-c65ec742976e4c3d9babb9c24c4ec0b2.md.
- 2026-12-26T12:23:30Z launcher: no commit for 61 s; 280 s elapsed. Files changed so far: ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, docs/worker-notes/demand-c65ec742976e4c3d9babb9c24c4ec0b2.md.
- 2026-12-26T12:24:34Z launcher: no commit for 60 s; 344 s elapsed. Files changed so far: ada/lib/ricemath_machdesign-spring.ali, ada/lib/ricemath_machdesign.ali, docs/worker-notes/demand-c65ec742976e4c3d9babb9c24c4ec0b2.md.
