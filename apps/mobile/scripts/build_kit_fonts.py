# Les fontes du kit mobile, tirées de celles du bureau (rien ne se dessine ici) :
#   - les coupes de Figtree et de Bricolage condensée que le mobile emploie, copiées telles quelles ;
#   - `TentacleIcons.ttf` : les icônes Phosphor du bureau en UNE police. Un texte change de couleur sur le
#     fil d'interface et ne coûte qu'une vue ; un SVG en coûte trois et se redessine ;
#   - `icons/glyphs.generated.ts` : le nom de chaque icône et son caractère ;
#   - `text/titleMetrics.generated.ts` : la largeur de chaque lettre des titres, pour les ajuster sans mesurer.
#
#   python3 -I apps/mobile/scripts/build_kit_fonts.py      (fonttools 4.55.3, picosvg 0.22)
import json, os, re, shutil, sys
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path
from fontTools.ttLib import TTFont
from picosvg.svg import SVG

MOBILE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KIT = os.path.join(MOBILE, "../desktop/crates/tentacle-gpui-kit/assets")
FONTS, KIT_SRC = os.path.join(MOBILE, "assets/fonts"), os.path.join(MOBILE, "src/kit")

TEXT = [f"Figtree-W{w}" for w in (400, 500, 600, 650, 700)]
# [fichier, taille à partir de laquelle il sert] : le dessin change avec le corps (axe optique).
TITLES = {"text": "BricolageCondensedText-W700", "mid": "BricolageCondensedMid-W800", "large": "BricolageCondensed-W800"}
# Ce qui n'est pas une forme d'une seule couleur, ou n'est pas une icône.
SKIP = {"tentacle-logo", "octave-logo", "octave-hint-tip", "octave-glyph", "spinner_ring-glyph"}
UPM = 1024

os.makedirs(FONTS, exist_ok=True)
for name in [*TEXT, *TITLES.values()]:
    shutil.copyfile(os.path.join(KIT, "fonts", f"{name}.ttf"), os.path.join(FONTS, f"{name}.ttf"))
shutil.copyfile(os.path.join(KIT, "fonts/OFL.txt"), os.path.join(FONTS, "OFL.txt"))
shutil.copyfile(os.path.join(KIT, "icons/LICENSE-phosphor.txt"), os.path.join(FONTS, "LICENSE-phosphor.txt"))

empty = TTGlyphPen(None).glyph()
glyphs, cmap, names = {".notdef": empty}, {}, {}
for file in sorted(os.listdir(os.path.join(KIT, "icons"))):
    name, ext = os.path.splitext(file)
    if ext != ".svg" or name in SKIP:
        continue
    # picosvg : traits → contours, arcs → courbes, un tracé par forme.
    svg = SVG.fromstring(open(os.path.join(KIT, "icons", file)).read()).topicosvg()
    x, y, w, h = svg.view_box()
    k = UPM / max(w, h)
    pen = TTGlyphPen(None)
    flip = TransformPen(Cu2QuPen(pen, 1.0, reverse_direction=True), (k, 0, 0, -k, -x * k, UPM + y * k))
    for shape in svg.shapes():
        parse_path(shape.as_path().d, flip)
    code, glyph = 0xE000 + len(names), re.sub(r"\W", "_", name)
    glyphs[glyph], cmap[code], names[name] = pen.glyph(), glyph, code

font = FontBuilder(UPM, isTTF=True)
font.setupGlyphOrder(list(glyphs))
font.setupCharacterMap(cmap)
font.setupGlyf(glyphs)
font.setupHorizontalMetrics({g: (UPM, font.font["glyf"][g].xMin if g != ".notdef" else 0) for g in glyphs})
font.setupHorizontalHeader(ascent=UPM, descent=0)
# Apple rejette l'app entière (ITMS-90853) si un de ces noms manque : famille, style, nom complet, nom PostScript. Le refus ne
# tombe qu'à l'examen, bien après l'envoi ; `theme/fonts.test.ts` y veille.
font.setupNameTable({
    "familyName": "TentacleIcons", "styleName": "Regular", "uniqueFontIdentifier": "TentacleIcons-Regular",
    "fullName": "TentacleIcons", "version": "Version 1.000", "psName": "TentacleIcons",
})
font.setupOS2(sTypoAscender=UPM, sTypoDescender=0, sTypoLineGap=0, usWinAscent=UPM, usWinDescent=0)
font.setupPost()
# Aucune date : la même source rend le même fichier, au bit près.
font.updateHead(created=0, modified=0)
font.font.recalcTimestamp = False
font.save(os.path.join(FONTS, "TentacleIcons.ttf"))

HEAD = "// Écrit par `scripts/build_kit_fonts.py` : ne se retouche pas à la main.\n"
with open(os.path.join(KIT_SRC, "icons/glyphs.generated.ts"), "w") as out:
    body = "\n".join(f'  "{n}": 0x{c:x},' for n, c in names.items())
    out.write(f"{HEAD}export const GLYPHS = {{\n{body}\n}} as const;\n")

# Du latin accentué et la ponctuation ; ce qui manque (japonais, cyrillique) s'estime (`titleFit.ts`).
def widths(file):
    face = TTFont(os.path.join(FONTS, f"{file}.ttf"))
    cut, advance, em = face.getBestCmap(), face["hmtx"], face["head"].unitsPerEm
    table = {}
    for code in sorted(cut):
        table.setdefault(round(advance[cut[code]][0] * 1000 / em), []).append(chr(code))
    return {w: "".join(chars) for w, chars in sorted(table.items())}

with open(os.path.join(KIT_SRC, "text/titleMetrics.generated.ts"), "w") as out:
    out.write(f"{HEAD}// Largeur (en millièmes du corps) → les caractères qui l'ont.\n")
    out.write("export const TITLE_WIDTHS: Record<\"text\" | \"mid\" | \"large\", Record<number, string>> = {\n")
    for cut, file in TITLES.items():
        rows = [f"{w}: {json.dumps(c, ensure_ascii=True)}," for w, c in widths(file).items() if w]
        lines = "\n".join("    " + " ".join(rows[i : i + 4]) for i in range(0, len(rows), 4))
        out.write(f"  {cut}: {{\n{lines}\n  }},\n")
    out.write("};\n")
print(len(names), "icônes ;", {f: os.path.getsize(os.path.join(FONTS, f)) for f in sorted(os.listdir(FONTS))})
