"""Compile and run each complete C program of docs/c-api.md and compare its output.

Usage: check_c_page.py LIBRARY.a
A complete program is a ```c block with `int main`; the block after it is its output.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs" / "c-api.md"
BLOCK = re.compile(r"```(\w*)\n(.*?)```", re.DOTALL)
FLAGS = ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"]


def programs(text: str) -> list[tuple[str, str]]:
    """Return each complete program with the output block that follows it."""
    blocks = BLOCK.findall(text)
    return [
        (code, blocks[i + 1][1])
        for i, (kind, code) in enumerate(blocks[:-1])
        if kind == "c" and "int main" in code
    ]


def run(library: str) -> list[str]:
    """Return the faults of the programs of the page."""
    found = programs(PAGE.read_text(encoding="utf-8"))
    if not found:
        return ["docs/c-api.md has no complete C program"]
    errors = []
    with tempfile.TemporaryDirectory() as tmp:
        for number, (code, want) in enumerate(found, 1):
            source, binary = Path(tmp) / f"p{number}.c", Path(tmp) / f"p{number}"
            source.write_text(code, encoding="utf-8")
            build = ["cc", *FLAGS, f"-I{ROOT / 'capi' / 'include'}", str(source), library]
            build += ["-lpthread", "-ldl", "-lm", "-o", str(binary)]
            made = subprocess.run(build, capture_output=True, text=True, check=False)  # noqa: S603
            if made.returncode:
                errors.append(f"program {number} does not compile:\n{made.stderr}")
                continue
            done = subprocess.run([str(binary)], capture_output=True, text=True, check=False)  # noqa: S603
            if done.stdout != want:
                errors.append(f"program {number}: the output differs from the page:\n{done.stdout}")
    return errors


def main() -> None:
    """Check the page."""
    if len(sys.argv) != 2:
        sys.exit("usage: check_c_page.py LIBRARY.a")
    errors = run(sys.argv[1])
    if errors:
        sys.exit("\n".join(errors))
    print("c-api.md: programs good")


if __name__ == "__main__":
    main()
