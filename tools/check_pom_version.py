"""Check that the version of a pom file is equal to the version of a Cargo.toml file.

Usage: python3 -I tools/check_pom_version.py [POM [CARGO]]  (default java/pom.xml and Cargo.toml).
Exit code 0 when equal, 1 when different, with a message on stderr.
"""

import re
import sys
import tomllib
from pathlib import Path


def main(argv: list[str]) -> int:
    """Compare the two versions and return the exit code."""
    pom = Path(argv[1]) if len(argv) > 1 else Path("java/pom.xml")
    cargo = Path(argv[2]) if len(argv) > 2 else Path("Cargo.toml")
    want = tomllib.loads(cargo.read_text())["package"]["version"]
    found = re.search(
        r"</groupId>\s*<artifactId>[^<]*</artifactId>\s*<version>([^<]*)</version>", pom.read_text()
    )
    got = found.group(1) if found else None
    if got != want:
        print(f"pom version {got} differs from Cargo version {want}", file=sys.stderr)
        return 1
    print(f"pom version {got} is equal to Cargo version")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
