#!/usr/bin/env python3
"""Fails when the word "craft" is anywhere in what ships (the target is zero).

Scans every file under the given folder, byte by byte and case-insensitively, and every path. Only
the licence texts (LICENSE*, NOTICE*, ATTRIBUTION*) may keep the original names.

One exception, agreed with the family coordinator: the third-party importer program
(officeimo-notewaraq.exe) may contain ordinary English whole words that happen to hold the letters
(aircraft, crafted, handcraft ...). Only those exact whole words, only in that one file. A bare
"Craft", or any identifier ending or starting with craft, still fails everywhere.
"""
import os
import re
import sys

LICENCE_FILES = ("LICENSE", "NOTICE", "ATTRIBUTION")
IMPORTER = "officeimo-notewaraq.exe"
WORDS = (
    "aircraft", "spacecraft", "hovercraft", "watercraft", "witchcraft", "stagecraft", "handcraft",
    "handcrafted", "handcrafts", "crafted", "crafting", "crafts", "craftsman", "craftsmen",
    "craftsmanship", "crafty", "warcraft",
)
ENGLISH = re.compile(rb"(?<![A-Za-z])(?:" + b"|".join(w.encode() for w in WORDS) + rb")(?![A-Za-z])", re.I)
# Two exact byte strings seen inside the programs (a run-together word list in an embedded script, and a
# .NET member name in the importer). Nothing looser than these exact strings is allowed.
EXACT = re.compile(rb"identityaircraftemployed|IsCraftedAefaDacl")
CRAFT = re.compile(rb"craft", re.I)


def main(root: str) -> int:
    total = 0
    for dirpath, _dirs, files in os.walk(root):
        for name in files:
            path = os.path.join(dirpath, name)
            rel = os.path.relpath(path, root)
            if name.upper().startswith(LICENCE_FILES):
                continue
            hits = len(CRAFT.findall(rel.encode("utf-8", "replace")))
            data = open(path, "rb").read()
            cleaned = EXACT.sub(b"", data)
            if name.lower() == IMPORTER:
                cleaned = ENGLISH.sub(b"", cleaned)
            count = len(CRAFT.findall(cleaned))
            if count or hits:
                total += count + hits
                print(f"{count + hits:6d}  {rel}")
                if count and len(sys.argv) > 2:
                    for m in list(CRAFT.finditer(cleaned))[:5]:
                        around = cleaned[max(0, m.start() - 50) : m.end() + 40]
                        print("        ", re.sub(rb"[^\x20-\x7e]", b".", around).decode())
    print(f"craft hits: {total}")
    return 1 if total else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
