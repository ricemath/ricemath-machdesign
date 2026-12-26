Plan: build java/ FFM package via tools/gen_java.py from header, mirror wasm/js approach; tests as main programs; gate steps; docs.
turn ~8: read gen_js/runtime; design: generated Machdesign.java via FFM table runtime; writing tools/gen_java.py next
turn ~12: writing java runtime (Native/Settings/records) then tools/gen_java.py then tests+gate+docs
turn ~17: runtime+Settings written; writing tools/gen_java.py (Machdesign.java + README functions)
turn ~21: gen_java.py works (86 calls), fixing javac errors
turn ~27: tests written; running java/build_and_test.sh
turn ~33: tests pass; docs/gate/changelog edited; running full gate
