#!/usr/bin/env python3
"""Suivi sous-pixel d'un mouvement dans une suite de captures (`shot` du canal de banc) — D-22.

    python apps/desktop/tools/motion_track.py <dossier> --box x,y,w,h [--box …] [--scale 1.0]

Le dossier contient `NNN.png` (dans l'ordre) et, si possible, `times.txt` (une heure en ms par
image). Pour chaque boîte (en POINTS de la fenêtre ; `--scale` = facteur de la capture), le
déplacement (dx, dy) de chaque image par rapport à la PREMIÈRE, par corrélation de phase avec un
sommet affiné au sous-pixel. Un travelling (zoom autour du centre) fait glisser une boîte de bord
dans UN sens, sans jamais revenir : un recul de plus de `--tol` pixel est une OSCILLATION.

Sortie : une ligne par image, puis un verdict par boîte (amplitude, reculs, plus grand recul).
"""
import argparse
import os
import sys

import numpy as np
from PIL import Image


def load(path, box, scale):
    x, y, w, h = (int(round(v * scale)) for v in box)
    image = Image.open(path).convert("L").crop((x, y, x + w, y + h))
    return np.asarray(image, dtype=np.float64)


def shift(reference, frame):
    """Le déplacement de `frame` par rapport à `reference` (dx, dy), au sous-pixel."""
    window = np.outer(np.hanning(reference.shape[0]), np.hanning(reference.shape[1]))
    a = np.fft.fft2((reference - reference.mean()) * window)
    b = np.fft.fft2((frame - frame.mean()) * window)
    cross = b * np.conj(a)
    cross /= np.abs(cross) + 1e-12
    surface = np.real(np.fft.ifft2(cross))
    peak = np.unravel_index(np.argmax(surface), surface.shape)

    def refine(axis):
        n = surface.shape[axis]
        i = peak[axis]
        idx = [peak[0], peak[1]]
        idx[axis] = (i - 1) % n
        left = surface[tuple(idx)]
        idx[axis] = (i + 1) % n
        right = surface[tuple(idx)]
        centre = surface[peak]
        denominator = left - 2 * centre + right
        delta = 0.0 if denominator == 0 else 0.5 * (left - right) / denominator
        value = i + delta
        return value - n if value > n / 2 else value

    return refine(1), refine(0)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("folder")
    parser.add_argument("--box", action="append", required=True)
    parser.add_argument("--scale", type=float, default=1.0)
    parser.add_argument("--tol", type=float, default=0.35)
    args = parser.parse_args()
    frames = sorted(f for f in os.listdir(args.folder) if f.endswith(".png"))
    times_path = os.path.join(args.folder, "times.txt")
    times = [line.strip() for line in open(times_path)] if os.path.exists(times_path) else [""] * len(frames)
    boxes = [tuple(float(v) for v in box.split(",")) for box in args.box]
    references = [load(os.path.join(args.folder, frames[0]), box, args.scale) for box in boxes]
    tracks = [[] for _ in boxes]
    for index, name in enumerate(frames):
        row = [f"{index:03d}", times[index] if index < len(times) else ""]
        for k, box in enumerate(boxes):
            dx, dy = shift(references[k], load(os.path.join(args.folder, name), box, args.scale))
            tracks[k].append((dx, dy))
            row.append(f"{dx:+7.2f},{dy:+7.2f}")
        print("  ".join(row))
    bad = False
    for k, box in enumerate(boxes):
        track = np.array(tracks[k])
        for axis, label in ((0, "x"), (1, "y")):
            values = track[:, axis]
            total = values[-1] - values[0]
            if abs(total) < 0.5:
                continue
            sign = 1 if total > 0 else -1
            steps = np.diff(values) * sign
            backs = steps[steps < -args.tol]
            worst = float(-steps.min()) if len(steps) else 0.0
            verdict = "OSCILLE" if len(backs) else "monotone"
            bad |= bool(len(backs))
            print(f"boîte {k} {box} axe {label} : course {total:+.2f} px, {len(backs)} recul(s) > {args.tol}, plus grand recul {max(worst, 0):.2f} px → {verdict}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
