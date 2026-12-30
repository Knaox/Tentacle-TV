"""
La mascotte qui tient un GRAND écran carré — l'écran du jumelage sur la TV : le
QR code (ou le code) s'y pose, elle passe la tête par-dessus. Mêmes pièces et
mêmes courbes que le logo ; seuls l'écran, les bras et les pattes sont
recalculés à sa taille. Repère 240 × 296.

Écrit `apps/tv/src/redesign/screens/pairing/mascotArt.generated.ts`, appelé par
`generate-svg.py` : rien ne s'y retouche à la main.
"""
import json, re
from geometry import arm_spine, tapered, suckers, mirror_pts, spire_gap, width_at, save

W, H = 240, 296
SCREEN = {"x": 44, "y": 104, "size": 152, "rx": 20, "frame": 5}
# La tête s'arrête au bord de l'écran : les épaules ne se voient pas.
HEAD_CLIP = 101.5

ARM = (((90, 91.5), (55, 84), (41, 110)), (28, 184), 14, 8.2, 0.0, .68, True, 15)
LEG = (((92, 214), (74, 240), (76, 258)), (94, 272), 14, 8.5, 2.80, .55, False, 13)

# Les dégradés du logo, étirés au nouveau cadre.
STRETCH = {
    'x1="46" y1="26" x2="196" y2="214"': 'x1="36" y1="26" x2="206" y2="270"',
    'y1="118" x2="0" y2="230"': 'y1="112" x2="0" y2="262"',
    'y1="104" x2="0" y2="196"': 'y1="104" x2="0" y2="256"',
}

FROWN = "M 114 99 C 117.5 94, 122.5 94, 126 99"


def _pair(spec):
    (base, c1, c2), centre, r0, r1, theta, turns, cw, width = spec
    if spire_gap(r0, r1, turns) <= width_at(0.6, width, 1.5):
        raise SystemExit("spires trop serrées (mascotte à l'écran)")
    spine = arm_spine(base, c1, c2, centre, r0, r1, theta, turns, cw)
    return [spine, mirror_pts(spine)], width


def _svg(defs, art):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}">'
            f'<defs>{defs}</defs>{art}</svg>')


def write(root, art):
    grads = art["GRADS"]
    for before, after in STRETCH.items():
        if before not in grads:
            raise SystemExit(f"dégradé du logo introuvable : {before}")
        grads = grads.replace(before, after)
    by_id = {gid: whole for whole, gid in re.findall(r'(?s)(<linearGradient id="(\w+)".*?</linearGradient>)', grads)}
    pick = lambda *ids: "".join(by_id[gid] for gid in ids)

    arms, arm_width = _pair(ARM)
    legs, leg_width = _pair(LEG)
    cups = [cup for spine in arms for cup in suckers(spine, arm_width, (120, 180), count=5, start=.3, end=.86)]
    paths = lambda spines, width: "".join(f'<path d="{tapered(spine, width)}"/>' for spine in spines)
    rect = lambda fill, extra="": (f'<rect x="{SCREEN["x"]}" y="{SCREEN["y"]}" width="{SCREEN["size"]}" height="{SCREEN["size"]}" '
                                   f'rx="{SCREEN["rx"]}" fill="{fill}"{extra}/>')
    colors = art["COLORS"]
    body = (f'<g fill="url(#gA)">{paths(legs, leg_width)}</g>'
            + rect("url(#gT)") + rect("none", f' stroke="url(#gV)" stroke-width="{SCREEN["frame"]}"')
            + f'<g fill="url(#gA)">{paths(arms, arm_width)}</g>'
            f'<g fill="{colors["sucker"]}" opacity="{colors["suckerOpacity"]}">'
            + "".join(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}"/>' for x, y, r in cups) + "</g>")

    ink = art["INK"]
    whites = "".join(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#fff"/>' for cx, cy, r in art["EYE_WHITES"])
    cheeks = "".join(f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="{colors["cheek"]}" opacity="{colors["cheekOpacity"]}"/>'
                     for cx, cy, rx, ry in art["CHEEKS"])
    def head(mouth):
        return (f'<path d="{art["HEAD"]}" fill="url(#gHd)"/><path d="{art["SHINE"]}" fill="url(#gS)"/>{whites}{cheeks}'
                f'<path d="{mouth}" fill="none" stroke="{ink}" stroke-width="3.2" stroke-linecap="round"/>{art["HAT_G"]}')
    head_defs = pick("gHd", "gS", "gH", "gV")
    eyes = ",\n".join(f'  {{ x: {cx}, y: {cy}, r: {r}, glint: {{ x: {gx}, y: {gy}, r: {gr} }} }}'
                      for (cx, cy, r), (gx, gy, gr) in zip(art["EYE_PUPILS"], art["EYE_GLINTS"]))
    # Centré sur le play du logo, dans son propre cadre : il se pose où l'on veut.
    play = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="78 100 100 100"><defs>{pick("gP")}</defs>'
            f'<path d="{art["PLAY"]}" fill="url(#gP)" stroke="url(#gP)" stroke-width="10" stroke-linejoin="round"/></svg>')
    q = lambda text: json.dumps(text, ensure_ascii=False)
    save(root / "apps/tv/src/redesign/screens/pairing/mascotArt.generated.ts",
         "// GÉNÉRÉ par brand/generate-svg.py (brand/screen_mascot.py) — ne pas éditer à la main.\n\n"
         "/** Le repère du dessin, l'écran carré qu'elle tient, et où sa tête s'arrête (le bord de l'écran). */\n"
         f"export const MASCOT_BOX = {{ width: {W}, height: {H} }} as const;\n"
         f'export const MASCOT_SCREEN = {{ x: {SCREEN["x"]}, y: {SCREEN["y"]}, size: {SCREEN["size"]}, rx: {SCREEN["rx"]} }} as const;\n'
         f"export const MASCOT_HEAD_CLIP = {HEAD_CLIP};\n\n"
         "/** Ses pupilles et leur reflet : à part, pour qu'elle regarde où il faut regarder. */\n"
         f'export const MASCOT_INK = "{ink}";\n'
         f"export const MASCOT_EYES = [\n{eyes},\n] as const;\n\n"
         "/** Les pattes, l'écran, les bras qui l'enlacent. */\n"
         f'export const MASCOT_BODY =\n  {q(_svg(pick("gA", "gT", "gV"), body))};\n\n'
         "/** Le triangle de lecture, au milieu de l'écran tant qu'il n'a rien d'autre à montrer. */\n"
         f'export const MASCOT_PLAY =\n  {q(play)};\n\n'
         "/** La tête et son tricorne, sans les pupilles : elle sourit, ou fait la moue. */\n"
         f'export const MASCOT_HEAD =\n  {q(_svg(head_defs, head(art["SMILE"])))};\n'
         f"export const MASCOT_HEAD_SAD =\n  {q(_svg(head_defs, head(FROWN)))};\n")
