"""Generate the macOS faces with fontTools from the Geist 1.800 variable TTF."""

import sys
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont


def build(master, style, weight):
    # Core Graphics draws heavier stems than the browser. At 2x, reducing the
    # outline weight by 90 matched text coverage at 12, 14 and 16 px. Preserve
    # the original advances and kerning so line breaks stay the same.
    root = Path(__file__).parent
    face = TTFont(root / f"Geist-{style}.ttf", recalcTimestamp=False)
    outline = instantiateVariableFont(master, {"wght": weight - 90})
    if face.getGlyphOrder() != outline.getGlyphOrder():
        raise ValueError("The variable and static fonts have different glyphs")

    glyphs = outline["glyf"]
    metrics = face["hmtx"]
    shifts = {
        name: round((metrics[name][0] - outline["hmtx"][name][0]) / 2)
        for name in face.getGlyphOrder()
    }
    for name, shift in shifts.items():
        glyph = glyphs[name]
        if glyph.isComposite():
            for component in glyph.components:
                component.x += shift - shifts[component.glyphName]
        elif glyph.numberOfContours:
            glyph.coordinates.translate((shift, 0))

    for name in shifts:
        glyph = glyphs[name]
        if glyph.numberOfContours:
            glyph.recalcBounds(glyphs)
            metrics[name] = (metrics[name][0], glyph.xMin)
    face["glyf"] = glyphs
    for record in face["name"].names:
        if record.nameID in (1, 3, 4, 6, 16):
            name = record.toUnicode().replace("Geist", "GeistMac")
            record.string = name.encode(record.getEncoding())
    face.save(root / f"GeistMac-{style}.ttf")


if __name__ == "__main__":
    master = TTFont(sys.argv[1])
    if master["name"].getDebugName(5) != "Version 1.800":
        raise ValueError("Expected Geist 1.800")
    for style, weight in [("Regular", 400), ("Medium", 500), ("SemiBold", 600)]:
        build(master, style, weight)
