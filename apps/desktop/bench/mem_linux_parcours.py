#!/usr/bin/env python3
"""Le PARCOURS de la mesure mémoire HORS LECTURE sous Linux, joué par le canal de banc.

    python3 apps/desktop/bench/mem_linux_parcours.py <port> <pid> <dossier> [étapes…]

Étapes (dans l'ordre donné ; toutes par défaut) :
  repos     l'écran d'arrivée (l'accueil — celui du compte si l'app s'ouvre sur « Qui regarde ? » —,
            ou la connexion sans session), 60 s sans rien toucher
  defile    l'accueil défilé jusqu'en bas, puis remonté, puis 40 s au calme (une image qui ne
            sert plus est rendue après 30 s)
  pages     cinq pages visitées (les onglets de la barre), retour à l'accueil, puis 40 s au calme
À chaque relevé : une ligne de `<dossier>/releve.tsv` — PSS (la colonne « Mémoire » du Moniteur
système de Plasma), RSS, privé, anonyme, swap (une machine chargée y pousse l'anonyme : le compter
avec lui), VRAM, fils, puis le cache des images (`state.images`) et les pages vivantes — et `<dossier>/<n>-<étape>.txt`, la ventilation par poste (`mem_linux.py`).
`REPOS_S` (60) et `CALME_S` (40) raccourcissent les attentes d'un essai. Contrat du canal :
apps/desktop/bench/CANAL.md ; lancement sans écran : apps/desktop/bench/mem_linux.sh.
"""
import json
import os
import pathlib
import socket
import subprocess
import sys
import time

import mem_linux

port, pid, out = int(sys.argv[1]), int(sys.argv[2]), pathlib.Path(sys.argv[3])
steps = sys.argv[4:] or ["repos", "defile", "pages"]
REST, CALM = int(os.environ.get("REPOS_S", "60")), int(os.environ.get("CALME_S", "40"))
out.mkdir(parents=True, exist_ok=True)
channel = socket.create_connection(("127.0.0.1", port), timeout=120)
stream = channel.makefile("rw")
count = 0
COLUMNS = ["etape", "pss", "rss", "prive", "anonyme", "swap", "vram", "fils", "route", "pages"]
IMAGES = ["entries", "decodedMb", "cpuMb", "inUseMb", "encodedMb", "loads", "evictions"]


def ask(op, **fields):
    stream.write(json.dumps({"op": op, **fields}) + "\n")
    stream.flush()
    return json.loads(stream.readline() or "{}")


def calm(ms=15000):
    ask("waitCalm", ms=ms)


def close_modal():
    """La fenêtre des nouveautés (premier lancement d'un profil) arrête la molette : Échap."""
    for _ in range(4):
        if not ask("state").get("modal"):
            return
        ask("key", key="escape")
        time.sleep(0.6)


def measure(name):
    global count
    count += 1
    totals, _, _ = mem_linux.measure(pid)
    state = ask("state")
    images = state.get("images", {})
    report = subprocess.run(
        [sys.executable, mem_linux.__file__, str(pid), "--top", "25"], capture_output=True, text=True
    ).stdout
    (out / f"{count:02d}-{name}.txt").write_text(report + "\n" + json.dumps(state, ensure_ascii=False) + "\n")
    vram = "" if totals["vram"] is None else str(totals["vram"])
    line = [name] + [f"{totals[key]:.0f}" for key in ("pss", "rss", "private", "anon", "swap")]
    line += [vram, str(totals["threads"]), state.get("route", ""), str(state.get("pagesAlive", ""))]
    line += [str(images.get(key, "")) for key in IMAGES]
    with open(out / "releve.tsv", "a", encoding="utf-8") as tsv:
        tsv.write("\t".join(line) + "\n")
    print(time.strftime("%H:%M:%S"), "  ".join(line), flush=True)


def scroll(direction, limit=400):
    """Molette jusqu'au bout (bas : +1, haut : -1) ; rend le défilement atteint."""
    last, same = None, 0
    for _ in range(limit):
        ask("wheel", x=700, y=500, dx=0, dy=-600 * direction)
        time.sleep(0.08)
        top = ask("state").get("scrollTop")
        same = same + 1 if top == last else 0
        # Une rangée qui arrive allonge la page : le bout n'est sûr qu'après quelques pas sans bouger.
        if same >= 6:
            break
        last = top
    calm()
    return last


def home():
    ask("go", route="/")
    calm()
    close_modal()


def tabs():
    names = [mark["name"] for mark in ask("find", name="nav-tab-").get("marks", [])]
    routes = {"nav-tab-recommendations": "/recommendations", "nav-tab-watchlist": "/watchlist"}
    routes["nav-tab-favorites"] = "/favorites"
    found = []
    for name in names:
        if name.startswith("nav-tab-lib-"):
            found.append("/library/" + name[len("nav-tab-lib-"):])
        elif name in routes:
            found.append(routes[name])
    return found


with open(out / "releve.tsv", "w", encoding="utf-8") as tsv:
    tsv.write("\t".join(COLUMNS + IMAGES) + "\n")

calm(20000)
close_modal()
for step in steps:
    if step == "repos":
        # Une session sur « Qui regarde ? » : l'accueil du compte de l'appareil (aucun code demandé).
        if ask("state").get("route", "").startswith("/who-is-watching"):
            home()
        time.sleep(REST)
        measure("repos")
    elif step == "defile":
        home()
        bottom = scroll(+1)
        measure("defile-bas")
        scroll(-1)
        measure("defile-haut")
        time.sleep(CALM)
        measure("defile-haut-calme")
        print(f"défilement atteint : {bottom}", flush=True)
    elif step == "pages":
        visited = tabs()[:5]
        for route in visited:
            ask("go", route=route)
            calm()
            time.sleep(2)
        measure("pages-derniere")
        home()
        measure("pages-accueil")
        time.sleep(CALM)
        measure("pages-accueil-calme")
        print(f"pages visitées : {' '.join(visited)}", flush=True)
    else:
        print(f"étape inconnue : {step}", file=sys.stderr)
