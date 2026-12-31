"""Check that the version of a pom file is equal to the version of a Cargo.toml file.

Usage: python3 -I tools/check_pom_version.py [POM [CARGO]]  (default java/pom.xml and Cargo.toml).
Exit code 0 when equal, 1 when different, with a message on stderr.
"""
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path


def main(argv: list[str]) -> int:
    pom = Path(argv[1]) if len(argv) > 1 else Path("java/pom.xml")
    cargo = Path(argv[2]) if len(argv) > 2 else Path("Cargo.toml")
    want = tomllib.loads(cargo.read_text())["package"]["version"]
    got = ET.parse(pom).getroot().findtext("{*}version")
    if got != want:
        print(f"pom version {got} differs from Cargo version {want}", file=sys.stderr)
        return 1
    print(f"pom version {got} is equal to Cargo version")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
