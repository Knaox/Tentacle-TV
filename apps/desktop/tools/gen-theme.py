#!/usr/bin/env python3
"""Le thème du bureau GPUI a UNE source : les jetons CSS de la référence.

Lit `apps/web/src/theme/tokens.css` et `liquidGlassTokens.css` (`:root` = sombre,
`:root[data-theme="light"]` = clair, qui ne redéclare que ce qui change) et écrit
`apps/desktop/crates/tentacle-gpui-kit/src/theme/generated/` : les couleurs (`Palette`), les ombres
(`Shadows`), les longueurs, durées et courbes. Rien ne s'y retouche à la main.

    python3 apps/desktop/tools/gen-theme.py           # régénère
    python3 apps/desktop/tools/gen-theme.py --check   # refuse une table qui n'est plus celle des jetons
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCES = [("tokens", "apps/web/src/theme/tokens.css"), ("glass", "apps/web/src/theme/liquidGlassTokens.css")]
OUT = ROOT / "apps/desktop/crates/tentacle-gpui-kit/src/theme/generated"
# D-47 (23/11, Damien : « le thème clair pique les yeux ») : le clair du BUREAU, adouci — des fonds
# moins blancs (la page de L 0,89 à 0,79, les cartes et feuilles du blanc pur à L 0,88), l'accent un
# cran plus profond pour garder son contraste sur ces fonds. Contrastes WCAG tenus (AA, 4,5:1) de
# CHAQUE texte (primaire → quaternaire, accent) sur chaque surface, survol et sélection compris :
# `apps/desktop/tools/theme-contrast.py`. Le web suivra (vague 4.5) : ces valeurs vont alors dans
# `tokens.css` et cette table se vide.
DESKTOP_LIGHT = {
    "tokens": {
        "--surface-0": "#E8E6E1",
        "--surface-1": "#F3F1ED",
        "--surface-2": "#E0DED8",
        "--surface-3": "#D8D5CF",
        "--surface-4": "#CDCAC3",
        "--surface-0-tint": "#E3E1DC",
        "--surface-modal": "#F3F1ED",
        "--surface-dropdown": "#F3F1ED",
        "--surface-sheet": "#F3F1ED",
        "--surface-toolbar": "rgba(243, 241, 237, 0.9)",
        "--accent": "#94199F",
        "--accent-rgb": "148, 25, 159",
    },
}
NAMED = {"black": (0, 0, 0, 1.0), "white": (255, 255, 255, 1.0), "transparent": (0, 0, 0, 0.0)}


def blocks(css):
    """Les déclarations `--nom: valeur;` de `:root` (sombre) et du bloc clair."""
    css = re.sub(r"/\*.*?\*/", "", css, flags=re.S)
    found = {"dark": {}, "light": {}}
    for selector, body in re.findall(r"([^{}]+)\{([^{}]*)\}", css):
        selector = " ".join(selector.split())
        mode = "dark" if selector == ":root" else "light" if selector == ':root[data-theme="light"]' else None
        if mode:
            for name, value in re.findall(r"(--[\w-]+)\s*:\s*([^;]+);", body):
                found[mode][name] = " ".join(value.split())
    return found


def split_top(text, sep=","):
    parts, depth, current = [], 0, ""
    for ch in text:
        depth += ch == "("
        depth -= ch == ")"
        if ch == sep and depth == 0:
            parts.append(current.strip())
            current = ""
        else:
            current += ch
    return parts + [current.strip()] if current.strip() else parts


class Theme:
    def __init__(self, tokens):
        self.tokens = tokens

    def expand(self, value, depth=0):
        """Remplace chaque `var(--x[, repli])` par sa valeur."""
        if depth > 12:
            return value
        def sub(match):
            inner = split_top(match.group(1))
            return self.expand(self.tokens.get(inner[0], inner[1] if len(inner) > 1 else ""), depth + 1)
        previous = None
        while previous != value:
            previous = value
            value = re.sub(r"var\(((?:[^()]|\([^()]*\))*)\)", sub, value)
        return value

    def color(self, value):
        """(r, g, b, a) d'une couleur CSS résolue, ou None."""
        value = self.expand(value).strip()
        if value in NAMED:
            return NAMED[value]
        hexa = re.fullmatch(r"#([0-9a-fA-F]{3,8})", value)
        if hexa:
            h = hexa.group(1)
            if len(h) in (3, 4):
                h = "".join(c * 2 for c in h)
            alpha = int(h[6:8], 16) / 255 if len(h) == 8 else 1.0
            return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), alpha)
        rgb = re.fullmatch(r"rgba?\((.*)\)", value)
        if rgb:
            parts = [p for p in re.split(r"[,/\s]+", rgb.group(1).strip()) if p]
            if len(parts) in (3, 4):
                alpha = float(parts[3].rstrip("%")) / (100 if parts[3].endswith("%") else 1) if len(parts) == 4 else 1.0
                return (float(parts[0]), float(parts[1]), float(parts[2]), alpha)
        mix = re.fullmatch(r"color-mix\(in srgb,(.*)\)", value)
        if mix:
            sides = []
            for side in split_top(mix.group(1)):
                share = re.search(r"\s([\d.]+)%$", side)
                sides.append((self.color(side[: share.start()] if share else side), float(share.group(1)) / 100 if share else None))
            (a, pa), (b, pb) = sides
            if a is None or b is None:
                return None
            pa = pa if pa is not None else (1 - pb if pb is not None else 0.5)
            pb = pb if pb is not None else 1 - pa
            total = pa + pb
            # Le mélange se fait en couleurs prémultipliées (CSS Color 5).
            alpha = (a[3] * pa + b[3] * pb) / total
            if alpha == 0:
                return (0, 0, 0, 0.0)
            channel = lambda i: (a[i] * a[3] * pa + b[i] * b[3] * pb) / total / alpha
            return (channel(0), channel(1), channel(2), alpha * min(total, 1))
        return None

    def shadow(self, value):
        """Les couches d'un `box-shadow`, ou None."""
        value = self.expand(value)
        if value == "none":
            return []
        layers = []
        for layer in split_top(value):
            inset = bool(re.search(r"(^|\s)inset(\s|$)", layer))
            layer = re.sub(r"(^|\s)inset(\s|$)", " ", layer).strip()
            lengths = []
            while True:
                head = re.match(r"(-?[\d.]+)(px)?\s+", layer + " ")
                if not head or len(lengths) == 4:
                    break
                lengths.append(float(head.group(1)))
                layer = layer[head.end():].strip()
            color = self.color(layer) if layer else None
            if len(lengths) < 2 or color is None:
                return None
            lengths += [0.0] * (4 - len(lengths))
            layers.append((lengths, color, inset))
        return layers


def gradient(theme, value):
    """(angle en degrés, [(couleur, position 0-1)]) d'un `linear-gradient`, ou None."""
    match = re.fullmatch(r"linear-gradient\((.*)\)", theme.expand(value))
    if not match:
        return None
    parts = split_top(match.group(1))
    angle = re.fullmatch(r"(-?[\d.]+)deg", parts[0])
    stops = []
    for part in parts[1:] if angle else parts:
        share = re.search(r"\s([\d.]+)%$", part)
        color = theme.color(part[: share.start()] if share else part)
        if color is None or not share:
            return None
        stops.append((color, float(share.group(1)) / 100))
    return (float(angle.group(1)) if angle else 180.0, stops)


def ident(name):
    return re.sub(r"[^a-z0-9]+", "_", name.lstrip("-").lower()).strip("_")


def rgba(c):
    return f"Rgba {{ r: {c[0] / 255:.6}, g: {c[1] / 255:.6}, b: {c[2] / 255:.6}, a: {c[3]:.6} }}"


def scalar(value):
    """(« px » | « ms » | « bezier » | « number », valeur Rust) d'un jeton non colorimétrique."""
    time = re.fullmatch(r"([\d.]+)(ms|s)", value)
    if time:
        return "ms", f"{float(time.group(1)) * (1000 if time.group(2) == 's' else 1):.1f}"
    length = re.fullmatch(r"(-?[\d.]+)(px|rem)", value)
    if length:
        return "px", f"{float(length.group(1)) * (16 if length.group(2) == 'rem' else 1):.3f}"
    bezier = re.fullmatch(r"cubic-bezier\(([^)]*)\)", value)
    if bezier:
        return "bezier", "[" + ", ".join(f"{float(p):.4f}" for p in bezier.group(1).split(",")) + "]"
    if re.fullmatch(r"-?[\d.]+", value):
        return "number", f"{float(value):.4f}"
    return None


def generate(prefix, css):
    found = blocks(css)
    found["light"].update(DESKTOP_LIGHT.get(prefix, {}))
    dark = Theme(found["dark"])
    light = Theme({**found["dark"], **found["light"]})
    colors, shadows, gradients, scalars, raw = [], [], [], [], []
    for name, value in found["dark"].items():
        d, l = dark.color(value), light.color(light.tokens[name])
        if d is not None and l is not None:
            colors.append((name, d, l))
            continue
        sd, sl = dark.shadow(value), light.shadow(light.tokens[name])
        if sd is not None and sl is not None and "px" in dark.expand(value) or value == "none":
            shadows.append((name, sd or [], sl or []))
            continue
        gd, gl = gradient(dark, value), gradient(light, light.tokens[name])
        if gd and gl:
            gradients.append((name, gd, gl))
            continue
        kind = scalar(dark.expand(value))
        if kind:
            scalars.append((name, kind))
        else:
            raw.append((name, dark.expand(value), light.expand(light.tokens[name])))
    out = [
        f"//! GÉNÉRÉ par `apps/desktop/tools/gen-theme.py` depuis `{dict(SOURCES)[prefix]}` — ne se retouche pas.",
        "//! Le clair du bureau s'écarte du web là où `DESKTOP_LIGHT` le dit (D-47).",
        "//! Un jeton CSS `--fill-soft` devient le champ `fill_soft` (couleur, ombre) ou la constante `FILL_SOFT`.",
        "#![allow(unused_imports, clippy::excessive_precision, clippy::approx_constant)]",
        "",
        "use gpui::Rgba;",
        "",
        "use crate::theme::{GradientToken, ShadowLayer};",
        "",
        "/// Les couleurs d'un schéma.",
        "#[derive(Clone, Copy, Debug)]",
        "pub struct Palette {",
    ]
    out += [f"    pub {ident(n)}: Rgba," for n, _, _ in colors] + ["}", ""]
    for label, index in (("DARK", 1), ("LIGHT", 2)):
        out += [f"pub const {label}: Palette = Palette {{"]
        out += [f"    {ident(c[0])}: {rgba(c[index])}," for c in colors] + ["};", ""]
    out += ["/// Les ombres d'un schéma : les couches d'un `box-shadow`, dans l'ordre du CSS.", "#[derive(Debug)]", "pub struct Shadows {"]
    out += [f"    pub {ident(n)}: &'static [ShadowLayer]," for n, _, _ in shadows] + ["}", ""]
    for label, index in (("DARK_SHADOWS", 1), ("LIGHT_SHADOWS", 2)):
        out += [f"pub const {label}: Shadows = Shadows {{"]
        for item in shadows:
            layers = ", ".join(
                f"ShadowLayer {{ x: {l[0][0]:.2}, y: {l[0][1]:.2}, blur: {l[0][2]:.2}, spread: {l[0][3]:.2}, color: {rgba(l[1])}, inset: {str(l[2]).lower()} }}"
                for l in item[index]
            )
            out += [f"    {ident(item[0])}: &[{layers}],"]
        out += ["};", ""]
    out += ["/// Les dégradés d'un schéma (`linear-gradient`).", "#[derive(Debug)]", "pub struct Gradients {"]
    out += [f"    pub {ident(n)}: GradientToken," for n, _, _ in gradients] + ["}", ""]
    for label, index in (("DARK_GRADIENTS", 1), ("LIGHT_GRADIENTS", 2)):
        out += [f"pub const {label}: Gradients = Gradients {{"]
        for item in gradients:
            angle, stops = item[index]
            listed = ", ".join(f"({rgba(c)}, {p:.4})" for c, p in stops)
            out += [f"    {ident(item[0])}: GradientToken {{ angle_deg: {angle:.1f}, stops: &[{listed}] }},"]
        out += ["};", ""]
    types = {"px": "f32", "ms": "f32", "number": "f32", "bezier": "[f32; 4]"}
    for name, (kind, value) in scalars:
        suffix = {"px": "", "ms": "_MS", "number": "", "bezier": ""}[kind]
        out += [f"pub const {ident(name).upper()}{suffix}: {types[kind]} = {value};"]
    out += ["", "/// Ce que le générateur ne type pas (dégradés, piles de polices…) : (jeton, sombre, clair).", "pub const RAW: &[(&str, &str, &str)] = &["]
    out += [f"    ({json.dumps(name)}, {json.dumps(d)}, {json.dumps(l)})," for name, d, l in raw] + ["];", ""]
    return "\n".join(out), (len(colors), len(shadows), len(scalars), len(raw))


def main():
    check = "--check" in sys.argv
    stale = False
    for prefix, source in SOURCES:
        text, counts = generate(prefix, (ROOT / source).read_text())
        target = OUT / f"{prefix}.rs"
        if check:
            stale |= not target.exists() or target.read_text() != text
        else:
            OUT.mkdir(parents=True, exist_ok=True)
            target.write_text(text)
        print(f"{prefix} : {counts[0]} couleurs, {counts[1]} ombres, {counts[2]} mesures, {counts[3]} bruts")
    if stale:
        sys.exit("le thème généré n'est plus celui des jetons : python3 apps/desktop/tools/gen-theme.py")


main()
