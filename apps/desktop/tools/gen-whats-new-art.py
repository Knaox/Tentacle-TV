#!/usr/bin/env python3
"""Les FILMS IMAGINAIRES des nouveautés : douze paysages dessinés ici, jamais l'affiche d'un vrai film.

    python3 apps/desktop/tools/gen-whats-new-art.py [dossier]

Chaque image est large (480 × 270, rendue au double) et son sujet tient au milieu : la même sert d'affiche, coupée
à 2:3, et de décor. Douze teintes, une par tranche du cercle : rangées par couleur, elles font l'arc-en-ciel.
Écrit `crates/tentacle-gpui-accounts/assets/whats-new/<nom>.webp`. Demande rsvg-convert, magick et cwebp.
"""
import random
import subprocess
import sys
import tempfile
from pathlib import Path

from whats_new_brushes import H, W, birds, disc, fill, halo, pines, ridge, shape, sky, stars

OUT = Path(__file__).resolve().parents[1] / "crates/tentacle-gpui-accounts/assets/whats-new"


def volcano():
    defs = sky((0, "#2a0510"), (0.55, "#8f1420"), (1, "#f0503a")) + halo("fire", "#ffb35a") + halo("smoke", "#4b1018", 0.95)
    lava = "M240 96C236 128 252 140 243 166C236 188 254 204 246 236L262 270L228 270C236 240 226 214 232 190C238 164 226 140 234 96Z"
    return defs, "".join([
        fill(), stars(3, 26, 90, "#ffd9c4"),
        disc(205, 40, 62, "url(#smoke)"), disc(268, 24, 78, "url(#smoke)"), disc(238, 62, 44, "url(#smoke)"),
        disc(240, 96, 88, "url(#fire)", 0.9),
        ridge(11, 214, 16, "#6d1220", 0.75),
        shape("M96 270C160 220 196 150 220 98Q240 108 260 98C286 152 322 222 392 270Z", "#3d0a16"),
        shape("M240 106C300 160 330 226 392 270L262 270Z", "#24050d", 0.7),
        shape(lava, "#ff7a3c"), shape("M239 98C239 130 247 142 240 168C235 190 247 206 241 236L246 270L236 270C240 240 233 214 236 190C240 164 233 140 237 98Z", "#ffe0a0"),
        "".join(disc(x, y, r, "#ffc46b") for x, y, r in ((214, 70, 2), (226, 48, 1.6), (252, 52, 2.2), (268, 74, 1.7), (240, 34, 1.5), (284, 58, 1.2), (200, 86, 1.3))),
        ridge(12, 258, 10, "#1a0309"),
    ])


def dunes():
    defs = sky((0, "#e0532a"), (0.6, "#f9914a"), (1, "#ffc98a")) + halo("sun", "#fff0c9")
    rider = "M236 176l3-9 4-2 2-7a3 3 0 1 1 4 2l0 7 6 3 8 0 4-5 2 1-1 6 2 14-2 0-3-10-10 1-3 10-2 0 0-10-5 0-4 9-2 0 2-10z"
    return defs, "".join([
        fill(), disc(240, 112, 150, "url(#sun)", 0.8), disc(240, 112, 56, "#fff3d6"),
        ridge(21, 172, 14, "#ef7a3d", 0.75, 1.4),
        shape("M0 206C90 158 170 182 250 190C340 199 400 158 480 172L480 270L0 270Z", "#d2542a"),
        shape("M250 190C340 199 400 158 480 172L480 270L330 270C340 236 300 210 250 190Z", "#a93a1f"),
        shape(rider, "#4a1410"),
        shape("M0 240C110 204 200 226 300 244C370 256 430 238 480 226L480 270L0 270Z", "#7c2417"),
        shape("M0 262C120 236 210 256 300 270L0 270Z", "#52140f"),
        birds((318, 74, 8), (338, 64, 6), (352, 80, 5), color="#6b1e14"),
    ])


def sail():
    defs = sky((0, "#b8480f"), (0.5, "#f59a23"), (1, "#ffdf8d")) + halo("sun", "#fff6cf")
    ripple = "".join(
        f'<rect x="{240 - w / 2:.0f}" y="{y}" width="{w}" height="2.2" rx="1.1" fill="#fff0bd" fill-opacity="{a}"/>'
        for y, w, a in ((186, 150, 0.8), (194, 104, 0.7), (203, 132, 0.55), (213, 76, 0.5), (224, 110, 0.35), (237, 60, 0.3))
    )
    return defs, "".join([
        fill(), disc(240, 178, 170, "url(#sun)", 0.85), disc(240, 172, 58, "#fff4cd"),
        ridge(31, 176, 9, "#c9621a", 0.55),
        f'<rect y="178" width="{W}" height="92" fill="#c25a12"/>', f'<rect y="178" width="{W}" height="92" fill="#6f2608" fill-opacity=".35"/>', ripple,
        shape("M243 78L243 186L296 186C290 146 272 104 243 78Z", "#fff8e6"), shape("M237 96L237 186L200 186C206 152 220 120 237 96Z", "#ffe2a8"),
        shape("M190 192L304 192C298 210 284 216 268 216L222 216C206 216 196 208 190 192Z", "#4b1a08"),
        '<rect x="238.6" y="72" width="3" height="122" fill="#4b1a08"/>',
        birds((150, 88, 9), (172, 74, 6), (352, 96, 7), color="#5d2208"),
    ])


def wheat():
    defs = sky((0, "#f3b61f"), (0.6, "#ffdc62"), (1, "#fff2b0")) + halo("sun", "#ffffff")
    dice = random.Random(41)
    blades = "".join(
        f'<path d="M{x} 272Q{x + 3} {y + 18} {x + dice.uniform(-5, 9):.0f} {y}" stroke="{dice.choice(["#8f5a07", "#b57a0c", "#6f4305"])}" stroke-width="2" fill="none"/>'
        for x, y in ((i * 5, dice.uniform(226, 246)) for i in range(97))
    )
    crown = "".join(disc(x, y, r, c) for x, y, r, c in (
        (240, 112, 40, "#6d7a12"), (212, 126, 28, "#5c690d"), (268, 128, 30, "#5c690d"), (226, 96, 26, "#82901a"), (256, 98, 28, "#82901a"), (240, 84, 20, "#97a525")))
    return defs, "".join([
        fill(), disc(330, 74, 96, "url(#sun)", 0.8), disc(330, 74, 24, "#fffbe4"),
        ridge(42, 186, 12, "#e2a91d", 0.8, 1.5), ridge(43, 206, 12, "#d08f12", 1, 1.5),
        shape("M233 206C238 176 236 150 232 132L248 132C245 150 245 178 252 206Z", "#5b3a08"), crown,
        shape("M0 226C120 198 200 212 300 214C380 216 440 204 480 212L480 270L0 270Z", "#c07c0c"), blades,
        birds((128, 70, 9), (150, 58, 6), (168, 76, 5), color="#7a4d06"),
    ])


def clearing():
    defs = sky((0, "#062417"), (0.6, "#0f5a36"), (1, "#3d9a55")) + halo("lamp", "#ffe08a") + halo("fly", "#e9ff9a")
    dice = random.Random(51)
    flies = "".join(
        disc(x, y, 6, "url(#fly)", 0.8) + disc(x, y, 1.2, "#fbffd0")
        for x, y in ((dice.uniform(150, 330), dice.uniform(120, 250)) for _ in range(22))
    )
    return defs, "".join([
        fill(), stars(52, 40, 90, "#d8ffe2"), disc(292, 52, 15, "#eafbd8"), disc(286, 49, 14, "#0a3522", 0.95),
        ridge(53, 150, 26, "#0f4a2f", 0.8), pines(54, 26, 190, 26, "#0b3a25"), pines(55, 19, 214, 38, "#072a1a", 52),
        shape("M0 214C140 198 330 198 480 214L480 270L0 270Z", "#0c4428"),
        disc(240, 190, 92, "url(#lamp)", 0.75),
        shape("M208 212L208 180L240 154L272 180L272 212Z", "#3a2413"), shape("M200 184L240 148L280 184L274 189L240 159L206 189Z", "#1d1008"),
        '<rect x="233" y="182" width="16" height="16" rx="1.5" fill="#ffe28c"/><path d="M241 182v16M233 190h16" stroke="#3a2413" stroke-width="1.6"/>',
        '<rect x="256" y="152" width="7" height="16" fill="#1d1008"/>',
        shape("M236 212L252 212C262 236 292 252 320 270L214 270C230 250 236 232 236 212Z", "#e8d98a", 0.35),
        pines(56, 9, 282, 58, "#031509", 96), flies,
    ])


def bridge():
    defs = sky((0, "#123c06"), (0.55, "#5a8f16"), (1, "#c6e05a")) + halo("moon", "#f9ffd2")
    pads = "".join(f'<ellipse cx="{x}" cy="{y}" rx="{r}" ry="{r * 0.28:.1f}" fill="#2f6010"/>' for x, y, r in (
        (110, 226, 26), (166, 244, 20), (330, 236, 24), (388, 220, 20), (282, 256, 18), (70, 252, 24), (430, 250, 28)))
    lotus = "".join(shape(f"M{x} {y}q-9-4-8-12q6 2 8 8q-1-10 0-14q6 5 3 14q3-6 9-8q0 9-12 12z", "#ffd3e6") for x, y in ((166, 242), (331, 234), (72, 250)))
    canes = "".join(f'<path d="M{x} 272Q{x + b} 130 {x + b * 1.6} -6" stroke="{c}" stroke-width="{w}" fill="none"/>' for x, b, w, c in (
        (24, 10, 9, "#1d4a08"), (52, 6, 6, "#2c620d"), (446, -12, 9, "#1d4a08"), (420, -5, 6, "#2c620d"), (92, 8, 4, "#3c7a14"), (386, -8, 4, "#3c7a14")))
    return defs, "".join([
        fill(), disc(240, 96, 120, "url(#moon)", 0.75), disc(240, 96, 40, "#fbffdf"), ridge(61, 176, 14, "#3f7a14", 0.7),
        f'<rect y="196" width="{W}" height="74" fill="#55911a"/><ellipse cx="240" cy="226" rx="46" ry="13" fill="#f3ffc4" fill-opacity=".55"/>',
        shape("M136 204Q240 118 344 204L330 204Q240 142 150 204Z", "#7a1d18"),
        "".join(f'<rect x="{x}" y="{y}" width="3" height="20" fill="#7a1d18"/>' for x, y in ((166, 163), (194, 146), (238, 137), (283, 146), (311, 163))),
        '<path d="M150 180Q240 100 330 180" stroke="#7a1d18" stroke-width="3.4" fill="none"/>',
        pads, lotus, canes,
    ])


def whale():
    defs = sky((0, "#4fd6cf"), (0.45, "#0f8d95"), (1, "#033a4a")) + halo("day", "#eafff4")
    rays = "".join(shape(f"M{x} -4L{x + 26} -4L{x + 26 + s} 270L{x - 20 + s} 270Z", "#d6fff5", 0.09) for x, s in ((90, -80), (150, -36), (214, 6), (280, 46), (350, 90)))
    body = "M116 150C132 112 196 96 262 106C314 114 346 134 372 132C384 118 402 108 420 108C414 120 408 128 400 136C410 142 418 152 420 166C402 164 386 156 376 146C342 178 268 194 206 188C152 183 118 172 116 150Z"
    grooves = "".join(f'<path d="M{132 + i * 4} {166 + i * 3.4:.1f}Q{188 + i * 5} {180 + i * 1.6:.1f} {246 + i * 3} {172 + i * 2.4:.1f}" stroke="#0b5666" stroke-opacity=".5" stroke-width="1.2" fill="none"/>' for i in range(4))
    bubbles = "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="#d8fff6" stroke-opacity=".75" stroke-width="1.1"/>' for x, y, r in ((104, 118, 4), (96, 96, 2.8), (110, 82, 5), (98, 62, 2.2), (120, 48, 3.4)))
    return defs, "".join([
        fill(), disc(240, -10, 210, "url(#day)", 0.7), rays,
        shape(body, "#0a5062"), shape("M116 150C132 170 176 176 226 174C280 172 332 158 372 134C344 176 268 194 206 188C152 183 118 172 116 150Z", "#c9f3ea", 0.9),
        grooves, shape("M208 176C214 200 196 222 172 232C172 210 178 192 188 176Z", "#073f4f"), disc(152, 146, 3.4, "#021f29"), disc(151, 145, 1, "#fff"),
        bubbles, ridge(71, 246, 12, "#02303d", 0.9), ridge(72, 262, 9, "#01212c"),
    ])


def aurora():
    defs = sky((0, "#041d3f"), (0.6, "#0a5b86"), (1, "#7fd3ea")) + sky((0, "#7cf5e0"), (1, "#2aa7d8"), name="veil") + halo("glow", "#ffdf9a")
    veils = "".join(
        f'<path d="{d}" stroke="url(#veil)" stroke-width="{w}" stroke-opacity="{a}" fill="none" stroke-linecap="round" filter="url(#soft)"/>'
        for d, w, a in (("M-20 96C80 30 150 120 240 70S400 20 500 76", 34, 0.55), ("M-20 62C90 110 170 24 262 48S420 96 500 34", 18, 0.5)))
    return defs + '<filter id="soft" x="-20%" y="-60%" width="140%" height="220%"><feGaussianBlur stdDeviation="7"/></filter>', "".join([
        fill(), stars(81, 70, 130), veils,
        shape("M60 220L150 104L186 150L240 78L306 160L340 126L430 220Z", "#0c4a72"),
        shape("M150 104L186 150L170 160L156 148L140 162L122 140ZM240 78L282 130L262 140L244 122L226 142L206 122Z", "#e8fbff"),
        shape("M340 126L366 152L350 160L336 150L322 146Z", "#e8fbff"),
        shape("M0 212C120 190 340 190 480 210L480 270L0 270Z", "#cdeef7"), shape("M0 236C140 214 320 222 480 238L480 270L0 270Z", "#8fcbe0"),
        disc(240, 226, 54, "url(#glow)", 0.9), shape("M208 240L240 196L272 240Z", "#e2562f"), shape("M240 196L272 240L252 240Z", "#a8361c"), shape("M232 240L240 214L248 240Z", "#ffe6a6"),
        pines(82, 15, 236, 22, "#0a3a57", 70),
    ])


def lighthouse():
    defs = sky((0, "#050f3a"), (0.6, "#1a3f9e"), (1, "#5c8ff0")) + halo("lamp", "#fff3c0") + sky((0, "#fff3c0"), (1, "#0c1f5c"), name="beam", x2=1, y2=0)
    waves = "".join(
        f'<path d="M0 {y}' + "".join(f"q15 -{s} 30 0t30 0" for _ in range(8)) + f'V270H0Z" fill="{c}"/>'
        for y, s, c in ((214, 7, "#1c3f98"), (230, 9, "#142f7a"), (248, 11, "#0b1d55")))
    return defs, "".join([
        fill(), stars(91, 80, 170), disc(112, 58, 20, "#e6edff"), disc(104, 54, 18, "#0b1f5c", 0.92),
        '<path d="M250 84L480 34L480 130Z" fill="url(#beam)" fill-opacity=".75"/>', '<path d="M236 84L0 118L0 60Z" fill="#fff3c0" fill-opacity=".16"/>',
        shape("M150 226C176 198 206 192 244 192C288 192 312 204 336 226Z", "#0a1744"),
        shape("M226 200L232 98L256 98L262 200Z", "#f2f5ff"), shape("M244 98L256 98L262 200L244 200Z", "#b9c7ef"),
        shape("M230.500 124L257.500 124L259 146L229 146ZM227.800 168L260.200 168L261.300 188L226.700 188Z", "#e0392f"),
        disc(244, 84, 46, "url(#lamp)"), '<rect x="233" y="76" width="22" height="20" rx="2" fill="#fff8da"/>',
        shape("M229 78L244 62L259 78Z", "#e0392f"), '<rect x="227" y="95" width="34" height="5" rx="1.500" fill="#0a1744"/>', waves,
    ])


def city():
    defs = sky((0, "#14063c"), (0.6, "#4a1a9c"), (1, "#b05ce8")) + halo("moon", "#f3dcff")
    dice, near, far, lights = random.Random(101), [], [], []
    x = -6
    while x < W:
        w, h = dice.randint(26, 46), dice.randint(70, 128)
        far.append(f'<rect x="{x}" y="{236 - h}" width="{w - 2}" height="{h + 40}" fill="#33117a"/>')
        x += w
    x = -10
    while x < W:
        w, h = dice.randint(34, 58), dice.randint(36, 96)
        if not 196 < x + w / 2 < 284:
            near.append(f'<rect x="{x}" y="{250 - h}" width="{w - 3}" height="{h + 30}" fill="#190850"/>')
            for wx in range(x + 6, x + w - 9, 9):
                for wy in range(250 - h + 8, 262, 12):
                    if dice.random() < 0.42:
                        lights.append(f'<rect x="{wx}" y="{wy}" width="4.500" height="6" fill="{dice.choice(["#ffd98a", "#ff8fd0", "#8fe3ff"])}" fill-opacity="{dice.uniform(0.6, 1):.2f}"/>')
        x += w
    tower = "M226 270L226 122L232 116L232 92L239 84L239 52L241 52L241 84L248 92L248 116L254 122L254 270Z"
    return defs, "".join([
        fill(), stars(102, 60, 120), disc(240, 96, 130, "url(#moon)", 0.6), disc(240, 96, 48, "#f7e6ff"), *far, *near, *lights,
        shape(tower, "#0f0436"), "".join(f'<rect x="231" y="{y}" width="18" height="2.600" fill="#ff7ac8"/>' for y in range(130, 266, 12)), disc(240, 50, 2.6, "#ff5aa8"),
        shape("M0 256C140 246 340 246 480 256L480 270L0 270Z", "#0b0229"),
    ])


def planet():
    defs = sky((0, "#1c0330"), (0.6, "#6b0f6e"), (1, "#d8389c")) + sky((0, "#ffc2ea"), (0.5, "#f264b8"), (1, "#8a1a86"), name="ball") + halo("air", "#ff9adb", 0.9)
    return defs, "".join([
        fill(), stars(111, 110, 240), disc(240, 132, 120, "url(#air)", 0.7),
        '<g transform="translate(0 14)">',
        '<ellipse cx="240" cy="118" rx="120" ry="24" transform="rotate(-18 240 118)" fill="none" stroke="#ffd1ee" stroke-width="7" stroke-opacity=".9"/>',
        disc(240, 118, 62, "url(#ball)"),
        '<path d="M182 104Q240 88 298 100M178 124Q240 108 302 120M184 144Q240 130 296 140" stroke="#7a1280" stroke-opacity=".35" stroke-width="5" fill="none"/>',
        '<path d="M126 155A120 24 -18 0 0 354 81" fill="none" stroke="#ffe3f4" stroke-width="7"/>',
        '</g>',
        disc(104, 84, 10, "#ffd9a8"), disc(66, 150, 5, "#ffb1df"),
        ridge(112, 236, 12, "#4a0a55"), ridge(113, 256, 9, "#22032d"),
        shape("M196 236l3-14 2-1a5 5 0 1 1 6 0l3 1 2 14z", "#fff0fa"), shape("M200 215a4 3.400 0 1 0 8 0z", "#3a0a48"),
        '<path d="M218 236V206" stroke="#fff0fa" stroke-width="1.600"/>', shape("M218 206L236 211L218 217Z", "#ffd166"),
    ])


def balloons():
    defs = sky((0, "#e8447a"), (0.55, "#ff8aa4"), (1, "#ffd9cf")) + halo("sun", "#fff4e2")

    def balloon(x, y, r, a, b):
        return "".join([
            shape(f"M{x} {y - r}C{x + r * 1.15} {y - r} {x + r * 1.1} {y + r * 0.35} {x + r * 0.24} {y + r * 1.15}L{x - r * 0.24} {y + r * 1.15}C{x - r * 1.1} {y + r * 0.35} {x - r * 1.15} {y - r} {x} {y - r}Z", a),
            shape(f"M{x} {y - r}C{x + r * 0.5} {y - r * 0.7} {x + r * 0.5} {y + r * 0.4} {x + r * 0.1} {y + r * 1.15}L{x - r * 0.1} {y + r * 1.15}C{x - r * 0.5} {y + r * 0.4} {x - r * 0.5} {y - r * 0.7} {x} {y - r}Z", b),
            f'<path d="M{x - r * 0.2} {y + r * 1.15}L{x - r * 0.16} {y + r * 1.5}M{x + r * 0.2} {y + r * 1.15}L{x + r * 0.16} {y + r * 1.5}" stroke="#6b1737" stroke-width="1.200"/>',
            f'<rect x="{x - r * 0.2}" y="{y + r * 1.48}" width="{r * 0.4}" height="{r * 0.3}" rx="2" fill="#6b1737"/>',
        ])

    def cloud(x, y, s, color, alpha):
        return "".join(f'<ellipse cx="{x + dx * s}" cy="{y + dy * s}" rx="{rx * s}" ry="{ry * s}" fill="{color}" fill-opacity="{alpha}"/>' for dx, dy, rx, ry in ((0, 0, 60, 18), (-30, -12, 30, 20), (14, -20, 36, 26), (46, -6, 28, 16)))

    return defs, "".join([
        fill(), disc(240, 230, 210, "url(#sun)", 0.85), cloud(90, 96, 0.7, "#fff", 0.45), cloud(400, 70, 0.8, "#fff", 0.4),
        balloon(334, 86, 20, "#ff6a5a", "#ffd0a8"), balloon(146, 122, 15, "#c62a68", "#ffb3c8"), balloon(240, 100, 46, "#b3174f", "#ffe9d6"),
        cloud(60, 236, 1.5, "#fff1ee", 0.95), cloud(420, 240, 1.6, "#fff1ee", 0.95), cloud(236, 262, 1.7, "#ffe0df", 1),
    ])


# Dans l'ordre de l'arc-en-ciel : celui de `scene/art.rs`.
FILMS = {
    "volcano": volcano, "dunes": dunes, "sail": sail, "wheat": wheat, "bridge": bridge, "clearing": clearing,
    "whale": whale, "aurora": aurora, "lighthouse": lighthouse, "city": city, "planet": planet, "balloons": balloons,
}


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else OUT
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as work:
        for name, draw in FILMS.items():
            defs, body = draw()
            svg, flat, grained = (Path(work) / f"{name}.{kind}" for kind in ("svg", "png", "grain.png"))
            svg.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}"><defs>{defs}</defs>{body}</svg>')
            subprocess.run(["rsvg-convert", "-w", str(W * 2), "-h", str(H * 2), "-o", flat, svg], check=True)
            # Le grain du papier, comme les visages de la galerie.
            grain = ["(", "-seed", "7", "-size", f"{W * 2}x{H * 2}", "xc:gray50", "-attenuate", "0.35", "+noise", "Gaussian", "-colorspace", "Gray", "-blur", "0x0.6", ")"]
            subprocess.run(["magick", flat, *grain, "-compose", "Overlay", "-composite", "-depth", "8", grained], check=True)
            subprocess.run(["cwebp", "-quiet", "-q", "72", "-m", "6", "-o", out / f"{name}.webp", grained], check=True)


if __name__ == "__main__":
    main()
