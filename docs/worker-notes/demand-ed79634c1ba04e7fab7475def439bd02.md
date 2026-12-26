Plan: remove ada/lib/libricemath_machdesign.a from git, add compiled-file patterns to .gitignore, add a gate check that fails when git tracks compiled files, and make the build step produce the file.
Next: read AGENTS.md, tools/gate.sh, .gitignore, and find who reads the .a file.
- 08:35 untracked the .a, added gitignore kinds, gate check, changelog. Next: run ada/gate.sh and tools/gate.sh.
