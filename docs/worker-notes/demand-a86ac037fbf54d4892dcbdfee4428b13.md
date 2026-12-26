Plan: build java/ FFM package via tools/gen_java.py from header, mirror wasm/js approach; tests as main programs; gate steps; docs.
turn ~8: read gen_js/runtime; design: generated Machdesign.java via FFM table runtime; writing tools/gen_java.py next
turn ~12: writing java runtime (Native/Settings/records) then tools/gen_java.py then tests+gate+docs
turn ~17: runtime+Settings written; writing tools/gen_java.py (Machdesign.java + README functions)
turn ~21: gen_java.py works (86 calls), fixing javac errors
turn ~27: tests written; running java/build_and_test.sh
turn ~33: tests pass; docs/gate/changelog edited; running full gate
- 2026-12-26T00:05:32Z launcher: no commit for 60 s; 522 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, PLAN.md, README.md, docs/c-api.md, docs/pages/calibrations.md, docs/pages/functions.md, docs/pages/settings.md, docs/wasm.md, docs/worker-notes/demand-a86ac037fbf54d4892dcbdfee4428b13.md, java/README.head.md, java/README.md.
- 2026-12-26T00:06:35Z launcher: no commit for 61 s; 585 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, PLAN.md, README.md, docs/c-api.md, docs/pages/calibrations.md, docs/pages/functions.md, docs/pages/settings.md, docs/wasm.md, docs/worker-notes/demand-a86ac037fbf54d4892dcbdfee4428b13.md, java/README.head.md, java/README.md.
- 2026-12-26T00:07:40Z launcher: no commit for 63 s; 650 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, PLAN.md, README.md, docs/c-api.md, docs/pages/calibrations.md, docs/pages/functions.md, docs/pages/settings.md, docs/wasm.md, docs/worker-notes/demand-a86ac037fbf54d4892dcbdfee4428b13.md, java/README.head.md, java/README.md.
- 2026-12-26T00:08:42Z launcher: no commit for 60 s; 712 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, PLAN.md, README.md, docs/c-api.md, docs/pages/calibrations.md, docs/pages/functions.md, docs/pages/settings.md, docs/wasm.md, docs/worker-notes/demand-a86ac037fbf54d4892dcbdfee4428b13.md, java/README.head.md, java/README.md.
- 2026-12-26T00:09:45Z launcher: no commit for 60 s; 774 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, PLAN.md, README.md, docs/c-api.md, docs/pages/calibrations.md, docs/pages/functions.md, docs/pages/settings.md, docs/wasm.md, docs/worker-notes/demand-a86ac037fbf54d4892dcbdfee4428b13.md, java/README.head.md, java/README.md.
- 2026-12-26T00:10:46Z launcher: no commit for 61 s; 836 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, PLAN.md, README.md, docs/c-api.md, docs/pages/calibrations.md, docs/pages/functions.md, docs/pages/settings.md, docs/wasm.md, docs/worker-notes/demand-a86ac037fbf54d4892dcbdfee4428b13.md, java/README.head.md, java/README.md.
final: gate GREEN; java package, generator, tests, docs done. docs/python.md absent so not edited.
