"""Cuts LXGW WenKai Medium down to the characters fInk draws and renames it
Fink Kai, as the SIL OFL requires of a modified font with Reserved Font
Names. Needs fontTools (`pip install fonttools`).

Usage: subset-font.py LXGWWenKai-Medium.ttf

Writes assets/fonts/FinkKai-Medium.ttf. Run it again after adding Chinese
text to src/i18n.rs or src/text.rs; the glyph tests fail until you do.
"""

import re
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

root = Path(__file__).resolve().parent.parent
source = Path(sys.argv[1])
out = root / "assets/fonts/FinkKai-Medium.ttf"

chars = {chr(c) for c in range(32, 127)}
for name in ("src/i18n.rs", "src/text.rs"):
    for literal in re.findall(r'"((?:[^"\\]|\\.)*)"', (root / name).read_text(encoding="utf-8")):
        chars.update(literal)
chars = sorted(c for c in chars if c.isprintable())

options = subset.Options()
options.layout_features = ["kern", "liga", "locl"]
options.name_IDs = ["*"]
options.notdef_outline = True
font = TTFont(source)
subsetter = subset.Subsetter(options)
subsetter.populate(text="".join(chars))
subsetter.subset(font)

names = {
    1: "Fink Kai",
    2: "Regular",
    3: "Fink Kai Medium; fInk",
    4: "Fink Kai Medium",
    6: "FinkKai-Medium",
    10: "A subset of LXGW WenKai Medium by LXGW, renamed for fInk under the SIL OFL 1.1.",
    16: "Fink Kai",
    17: "Medium",
}
table = font["name"]
table.names = [n for n in table.names if n.nameID not in names and n.nameID not in (18, 21, 22, 25)]
for name_id, text in names.items():
    table.setName(text, name_id, 3, 1, 0x409)
    table.setName(text, name_id, 1, 0, 0)
for n in table.names:
    if n.nameID in (0, 5, 7, 8, 9, 10, 11, 12, 13, 14):
        continue
    if "LXGW" in n.toUnicode() or "霞鹜" in n.toUnicode():
        sys.exit(f"name {n.nameID} still carries a reserved name: {n.toUnicode()}")
font.save(out)
print(f"{out}: {len(chars)} characters, {out.stat().st_size // 1024} KB")
