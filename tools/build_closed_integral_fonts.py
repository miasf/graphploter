"""Build the single-glyph web fonts after npm install in web/.

Run with Python and fonttools[woff]. The double integral outlines and
metrics come from the KaTeX Size1 and Size2 fonts bundled with MathLive.
The horizontal ring is drawn around the math axis, as in the contour
integral. The generated fonts are distributed with the OFL notice.
"""

from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.areaPen import AreaPen
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables._g_l_y_f import flagOverlapSimple

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "web/node_modules/mathlive/fonts"
OUTPUT = ROOT / "web/public/math-display"


def ellipse(pen, x, y, rx, ry, clockwise):
    k = 0.55228475
    if clockwise:
        ry = -ry
    pen.moveTo((x + rx, y))
    pen.curveTo((x + rx, y + k * ry), (x + k * rx, y + ry), (x, y + ry))
    pen.curveTo((x - k * rx, y + ry), (x - rx, y + k * ry), (x - rx, y))
    pen.curveTo((x - rx, y - k * ry), (x - k * rx, y - ry), (x, y - ry))
    pen.curveTo((x + k * rx, y - ry), (x + rx, y - k * ry), (x + rx, y))
    pen.closePath()


def build(size, variant, radius_x, radius_y, stroke):
    source = TTFont(SOURCE / f"KaTeX_Size{size}-Regular.woff2")
    glyph_set = source.getGlyphSet()
    double_integral = source.getBestCmap()[0x222C]
    outline = glyph_set[double_integral]
    bounds = source["glyf"][double_integral]
    center_x = (bounds.xMin + bounds.xMax) / 2
    area = AreaPen(glyph_set)
    outline.draw(area)
    clockwise = area.value < 0
    pen = TTGlyphPen(glyph_set)
    outline.draw(pen)
    ring = Cu2QuPen(pen, max_err=1)
    ellipse(ring, center_x, 250, radius_x, radius_y, clockwise)
    ellipse(ring, center_x, 250, radius_x - stroke, radius_y - stroke, not clockwise)
    glyph = pen.glyph()
    glyph.flags[0] |= flagOverlapSimple

    family = f"Graphploter Closed Integral {variant.title()}"
    name = "closedDoubleIntegral"
    ascent, descent = source["hhea"].ascent, source["hhea"].descent
    builder = FontBuilder(source["head"].unitsPerEm, isTTF=True)
    builder.setupGlyphOrder([".notdef", name])
    builder.setupCharacterMap({0x222F: name})
    builder.setupGlyf({".notdef": TTGlyphPen(None).glyph(), name: glyph})
    builder.setupHorizontalMetrics({".notdef": (0, 0), name: source["hmtx"][double_integral]})
    builder.setupHorizontalHeader(ascent=ascent, descent=descent)
    builder.setupNameTable({
        "familyName": family,
        "styleName": "Regular",
        "uniqueFontIdentifier": family,
        "psName": family.replace(" ", ""),
        "copyright": source["name"].getDebugName(0),
        "licenseDescription": "SIL Open Font License, Version 1.1",
        "licenseInfoURL": "https://openfontlicense.org/",
    })
    builder.setupOS2(sTypoAscender=ascent, sTypoDescender=descent, usWinAscent=ascent, usWinDescent=-descent)
    builder.setupPost()
    builder.font["head"].created = source["head"].created
    builder.font["head"].modified = source["head"].modified
    builder.font.recalcTimestamp = False
    builder.font.flavor = "woff2"
    builder.save(OUTPUT / f"closed-integral-{variant}.woff2")


if __name__ == "__main__":
    OUTPUT.mkdir(parents=True, exist_ok=True)
    build(1, "inline", 365, 211, 42)
    build(2, "display", 495, 270, 46)
