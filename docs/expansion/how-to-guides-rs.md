# Task guides and example checks

No library signatures changed.
Four guides cover combined stress, fatigue safety, spring rate and bolt torque.
The index maps questions and other names to those guides.

The example generator `tools/oracle/guide_examples.py` reads existing oracle rows.
It writes the example regions in the guides.
Rust and Python examples print their results to six decimal places.
Both languages match the displayed output in all four guides.
This is a check of example output, not a new accuracy measurement of the formulas.

`tests/doc_examples.rs` checks the index, local links and Rust examples.
It skips repository checks when `docs/guide/` is absent from the unpacked crate.
`tools/document_examples.py` checks Python output in the gate.
Its self-test changes a displayed number and requires rejection.
The full gate is left to review as the task requests.

These guides do not cover every function or choose material properties for a design.
The index links to the existing description of uncertainty forms.
