#!/usr/bin/env python3
"""Print the shared release version or reject a mismatched tag."""
import re
import sys
import tomllib
from pathlib import Path

number = r"(?:0|[1-9][0-9]*)"
versions = set()
for folder in (Path("."), Path("server")):
    package = tomllib.loads((folder / "Cargo.toml").read_text())["package"]
    locked = tomllib.loads((folder / "Cargo.lock").read_text())["package"]
    versions.add(package["version"])
    versions.add(next(p["version"] for p in locked if p["name"] == package["name"]))
if len(versions) != 1:
    sys.exit("Cargo manifest and lockfile versions must agree")
version = versions.pop()
if not re.fullmatch(rf"{number}\.{number}\.{number}(?:-(?:alpha|beta|rc)\.{number})?", version):
    sys.exit("Expected MAJOR.MINOR.PATCH with optional -alpha.N, -beta.N or -rc.N")
if sys.argv[1:] and sys.argv[1:] != [f"v{version}"]:
    sys.exit(f"Expected tag v{version}")
print(version)
