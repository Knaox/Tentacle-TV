#!/usr/bin/env python3
"""Les CONTRASTES du thème du bureau (D-47) : chaque texte (primaire → quaternaire, accent) sur
chaque surface (page, carte, survol, sélection), d'après la palette GÉNÉRÉE, en ratio WCAG 2.

    python3 apps/desktop/tools/theme-contrast.py           # le tableau, sombre et clair
    python3 apps/desktop/tools/theme-contrast.py --check   # refuse un texte du CLAIR sous 4,5:1 (AA)

L'accent n'est exigé qu'en dehors de la sélection (`surface_4`), comme le web
(`lightContrast.test.ts`) : il y vaut un trait, rarement un texte. Le sombre est celui du web,
inchangé : il s'affiche (le quaternaire sur la sélection y est à 4,18), il n'est pas exigé.
"""
import re
import sys
from pathlib import Path

GENERATED = Path(__file__).resolve().parents[1] / "crates/tentacle-gpui-kit/src/theme/generated/tokens.rs"
SURFACES = ["surface_0", "surface_1", "surface_2", "surface_3", "surface_4"]
TEXTS = ["text_primary", "text_secondary", "text_tertiary", "text_quaternary", "accent"]
AA = 4.5


def palette(source, name):
    body = re.search(rf"pub const {name}: Palette = Palette \{{(.*?)\n\}};", source, re.S).group(1)
    found = {}
    for field, r, g, b, a in re.findall(r"(\w+): Rgba \{ r: ([\d.e+-]+), g: ([\d.e+-]+), b: ([\d.e+-]+), a: ([\d.e+-]+) \}", body):
        found[field] = tuple(float(v) for v in (r, g, b, a))
    return found


def luminance(rgb):
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def ratio(text, ground):
    """Le texte (avec son alpha) posé sur un fond opaque."""
    mixed = [t * text[3] + g * (1 - text[3]) for t, g in zip(text[:3], ground[:3])]
    hi, lo = sorted((luminance(mixed), luminance(ground[:3])), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def main():
    source = GENERATED.read_text()
    failures = []
    for mode in ("DARK", "LIGHT"):
        colors = palette(source, mode)
        print(f"== {mode.lower()}")
        for surface in SURFACES:
            cells = []
            for text in TEXTS:
                value = ratio(colors[text], colors[surface])
                cells.append(f"{text.removeprefix('text_')}={value:.2f}")
                exempt = text == "accent" and surface == "surface_4"
                if value < AA and not exempt and mode == "LIGHT":
                    failures.append(f"{mode.lower()} {text} sur {surface} : {value:.2f}")
            print(f"  {surface}  " + "  ".join(cells))
    if failures and "--check" in sys.argv:
        sys.exit("contrastes sous AA :\n  " + "\n  ".join(failures))
    for failure in failures:
        print(f"  ! {failure}")


main()
