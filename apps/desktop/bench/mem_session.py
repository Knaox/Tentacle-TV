#!/usr/bin/env python3
"""Une VRAIE SESSION, rejouée en boucle (I-7) : ce qui GROSSIT avec le temps. Damien voit 1 Go sur
l'accueil après s'être servi de l'app — pas au lancement.

    python3 apps/desktop/bench/mem_session.py <port> <pid> <dossier> <épisode> <film> [cycles]

Un cycle : accueil 20 s → CHAQUE bibliothèque de la barre, défilée jusqu'en bas puis en haut → la fiche
de l'épisode → l'épisode lu 30 s → retour → le film lu 20 s → retour → accueil, 40 s sans rien
toucher, puis la mesure (`footprint` = la colonne « Mémoire » du Moniteur d'activité). Une mesure au
départ (accueil au repos 60 s), puis une par cycle : la pente dit ce qui s'accumule.
Contrat du canal : apps/desktop/bench/CANAL.md.
"""
import json
import pathlib
import re
import socket
import subprocess
import sys
import time

port, pid, out = int(sys.argv[1]), int(sys.argv[2]), pathlib.Path(sys.argv[3])
episode, film = sys.argv[4], sys.argv[5]
cycles = int(sys.argv[6]) if len(sys.argv) > 6 else 4
out.mkdir(parents=True, exist_ok=True)
channel = socket.create_connection(("127.0.0.1", port), timeout=120)
stream = channel.makefile("rw")


def ask(op, **fields):
    stream.write(json.dumps({"op": op, **fields}) + "\n")
    stream.flush()
    return json.loads(stream.readline() or "{}")


def calm():
    ask("waitCalm", ms=10000)


def close_modal():
    for _ in range(4):
        if not ask("state").get("modal"):
            return
        ask("key", key="escape")
        time.sleep(0.6)


def go(route):
    ask("go", route=route)
    calm()
    close_modal()


def scroll(direction, limit=150):
    last = None
    for step in range(limit):
        ask("wheel", x=700, y=500, dx=0, dy=-600 * direction)
        time.sleep(0.06)
        top = ask("state").get("scrollTop")
        if top == last and top is not None and step > 5:
            break
        last = top
    calm()


def measure(name):
    fp = subprocess.run(["footprint", str(pid)], capture_output=True, text=True).stdout
    (out / f"{name}.footprint.txt").write_text(fp)
    found = re.search(r"Footprint: ([\d.]+) (KB|MB|GB)", fp)
    mb = float(found.group(1)) * {"KB": 1 / 1024, "MB": 1, "GB": 1024}[found.group(2)] if found else -1
    images = ask("state").get("images", {})
    line = f"{name}\t{mb:.0f}\t{images.get('decodedMb')}\t{images.get('entries')}\t{images.get('evictions')}"
    with open(out / "releve.tsv", "a", encoding="utf-8") as tsv:
        tsv.write(line + "\n")
    print(time.strftime("%H:%M:%S"), line, flush=True)


with open(out / "releve.tsv", "w", encoding="utf-8") as tsv:
    tsv.write("etape\tempreinte_mo\tdecodees_mo\tentrees\tevictions\n")
go("/")
time.sleep(60)
measure("depart")
libraries = [m["name"][len("nav-tab-lib-") :] for m in ask("find", name="nav-tab-lib-").get("marks", [])]
print(f"bibliothèques : {len(libraries)}", flush=True)
for cycle in range(1, cycles + 1):
    go("/")
    time.sleep(20)
    for library in libraries:
        go(f"/library/{library}")
        scroll(+1)
        scroll(-1)
    go(f"/media/{episode}")
    time.sleep(3)
    ask("go", route=f"/watch/{episode}")
    time.sleep(30)
    ask("back")
    calm()
    ask("go", route=f"/watch/{film}")
    time.sleep(20)
    ask("back")
    calm()
    go("/")
    time.sleep(40)
    measure(f"cycle{cycle}")
