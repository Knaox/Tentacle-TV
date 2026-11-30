#!/usr/bin/env python3
"""I-6 : la photo du compte disparaît-elle de la barre pendant qu'une bibliothèque défile ?

    python3 apps/desktop/bench/avatar_flicker.py <port> <dossier> <bibliothèque> [tours]

Capture le rond du compte (`nav-avatar`) au repos (la référence), puis, à chaque tour : défile la
bibliothèque jusqu'en bas et en haut, capture le rond ; survole le rond puis s'en écarte (la barre se
redessine), capture encore. Chaque capture est comparée à la référence (`magick compare -metric RMSE`, 0 : à
l'identique). Une photo évincée se voit en initiale ou en morceau d'affiche : un écart franc.
Contrat du canal : apps/desktop/bench/CANAL.md.
"""
import json
import pathlib
import socket
import subprocess
import sys
import time

port, out, library = int(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3]
turns = int(sys.argv[4]) if len(sys.argv) > 4 else 6
out.mkdir(parents=True, exist_ok=True)
channel = socket.create_connection(("127.0.0.1", port), timeout=120)
stream = channel.makefile("rw")


def ask(op, **fields):
    stream.write(json.dumps({"op": op, **fields}) + "\n")
    stream.flush()
    return json.loads(stream.readline() or "{}")



def close_modal():
    """La fenêtre des nouveautés (premier lancement d'un profil) arrête la molette : Échap."""
    for _ in range(4):
        if not ask("state").get("modal"):
            return
        ask("key", key="escape")
        time.sleep(0.6)

def avatar(name):
    """Capture la fenêtre et en découpe le rond (en pixels : l'échelle de la fenêtre)."""
    state = ask("state")
    scale = state.get("window", {}).get("scale", 2)
    mark = next(m for m in ask("find", name="nav-avatar")["marks"] if m["name"] == "nav-avatar")
    whole = out / f"{name}-fenetre.png"
    ask("shot", path=str(whole))
    crop = out / f"{name}.png"
    geometry = "{}x{}+{}+{}".format(
        int(mark["width"] * scale), int(mark["height"] * scale), int(mark["x"] * scale), int(mark["y"] * scale)
    )
    subprocess.run(["magick", str(whole), "-crop", geometry, "+repage", str(crop)], check=True)
    whole.unlink()
    return crop


def gap(crop, reference):
    done = subprocess.run(
        ["magick", "compare", "-metric", "RMSE", str(crop), str(reference), "null:"],
        capture_output=True,
        text=True,
    )
    # « 1234.5 (0.0188) » : la part normalisée entre parenthèses.
    text = done.stderr.strip()
    return float(text.split("(")[1].split(")")[0]) if "(" in text else -1.0


def scroll(direction, limit=200):
    last = None
    for _ in range(limit):
        ask("wheel", x=700, y=500, dx=0, dy=-900 * direction)
        time.sleep(0.03)
        top = ask("state").get("scrollTop")
        if top == last:
            break
        last = top


ask("go", route=f"/library/{library}")
ask("waitCalm", ms=15000)
close_modal()
time.sleep(2)
reference = avatar("reference")
worst = 0.0
for turn in range(turns):
    scroll(+1)
    scroll(-1)
    shot = avatar(f"tour{turn}-defile")
    mark = next(m for m in ask("find", name="nav-avatar")["marks"] if m["name"] == "nav-avatar")
    ask("pointer", x=mark["x"] + mark["width"] / 2, y=mark["y"] + mark["height"] / 2)
    time.sleep(0.4)
    # Le pointeur repart : la barre s'est redessinée deux fois (elle redemande sa photo).
    ask("pointer", x=700, y=500)
    time.sleep(0.4)
    hovered = avatar(f"tour{turn}-survol")
    images = ask("state").get("images", {})
    a, b = gap(shot, reference), gap(hovered, reference)
    worst = max(worst, a, b)
    print(f"tour {turn} : défilé {a:.4f} · survolé {b:.4f} · évictions {images.get('evictions')}", flush=True)
print(f"pire écart : {worst:.4f} (0 : la photo n'a jamais bougé)")
