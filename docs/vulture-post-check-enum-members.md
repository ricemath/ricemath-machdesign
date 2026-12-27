# Vulture post-check: unused-variable findings on enum members

Finding: `python/pyrmathmachdesign/_functions.py` lines 18-33 (`PLAIN`, `PLAIN_GROUND`, `SQUARED`, `SQUARED_GROUND`, `BOTH_HELD`, `ONE_FREE`, `BALL`, `ROLLER`), vulture 60% confidence.

Decision: no code change. These are members of the public `enum.IntEnum` classes `SpringEnd`, `SpringHold` and `BearingKind`. Vulture cannot see that they are used by callers. Deleting or renaming them would break public names, which the task forbids.

Evidence:
- `python/tests/test_functions.py:136-138` uses `pm.SpringEnd.SQUARED`, `pm.BearingKind.BALL`.
- `tools/gen_java.py:31-33` and `tools/gen_capi_calls.py:181-206` map the same values to the other bindings.
- `tools/gate.sh` does not run vulture; the finding comes from the post-check only.
