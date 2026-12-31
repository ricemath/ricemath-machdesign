I will add short task guides and an index using the existing public functions.
I will reuse the repository page-example checks and prove that a wrong result fails.
I will run focused Rust tests, page checks, formatting and clippy; review runs the full gate.
The initial Rust checks now fail on the missing index, as intended. I am adding four guides and both language runners.
Four guide drafts and the index are written. Their examples are generated from existing oracle rows; I am wiring output checks into the gate.
Python guide outputs match. The Rust runner needed dependency search paths for per-target build folders; I fixed that without changing library code.
Both language examples now pass, including the wrong-number regression. I am checking packaging behavior and final documentation links.
Focused Rust tests, page checks, formatting and clippy pass. Live mutations of every Python guide output are rejected; the full gate remains for review.
Finished: four guides, index, README link, generated examples and gate checks are complete. Focused tests and lints pass; package skip/failure behavior is verified. Full gate is intentionally left to review.
