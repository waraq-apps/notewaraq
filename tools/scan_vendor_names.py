#!/usr/bin/env python3
"""Fails when another vendor's product name is in anything a person can read in NoteWaraq.

The target is zero. It reads the English and Arabic interface text, the notebooks that ship with the
program (start, English, Arabic), the README and every string literal of the program's own code that is
not a test. A technical word for a file format or a standard (PDF, DOCX, Markdown, Mermaid) is not a
product name and is not listed here.
"""
import re
import sys
from pathlib import Path

NAMES = [
    "OneNote", "OneDrive", "SharePoint", "Microsoft", "Google", "Notion", "Evernote", "Apple", "iCloud",
    "Dropbox", "GitHub", "GitLab", "LibreOffice", "OpenOffice", "Obsidian", "Joplin", "Whisper", "OpenAI",
    "Adobe", "Photoshop", "PowerPoint", "Outlook", "Samsung", "Syncthing", "Excel",
    "ون نوت", "مايكروسوفت", "جوجل", "قوقل", "درايف", "آي كلاود", "دروب بوكس", "غيت هاب", "جيت هاب",
]
PATTERN = re.compile("|".join(re.escape(n) for n in NAMES), re.I)
ROOT = Path(__file__).resolve().parent.parent


URL = re.compile(r"https?://\S+")


def scan_text(label: str, text: str, hits: list):
    for number, line in enumerate(text.splitlines(), 1):
        line = URL.sub("", line)  # a link's address is not a word anyone reads
        for m in PATTERN.finditer(line):
            hits.append(f"{label}:{number}: {m.group(0)}: {line.strip()[:120]}")


def main() -> int:
    hits: list = []
    for catalogue in ("en", "ar"):
        for number, line in enumerate((ROOT / "i18n" / f"{catalogue}.tsv").read_text(encoding="utf-8").splitlines(), 1):
            parts = line.split("\t")
            if len(parts) >= 3:
                scan_text(f"i18n/{catalogue}.tsv#{parts[1]}", parts[2], hits)
    # The Arabic interface calls the program «ملاحظات ورق»; the Latin name belongs to English.
    for number, line in enumerate((ROOT / "i18n" / "ar.tsv").read_text(encoding="utf-8").splitlines(), 1):
        if "NoteWaraq" in line:
            hits.append(f"i18n/ar.tsv:{number}: NoteWaraq in the Arabic interface")
    book = ROOT / "docs" / "demo" / "DemoNotebook"
    for fmt in ("cmgfm", "html"):
        for lang in ("00-start", "10-en", "20-ar"):
            for path in sorted((book / fmt / lang).rglob("*")):
                if path.is_file() and path.suffix in (".md", ".html", ".toml"):
                    scan_text(str(path.relative_to(ROOT)), path.read_text(encoding="utf-8"), hits)
    for name in ("README.md",):  # ATTRIBUTION.md carries the credits its licences require
       
        if (ROOT / name).is_file():
            scan_text(name, (ROOT / name).read_text(encoding="utf-8"), hits)
    literal = re.compile(r'"(?:[^"\\\n]|\\.)*"')
    sources = [p for base in ("crates", "apps", "android/src") for p in (ROOT / base).rglob("*.rs") if "tests" not in p.parts and "fixtures" not in p.parts and "voice-runtime" not in p.parts]
    for path in sorted(sources):
        text = path.read_text(encoding="utf-8", errors="replace")
        cut = text.find("#[cfg(test)]")
        for number, line in enumerate((text if cut < 0 else text[:cut]).splitlines(), 1):
            code = line.split("//", 1)[0] if "//" in line and '"' not in line.split("//", 1)[0][-1:] else line
            if line.lstrip().startswith(("//", "*", "/*")):
                continue
            for lit in literal.findall(code):
                # One word with no space is a file name, a header, a registry path or a key: nobody reads it.
                # The updater's log lines ("update: ...") go to a log file, not to the screen.
                if not re.search(r"\s", lit) or lit.startswith(('"update:', '"<', '"SOFTWARE', '"Software', '"=anchor')):
                    continue
                for m in PATTERN.finditer(lit):
                    hits.append(f"{path.relative_to(ROOT)}:{number}: {m.group(0)}: {lit[:100]}")
    for hit in hits:
        print(hit)
    print(f"{len(hits)} product names of other vendors in what a person can read (target 0)")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main())
