"""Print the state of the GIL before and after the import of the package, in a fresh process.

Usage: gil_probe.py. The output is one line: two words, `True` or `False`.
"""

import importlib
import sys
from pathlib import Path

PYDIR = Path(__file__).resolve().parent.parent


def gil_enabled() -> bool:
    """Return True when the interpreter has the lock (always on a Python before 3.13)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import left the lock as it was; a free-threaded build has none."""
    before, after = pair
    if free_threaded:
        return not before and not after
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again."""
    sys.path.insert(0, str(PYDIR))
    before = gil_enabled()
    importlib.import_module("pyrmathmachdesign")

    print(before, gil_enabled())


if __name__ == "__main__":
    main()
