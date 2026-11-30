#!/usr/bin/env python3
"""La mesure mémoire SANS ÉCRAN (capot fermé, écran verrouillé : GPUI ne dessine plus) — chaque pas
est suivi d'une CAPTURE (`shot`, rendu hors écran), qui fait tourner la mise en page, le chargement
des images et l'atlas comme une image dessinée. Ce qui n'y est pas : les images de la fenêtre
(« IOSurface », jamais présentées) et les couches du verre. Pour COMPARER deux binaires sur le tas et
les textures, pas pour donner le chiffre du Moniteur.

    python3 apps/desktop/bench/mem_sans_ecran.py <port> <pid> <dossier> <bibliothèque>

Étapes : accueil 40 s → bibliothèque descendue (molette + capture) → remontée → accueil 40 s.
Écrit `<dossier>/releve.tsv` et les `footprint` de chaque étape. Contrat du canal : CANAL.md.
"""
import json
import pathlib
import re
import socket
import subprocess
import sys
import time

port, pid, out, library = int(sys.argv[1]), int(sys.argv[2]), pathlib.Path(sys.argv[3]), sys.argv[4]
out.mkdir(parents=True, exist_ok=True)
channel = socket.create_connection(("127.0.0.1", port), timeout=120)
stream = channel.makefile("rw")
shot = str(out / "rendu.png")


def ask(op, **fields):
    stream.write(json.dumps({"op": op, **fields}) + "\n")
    stream.flush()
    return json.loads(stream.readline() or "{}")


def render(seconds):
    end = time.time() + seconds
    while time.time() < end:
        ask("shot", path=shot)
        time.sleep(1.0)


def categories(text):
    found = {}
    for line in text.splitlines():
        parts = line.split()
        # « 33 MB  0 B  0 B  36  IOAccelerator (graphics) » : sale, propre, récupérable, régions, nom.
        if len(parts) > 7 and parts[1] in ("KB", "MB", "GB", "B"):
            value = float(parts[0]) * {"B": 1 / 1048576, "KB": 1 / 1024, "MB": 1, "GB": 1024}[parts[1]]
            name = " ".join(parts[7:])
            found[name] = found.get(name, 0) + value
    return found


def measure(name):
    fp = subprocess.run(["footprint", str(pid)], capture_output=True, text=True).stdout
    (out / f"{name}.footprint.txt").write_text(fp)
    total = re.search(r"Footprint: ([\d.]+) (KB|MB|GB)", fp)
    mb = float(total.group(1)) * {"KB": 1 / 1024, "MB": 1, "GB": 1024}[total.group(2)] if total else -1
    cats = categories(fp)
    images = ask("state").get("images", {})
    row = [
        name,
        f"{mb:.0f}",
        f"{cats.get('IOAccelerator', 0):.0f}",
        f"{cats.get('IOAccelerator (graphics)', 0):.0f}",
        f"{cats.get('Owned physical footprint (unmapped) (graphics)', 0):.0f}",
        str(images.get("decodedMb")),
        str(images.get("evictions")),
    ]
    with open(out / "releve.tsv", "a", encoding="utf-8") as tsv:
        tsv.write("\t".join(row) + "\n")
    print("\t".join(row), flush=True)


def scroll(direction, steps=40):
    for _ in range(steps):
        ask("wheel", x=700, y=500, dx=0, dy=-600 * direction)
        ask("shot", path=shot)


with open(out / "releve.tsv", "w", encoding="utf-8") as tsv:
    tsv.write("etape\tempreinte\ttas_rust(IOAccelerator)\ttextures(graphics)\tgraphics_non_mappee\tdecodees\tevictions\n")
# Sans écran, l'accueil n'arrive qu'en rendant : des captures, et Échap (la fenêtre des nouveautés,
# « Qui regarde ? » d'un profil jetable) jusqu'à des images décodées sur l'accueil.
for _ in range(30):
    ask("shot", path=shot)
    ask("key", key="escape")
    time.sleep(1.0)
    state = ask("state")
    if state.get("route") == "/" and (state.get("images") or {}).get("decodedMb", 0) > 1:
        break
else:
    sys.exit("l'accueil ne s'est pas rendu (aucune image décodée) : mesure refusée")
render(40)
measure("accueil")
ask("go", route=f"/library/{library}")
render(4)
scroll(+1)
render(4)
measure("biblio-bas")
scroll(-1)
render(4)
measure("biblio-haut")
ask("go", route="/")
render(40)
measure("accueil-retour")
