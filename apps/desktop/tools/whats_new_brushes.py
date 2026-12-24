"""Les PINCEAUX de `gen-whats-new-art.py` : ciels, crêtes, sapins, étoiles. Du SVG, en 480 × 270."""
import math
import random

W, H = 480, 270


def sky(*stops, name="sky", x2=0, y2=1):
    marks = "".join(f'<stop offset="{at}" stop-color="{color}"/>' for at, color in stops)
    return f'<linearGradient id="{name}" x1="0" y1="0" x2="{x2}" y2="{y2}">{marks}</linearGradient>'


def halo(name, color, alpha=1.0):
    return (
        f'<radialGradient id="{name}"><stop offset="0" stop-color="{color}" stop-opacity="{alpha}"/>'
        f'<stop offset="1" stop-color="{color}" stop-opacity="0"/></radialGradient>'
    )


def fill(color="url(#sky)", alpha=1.0):
    return f'<rect width="{W}" height="{H}" fill="{color}" fill-opacity="{alpha}"/>'


def disc(x, y, r, color, alpha=1.0):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{color}" fill-opacity="{alpha}"/>'


def shape(d, color, alpha=1.0, extra=""):
    return f'<path d="{d}" fill="{color}" fill-opacity="{alpha}" {extra}/>'


def ridge(seed, base, height, color, alpha=1.0, rough=1.0):
    """Une ligne de crête, du bord gauche au bord droit, pleine jusqu'en bas."""
    dice = random.Random(seed)
    waves = [(dice.uniform(0.6, 1.4) * k, dice.uniform(0, 6.3), 1 / k**rough) for k in (1, 2, 3, 5, 8)]
    whole = sum(w[2] for w in waves)
    points = []
    for x in range(0, W + 1, 6):
        t = x / W * math.pi * 2
        points.append((x, base - height * sum(a * math.sin(t * f + p) for f, p, a in waves) / whole))
    line = " ".join(f"L{x:.0f} {y:.1f}" for x, y in points)
    return shape(f"M0 {H} {line} L{W} {H}Z", color, alpha)


def stars(seed, count, low, color="#fff"):
    dice = random.Random(seed)
    return "".join(
        disc(round(dice.uniform(0, W)), round(dice.uniform(0, low)), dice.choice([0.5, 0.7, 1.0]), color, dice.uniform(0.3, 0.95))
        for _ in range(count)
    )


def pines(seed, count, base, size, color, gap=None):
    """Une lisière de sapins ; `gap` : la clairière laissée au milieu."""
    dice, out = random.Random(seed), []
    for i in range(count):
        x = (i + dice.uniform(-0.3, 0.3)) * W / (count - 1)
        if gap and abs(x - W / 2) < gap:
            continue
        s = size * dice.uniform(0.7, 1.25)
        steps = "".join(
            f"M{x - s * w:.1f} {base - s * low:.1f}L{x:.1f} {base - s * top:.1f}L{x + s * w:.1f} {base - s * low:.1f}Z"
            for w, low, top in ((0.34, 0.0, 1.0), (0.27, 0.55, 1.5), (0.19, 1.1, 2.0))
        )
        out.append(shape(steps, color))
    return "".join(out)


def birds(*places, color="#fff", alpha=0.8):
    return "".join(
        f'<path d="M{x - s} {y - s * 0.4}Q{x - s * 0.4} {y - s * 0.7} {x} {y}Q{x + s * 0.4} {y - s * 0.7} {x + s} {y - s * 0.4}" '
        f'fill="none" stroke="{color}" stroke-opacity="{alpha}" stroke-width="1.4" stroke-linecap="round"/>'
        for x, y, s in places
    )
