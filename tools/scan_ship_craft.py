#!/usr/bin/env python3
"""Fails when the word "craft" is anywhere in what ships (the target is zero).

Scans every file under the given folder, byte by byte and case-insensitively, and every path. Only
the licence texts (LICENSE*, NOTICE*, ATTRIBUTION*) may keep the original names. Ordinary English
words that contain the letters (aircraft, spacecraft, crafted ...) are not product names and are
ignored, which matters for the word lists and framework strings inside third-party programs.
"""
import os
import re
import sys

LICENCE_FILES = ("LICENSE", "NOTICE", "ATTRIBUTION")
ENGLISH = re.compile(rb"(?:air|space|hover|hand|witch|water|stage|war)craft|crafted|crafting|craftsm[ae]n|crafty", re.I)
CRAFT = re.compile(rb"craft", re.I)


def main(root: str) -> int:
    total = 0
    for dirpath, _dirs, files in os.walk(root):
        for name in files:
            path = os.path.join(dirpath, name)
            rel = os.path.relpath(path, root)
            if name.upper().startswith(LICENCE_FILES):
                continue
            hits = len(CRAFT.findall(ENGLISH.sub(b"", rel.encode("utf-8", "replace"))))
            data = open(path, "rb").read()
            cleaned = ENGLISH.sub(b"", data)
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
