Plan: loader in Native.java (property, env, java.library.path, then jar resource native/<os>-<arch>/<file>),
java/pom.xml (artifact ricemath-machdesign, version 0.1.0), .github/workflows/maven.yml (fixture example dropped:
ReplayTest reads tests/data in place), gate step tools/gate.d/50-java-jar.sh, pom version check script + Rust test, README.
- Read AGENTS.md, Native.java, ci_workflows.rs; starting edits.
- wrote loader, pom, workflow, gate step, test; next: README, run focused tests
- 2026-12-31T09:28:00Z launcher: no commit for 89 s; 212 s elapsed. Files changed so far: .github/workflows/maven.yml, .gitignore, CHANGELOG.d/mach-java-jar-with-libraries-and-maven-workflow.md, docs/worker-notes/demand-1babca1097dc44bcb76f1a275dce6934.md, java/README.head.md, java/README.md, java/build_and_test.sh, java/pom.xml, java/src/com/ricemath/machdesign/Native.java, java/test/com/ricemath/machdesign/LoaderTest.java, tests/ci_workflows.rs, tests/java_jar.rs.
