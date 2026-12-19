#!/usr/bin/env python3
"""Check relative Markdown links and image references without network access."""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
SKIP_DIRS = {".git", ".venv", "__pycache__"}
LINK_RE = re.compile(r"(?<!!)\[[^\]]*\]\(([^)]+)\)|!\[[^\]]*\]\(([^)]+)\)")
ERRORS = []
CHECKED = 0


def slug(text: str) -> str:
    text = re.sub(r"<[^>]+>", "", text).strip().lower()
    text = re.sub(r"[^\w\- ]", "", text)
    return re.sub(r"\s+", "-", text)


def anchors(path: Path) -> set[str]:
    result = set()
    counts = {}
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        match = re.match(r"^#{1,6}\s+(.+?)\s*#*\s*$", line)
        if not match:
            continue
        base = slug(match.group(1))
        count = counts.get(base, 0)
        counts[base] = count + 1
        result.add(base if count == 0 else f"{base}-{count}")
    return result


for source in ROOT.rglob("*.md"):
    if any(part in SKIP_DIRS for part in source.parts):
        continue
    content = source.read_text(encoding="utf-8", errors="replace")
    for match in LINK_RE.finditer(content):
        target = (match.group(1) or match.group(2) or "").strip().strip("<>")
        if not target or target.startswith(("http://", "https://", "mailto:", "tel:", "data:")):
            continue
        if target.startswith("#"):
            destination, fragment = source, target[1:]
        else:
            path_part, sep, fragment = target.partition("#")
            destination = (source.parent / path_part.split("?", 1)[0]).resolve()
            fragment = fragment if sep else ""
        CHECKED += 1
        if not destination.resolve().is_relative_to(ROOT.resolve()):
            ERRORS.append(f"{source.relative_to(ROOT)}: target escapes repository root: {target}")
        elif not destination.exists():
            ERRORS.append(f"{source.relative_to(ROOT)}: missing target {target}")
        elif fragment and destination.is_file() and destination.suffix.lower() == ".md":
            if slug(fragment) not in anchors(destination):
                ERRORS.append(f"{source.relative_to(ROOT)}: missing anchor {target}")

print(f"Local Markdown links checked: {CHECKED}")
if ERRORS:
    for error in ERRORS:
        print("ERROR:", error)
    print(f"FAIL: {len(ERRORS)} broken local link(s)")
    sys.exit(1)
print("PASS: all checked local Markdown links resolve")
