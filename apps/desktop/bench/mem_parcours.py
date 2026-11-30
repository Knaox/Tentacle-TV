#!/usr/bin/env python3
"""Le PARCOURS FIXÉ de la mesure mémoire (vague 4I, I-7), joué par le canal de banc et relevé par
`footprint` (la colonne « Mémoire » du Moniteur d'activité) et `vmmap --summary`, sur UN pid.

    python3 apps/desktop/bench/mem_parcours.py <port> <pid> <dossier> <bibliothèque> <titre>

Étapes (le parcours de Damien, 30/11) : lancement → accueil 60 s sans rien toucher → aperçu d'une
carte survolée (en cours, puis arrêté) → bibliothèque défilée jusqu'en bas → remontée → fiche du titre → lecture
de 30 s → retour (fiche, bibliothèque) → accueil, puis 40 s au calme (une page quittée se libère en
30 s). À chaque étape : `<dossier>/<n>-<étape>.footprint.txt`, `.vmmap.txt`, et une ligne de
`<dossier>/releve.tsv` : étape, empreinte (Mo), compteurs du cache des images (`state.images`).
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
library, title = sys.argv[4], sys.argv[5]
out.mkdir(parents=True, exist_ok=True)
channel = socket.create_connection(("127.0.0.1", port), timeout=120)
stream = channel.makefile("rw")
step_no = 0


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

def calm(ms=10000):
    ask("waitCalm", ms=ms)


def footprint_mb(text):
    found = re.search(r"Footprint: ([\d.]+) (KB|MB|GB)", text)
    if not found:
        return -1.0
    value, unit = float(found.group(1)), found.group(2)
    return value * {"KB": 1 / 1024, "MB": 1, "GB": 1024}[unit]


def measure(name):
    global step_no
    step_no += 1
    stem = out / f"{step_no:02d}-{name}"
    fp = subprocess.run(["footprint", str(pid)], capture_output=True, text=True).stdout
    stem.with_suffix(".footprint.txt").write_text(fp)
    vm = subprocess.run(["vmmap", "--summary", str(pid)], capture_output=True, text=True).stdout
    stem.with_suffix(".vmmap.txt").write_text(vm)
    images = ask("state").get("images", {})
    line = "\t".join(
        [name, f"{footprint_mb(fp):.0f}"]
        + [str(images.get(key, "")) for key in ("entries", "decodedMb", "cpuMb", "inUseMb", "encodedMb", "evictions")]
    )
    with open(out / "releve.tsv", "a", encoding="utf-8") as tsv:
        tsv.write(line + "\n")
    print(time.strftime("%H:%M:%S"), line, flush=True)


def scroll(direction, limit=300):
    last = None
    for _ in range(limit):
        ask("wheel", x=700, y=500, dx=0, dy=-600 * direction)
        time.sleep(0.06)
        top = ask("state").get("scrollTop")
        if top == last:
            break
        last = top
    calm()


with open(out / "releve.tsv", "w", encoding="utf-8") as tsv:
    tsv.write("etape\tempreinte_mo\tentrees\tdecodees_mo\tcpu_mo\ten_service_mo\tencodees_mo\tevictions\n")

ask("go", route="/")
calm()
close_modal()
time.sleep(60)
measure("accueil")
# L'aperçu d'une carte (la mini-carte et sa bande-annonce, mpv) : en cours, puis arrêté.
marks = [
    m
    for m in ask("find", name="card.").get("marks", [])
    if m["name"].count(".") == 1 and 100 < m["y"] + m["height"] / 2 < 860 and m["width"] > 40
]
print(f"cartes visibles : {len(marks)}", flush=True)
if marks:
    card = marks[0]
    ask("pointer", x=card["x"] + card["width"] / 2, y=card["y"] + card["height"] / 2)
    time.sleep(8)
    measure("apercu-en-cours")
    ask("pointer", x=5, y=300)
    time.sleep(8)
    measure("apercu-arrete")
ask("go", route=f"/library/{library}")
calm()
scroll(+1)
measure("biblio-bas")
scroll(-1)
measure("biblio-haut")
ask("go", route=f"/media/{title}")
calm()
time.sleep(3)
measure("fiche")
ask("go", route=f"/watch/{title}")
time.sleep(30)
measure("lecture")
ask("back")
calm()
time.sleep(2)
ask("back")
calm()
time.sleep(2)
measure("retour-biblio")
ask("go", route="/")
calm()
time.sleep(40)
measure("accueil-apres")
