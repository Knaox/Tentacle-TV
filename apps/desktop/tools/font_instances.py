# Instances STATIQUES des polices variables du web (theme/fonts.css) pour GPUI :
# Core Text (GPUI 0.2.2) ne pose pas l axe wght. Mêmes fichiers que le web
# (@fontsource-variable 5.3.0, sous-ensemble latin). Lancer depuis apps/desktop-gpui :
#   python3 -I tools/font_instances.py <node_modules>/@fontsource-variable assets/fonts
# (fonttools 4.55.3 + brotli 1.1.0). Licence des polices : SIL OFL 1.1.
import sys, os
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

src_dir, out_dir = sys.argv[1], sys.argv[2]
JOBS = [
    ("figtree/files/figtree-latin-wght-normal.woff2", "Figtree", [400, 500, 600, 650, 700, 800], {}),
    ("bricolage-grotesque/files/bricolage-grotesque-latin-wght-normal.woff2", "Bricolage Grotesque", [500, 600, 650, 700, 740, 780, 800], {}),
    # Les titres de la « Mue » : largeur 75, dessin des grands corps ; 300 pour les mentions d'un générique.
    ("bricolage-grotesque/files/bricolage-grotesque-latin-standard-normal.woff2", "Bricolage Condensed", [300, 700, 800], {"wdth": 75, "opsz": 96}),
    # Le navigateur règle l'axe optique sur la taille du texte, GPUI non : un dessin par famille de tailles.
    ("bricolage-grotesque/files/bricolage-grotesque-latin-standard-normal.woff2", "Bricolage Condensed Mid", [300, 700, 800], {"wdth": 75, "opsz": 48}),
    ("bricolage-grotesque/files/bricolage-grotesque-latin-standard-normal.woff2", "Bricolage Condensed Text", [300, 700], {"wdth": 75, "opsz": 27}),
]
only = sys.argv[3:]  # facultatif : les seuls fichiers à refaire (« BricolageCondensed-W300 »)
os.makedirs(out_dir, exist_ok=True)
for rel, family, weights, axes in JOBS:
    for w in weights:
        if only and f"{family.replace(' ', '')}-W{w}" not in only:
            continue
        f = TTFont(os.path.join(src_dir, rel))
        f.flavor = None
        inst = instancer.instantiateVariableFont(f, {"wght": w, **axes})
        if axes:
            # Nommée d'après sa largeur, pas d'après la table de la police variable.
            if "STAT" in inst:
                del inst["STAT"]
            inst["OS/2"].usWidthClass = 3
        style = f"W{w}"
        ps = family.replace(" ", "") + "-" + style
        name = inst["name"]
        for rec in list(name.names):
            if rec.nameID in (1, 2, 3, 4, 6, 16, 17, 25):
                name.removeNames(nameID=rec.nameID)
        for nid, val in ((1, family), (2, "Regular"), (3, ps), (4, f"{family} {style}"), (6, ps), (16, family), (17, style)):
            name.setName(val, nid, 3, 1, 0x409)
            name.setName(val, nid, 1, 0, 0)
        inst["OS/2"].usWeightClass = w
        inst["OS/2"].fsSelection &= ~0b1100001  # ni italique, ni gras, ni regular forcés
        inst["head"].macStyle = 0
        out = os.path.join(out_dir, f"{ps}.ttf")
        inst.save(out)
        print(out, os.path.getsize(out))
