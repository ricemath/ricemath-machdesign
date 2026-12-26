"""Check cobol/README.md: the mark, the example source and its output (cobol/examples), no registry words."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
page = (ROOT / "cobol" / "README.md").read_text()
problems = []
if "<!-- user-page -->" not in page:
    problems.append("mark <!-- user-page --> missing")
for rel in ("cobol/examples/example.cob", "cobol/examples/example.expected"):
    if (ROOT / rel).read_text() not in page:
        problems.append(f"{rel} is not in the page")
for word in ("pypi", "crates.io", "npm install", "registry"):
    if word in page.lower():
        problems.append(f"the page names a registry: {word}")
if problems:
    sys.exit("check_cobol_readme: " + "; ".join(problems))
