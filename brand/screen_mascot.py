"""
La mascotte qui tient un GRAND écran carré — l'écran du jumelage sur la TV : le
QR code (ou le code) s'y pose, elle passe la tête par-dessus. Mêmes pièces et
mêmes courbes que le logo ; seuls l'écran, les bras et les pattes sont
recalculés à sa taille. Repère 240 × 296.

Écrit `apps/tv/src/redesign/screens/pairing/mascotArt.generated.ts`, et la
mascotte en pied des pages d'état de la TV, contente ou en peine
(`apps/tv/src/redesign/state/stateMascot.generated.ts`), appelé par
`generate-svg.py` : rien ne s'y retouche à la main.

Chaque dessin est ROGNÉ à ce qui se voit (`BODY_BOX`, `HEAD_BOX`, `STATE_BOX`) :
la TV peint un SVG dans un bitmap à la taille de sa vue, et le vide s'y paie
comme le reste (31 Mo au jumelage sur une Apple TV 4K, 11 une fois rogné).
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

# Le plus petit cadre de chaque dessin, au demi-point près (x, y, largeur, hauteur).
BODY_BOX = (17, 83, 206, 203.5)
HEAD_BOX = (65.5, 12.5, 108, HEAD_CLIP - 12.5)
# En pied, elle sort de l'écran par le bas : ses pattes ne se peignent que jusque-là.
STATE_BOX = (55, 12.5, 130, 191.5)
# En peine : la moue, et une larme sous l'œil gauche.
SAD_MOUTH = "M 113 99 C 117 93.5, 123 93.5, 127 99"
TEAR = "M 90 99 C 86 105, 86 110, 90 111 C 94 110, 94 105, 90 99 Z"


def _pair(spec):
    (base, c1, c2), centre, r0, r1, theta, turns, cw, width = spec
    if spire_gap(r0, r1, turns) <= width_at(0.6, width, 1.5):
        raise SystemExit("spires trop serrées (mascotte à l'écran)")
    spine = arm_spine(base, c1, c2, centre, r0, r1, theta, turns, cw)
    return [spine, mirror_pts(spine)], width


def _svg(defs, art, box):
    x, y, w, h = box
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {w} {h}">'
            f'<defs>{defs}</defs>{art}</svg>')


def _box(box):
    x, y, w, h = box
    return f"{{ x: {x}, y: {y}, width: {w}, height: {h} }}"


def _state(art):
    """La mascotte du logo, en pied, à droite des pages d'état : contente, puis en peine."""
    happy = art["LOGO"]
    if happy.count(art["SMILE"]) != 1 or happy.count(f'<path d="{art["PLAY"]}"') != 1:
        raise SystemExit("le logo a changé : la moue des pages d'état ne sait plus où se poser")
    sad = (happy.replace(art["SMILE"], SAD_MOUTH)
           .replace(f'<path d="{art["PLAY"]}"', f'<path d="{TEAR}" fill="#7DD3FC"/><path d="{art["PLAY"]}"'))
    return happy, sad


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
    cheeks = "".join(f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="{colors["cheek"]}" opacity="{colors["cheekOpacity"]}"/>'
                     for cx, cy, rx, ry in art["CHEEKS"])
    def head(mouth):
        return (f'<path d="{art["HEAD"]}" fill="url(#gHd)"/><path d="{art["SHINE"]}" fill="url(#gS)"/>{cheeks}'
                f'<path d="{mouth}" fill="none" stroke="{ink}" stroke-width="3.2" stroke-linecap="round"/>{art["HAT_G"]}')
    head_defs = pick("gHd", "gS", "gH", "gV")
    eyes = ",\n".join(f'  {{ x: {cx}, y: {cy}, r: {r}, white: {{ x: {wx}, y: {wy}, r: {wr} }}, glint: {{ x: {gx}, y: {gy}, r: {gr} }} }}'
                      for (cx, cy, r), (wx, wy, wr), (gx, gy, gr) in zip(art["EYE_PUPILS"], art["EYE_WHITES"], art["EYE_GLINTS"]))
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
         "/** Ses yeux (le blanc, la pupille et son reflet) : à part, pour qu'elle cligne et regarde où il faut regarder. */\n"
         f'export const MASCOT_INK = "{ink}";\n'
         f"export const MASCOT_EYES = [\n{eyes},\n] as const;\n\n"
         "/** Les pattes, l'écran, les bras qui l'enlacent ; et le cadre que ce dessin remplit. */\n"
         f"export const MASCOT_BODY_BOX = {_box(BODY_BOX)} as const;\n"
         f'export const MASCOT_BODY =\n  {q(_svg(pick("gA", "gT", "gV"), body, BODY_BOX))};\n\n'
         "/** Le triangle de lecture, au milieu de l'écran tant qu'il n'a rien d'autre à montrer. */\n"
         f'export const MASCOT_PLAY =\n  {q(play)};\n\n'
         "/** La tête et son tricorne, sans les yeux : elle sourit, ou fait la moue ; et leur cadre, coupé au bord de l'écran. */\n"
         f"export const MASCOT_HEAD_BOX = {_box(HEAD_BOX)} as const;\n"
         f'export const MASCOT_HEAD =\n  {q(_svg(head_defs, head(art["SMILE"]), HEAD_BOX))};\n'
         f"export const MASCOT_HEAD_SAD =\n  {q(_svg(head_defs, head(FROWN), HEAD_BOX))};\n")

    happy, sad = _state(art)
    save(root / "apps/tv/src/redesign/state/stateMascot.generated.ts",
         "// GÉNÉRÉ par brand/generate-svg.py (brand/screen_mascot.py) — ne pas éditer à la main.\n\n"
         "/** La mascotte des pages d'état, dans le repère du logo (240 × 240) : le cadre que le dessin remplit. */\n"
         f"export const STATE_MASCOT_BOX = {_box(STATE_BOX)} as const;\n\n"
         f'export const STATE_MASCOT =\n  {q(_svg(art["GRADS"], happy, STATE_BOX))};\n\n'
         "/** En peine : la moue et sa larme, pour une panne. */\n"
         f'export const STATE_MASCOT_SAD =\n  {q(_svg(art["GRADS"], sad, STATE_BOX))};\n')
