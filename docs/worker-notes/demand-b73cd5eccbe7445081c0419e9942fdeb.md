Plan: add docs/pages/examples.md with 3 worked examples in Rust and Python, follow the existing page checker (tools/document_examples.py or check_user_pages.py), add README link after ## Install, add CHANGELOG.d entry.
Run focused checks only; full gate is run by review.
- 01:49 examples: bolt_torque, helical_spring_stress, palmgren_miner_damage; test compiles rust blocks in temp crate, python via PYRMATHMACHDESIGN_LIB
- 01:50 wrote test, page, README line, changelog; next: run test
- 01:51 last: tests pass (3+3), fmt ok, pages/basics ok; committed. Full gate not run in session.
