"""Run each Python guide example and compare its output with the following text block."""

import contextlib
import io
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def check(text: str, label: str) -> list[str]:
    """Return errors for missing outputs, unknown block types or differing results."""
    blocks = BLOCK.findall(text)
    errors = []
    for index, (kind, code) in enumerate(blocks):
        if kind not in {"rust", "python", "text"}:
            errors.append(f"{label}: unsupported code block {kind}")
        if kind != "python":
            continue
        if index + 1 == len(blocks) or blocks[index + 1][0] != "text":
            errors.append(f"{label}: Python example needs displayed output")
            continue
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            exec(compile(code, label, "exec"), {"__name__": "__guide__"})  # noqa: S102 - runs repository guide examples
        if output.getvalue() != blocks[index + 1][1]:
            errors.append(f"{label}: example output differs")
    return errors


def main() -> None:
    """Run the guide checks or prove a changed displayed number is rejected."""
    if sys.argv[1:] == ["--self-test"]:
        # This changes a generated result, rather than introducing another fixture number.
        page = (ROOT / "docs/guide/find-a-bolt-torque.md").read_text()
        output = next(body for kind, body in BLOCK.findall(page) if kind == "text")
        sample = f"```python\nprint({output!r}, end='')\n```\n\n```text\n{output}```\n"
        if check(sample, "original guide"):
            sys.exit("unchanged result was rejected")
        changed = sample.replace("```text\n" + output, "```text\n-" + output)
        errors = check(changed, "changed guide")
        if errors != ["changed guide: example output differs"]:
            sys.exit("wrong displayed number was not rejected")
        print("guide examples: wrong number rejected")
        return
    sys.path.insert(0, str(ROOT / "python"))
    errors = []
    for path in sorted((ROOT / "docs/guide").glob("*.md")):
        errors += check(path.read_text(), path.name)
    if errors:
        sys.exit("\n".join(errors))
    print("guide examples: Python outputs match")


if __name__ == "__main__":
    sys.path.insert(0, str(ROOT / "python"))
    main()
