# Worker notes: MACH-ADA-BUILD-OUTPUT-LEAVES-GIT
- Gate fails at tools/gate.sh step 1: git tracks two Ada build outputs (ada/lib/*.ali).
- .gitignore already excludes *.ali, so the fix is to untrack them (git rm --cached); files stay on disk.
- Then run tools/gate.sh (or the relevant check) to confirm the gate is green.
- Committed untrack of the two .ali files. Next: run tools/gate.sh.
