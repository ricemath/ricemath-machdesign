Plan: add capi uncertain exports (_u,_propagate,_budget) via a generator table (tools/gen_capi_uncertain.py) -> capi/src/calls_u.rs; tests compare with crate fns.
built tools/gen_capi_uncertain.py -> capi/src/calls_u.rs (57 forms, _u + _propagate); compiles. Next: fmt in generator, header, tests, docs. No _budget fn exists in crate.
