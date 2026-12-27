I will review the repository rules and the named C API page.
I will keep the change scoped to page wording and any expectations that fix that wording.
I will preserve examples, commands, values and function names, then run the page check and project gate.
The new Rust page assertion failed because Technical notes was missing; I moved the build-check sentences there and retained the example output and user facts. No generator or test fixed the old sentences.
All three Rust page tests and the page checker pass. The gate passed lint and is running workspace tests. The first base comparison received shortened command output; I am checking preservation using direct git output to a temporary file.
