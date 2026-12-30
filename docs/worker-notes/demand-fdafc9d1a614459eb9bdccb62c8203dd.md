Plan: make publish job in wheels.yml (py-v tag, pypi env, id-token only here), add pyproject urls, update repo checks forbidding publish, CHANGELOG line, gate green.
Edited wheels.yml, pyproject, CHANGELOG. Next: add Rust test in tests/ci_workflows.rs, run it.
- 2026-12-30T02:12:00Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/worker-notes/demand-fdafc9d1a614459eb9bdccb62c8203dd.md, python/pyproject.toml, tests/ci_workflows.rs.
- 2026-12-30T02:13:01Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/worker-notes/demand-fdafc9d1a614459eb9bdccb62c8203dd.md, python/pyproject.toml, tests/ci_workflows.rs.
- 2026-12-30T02:14:02Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/worker-notes/demand-fdafc9d1a614459eb9bdccb62c8203dd.md, python/pyproject.toml, tests/ci_workflows.rs.
gate running; checking
- 2026-12-30T02:16:05Z launcher: no commit for 61 s; 396 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/worker-notes/demand-fdafc9d1a614459eb9bdccb62c8203dd.md, python/pyproject.toml, tests/ci_workflows.rs.
- 2026-12-30T02:17:06Z launcher: no commit for 60 s; 458 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/worker-notes/demand-fdafc9d1a614459eb9bdccb62c8203dd.md, python/pyproject.toml, tests/ci_workflows.rs.
Gate GREEN after fixes; tests pass. Committing.
