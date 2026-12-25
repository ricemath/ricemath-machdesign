Plan: add capi uncertain exports (_u,_propagate,_budget) via a generator table (tools/gen_capi_uncertain.py) -> capi/src/calls_u.rs; tests compare with crate fns.
built tools/gen_capi_uncertain.py -> capi/src/calls_u.rs (57 forms, _u + _propagate); compiles. Next: fmt in generator, header, tests, docs. No _budget fn exists in crate.
- 2026-12-25T22:31:26Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: CHANGELOG.md, README.md, capi/src/calls_u.rs, capi/src/lib.rs, docs/worker-notes/demand-85f0eedeabb5428d8e96a50ac36488fc.md, tools/gate.sh, tools/gen_capi.py, tools/gen_capi_uncertain.py.
tests in capi/tests/uncertain.rs written; fixing table test; then docs/CHANGELOG/smoke, gate
gate green; committing. Open: multi-output/settings/enum forms, no _budget fn in crate.
