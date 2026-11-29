#!/usr/bin/env python3
"""Le scénario RAM de la zone `ecrans`, joué par le canal de banc (aucune souris réelle, aucun focus pris).

    python apps/desktop/bench/ram_scenario.py <port> <csv de ram-app.ps1> [étapes…]

Étapes (dans l'ordre donné ; toutes par défaut) :
  repos      accueil au calme, 60 s
  fiche20    accueil → fiche (une carte différente à chaque tour) → retour, × 20
  biblio     chaque bibliothèque de la barre, défilée jusqu'en bas (molette), puis l'accueil
  recherche  dix recherches tapées dans /search
  balade     15 min de navigation : onglets, fiches, bibliothèques, recherche, en boucle
  apres      accueil au calme, 120 s (la mémoire doit redescendre)

Chaque étape écrit son nom dans `<csv>.tag` (lu par `ram-app.ps1`, une ligne par seconde) et son
heure de début sur la sortie. Contrat du canal : apps/desktop/bench/CANAL.md.
"""
import json
import socket
import sys
import time

port, csv = int(sys.argv[1]), sys.argv[2]
steps = sys.argv[3:] or ["repos", "fiche20", "biblio", "recherche", "balade", "apres"]
channel = socket.create_connection(("127.0.0.1", port), timeout=120)
stream = channel.makefile("rw")


def ask(op, **fields):
    stream.write(json.dumps({"op": op, **fields}) + "\n")
    stream.flush()
    return json.loads(stream.readline() or "{}")


def tag(name):
    with open(csv + ".tag", "w", encoding="utf-8") as out:
        out.write(name)
    print(f"{time.strftime('%H:%M:%S')} {name}", flush=True)


def calm(ms=8000):
    ask("waitCalm", ms=ms)


def home():
    ask("go", route="/")
    calm()


def cards(prefix="card."):
    marks = ask("find", name=prefix).get("marks", [])
    # Les cartes VISIBLES seulement (dans la fenêtre), sans leurs sous-repères (mini-carte…).
    return [m for m in marks if m["name"].count(".") == 1 and 80 < m["y"] < 860 and m["width"] > 40]


def open_card(index):
    found = cards()
    if not found:
        return False
    card = found[index % len(found)]
    x, y = card["x"] + card["width"] / 2, card["y"] + card["height"] / 3
    ask("pointer", x=x, y=y)
    time.sleep(0.15)
    ask("click", x=x, y=y)
    calm()
    return ask("state").get("route", "").startswith(("/media", "/item", "/detail", "/series", "/movie"))


def scroll_home(steps_down):
    for _ in range(steps_down):
        ask("wheel", x=700, y=500, dx=0, dy=-400)
        time.sleep(0.12)


def libraries():
    return [m["name"][len("nav-tab-lib-"):] for m in ask("find", name="nav-tab-lib-").get("marks", [])]


def fiche20():
    for turn in range(20):
        home()
        scroll_home(turn % 4)
        calm()
        open_card(turn)
        time.sleep(1.0)
        ask("back")
        calm()


def biblio():
    for library in libraries():
        ask("go", route=f"/library/{library}")
        calm()
        last = None
        for _ in range(400):
            ask("wheel", x=700, y=500, dx=0, dy=-600)
            time.sleep(0.08)
            top = ask("state").get("scrollTop")
            if top == last:
                break
            last = top
        calm()
    home()


WORDS = ["star", "the", "amour", "noir", "man", "la", "dragon", "night", "fille", "ce"]


def recherche():
    for word in WORDS:
        ask("go", route=f"/search?q={word}")
        calm()
        time.sleep(1.0)
    home()


def balade(minutes=15):
    end = time.time() + minutes * 60
    turn = 0
    tabs = ["/", "/recommendations", "/watchlist", "/favorites"] + [f"/library/{lib}" for lib in libraries()]
    while time.time() < end:
        ask("go", route=tabs[turn % len(tabs)])
        calm()
        scroll_home(2 + turn % 5)
        calm()
        if open_card(turn):
            time.sleep(1.5)
            ask("back")
            calm()
        if turn % 5 == 4:
            ask("go", route=f"/search?q={WORDS[turn % len(WORDS)]}")
            calm()
        turn += 1


for step in steps:
    tag(step)
    if step == "repos":
        home()
        time.sleep(60)
    elif step == "fiche20":
        fiche20()
    elif step == "biblio":
        biblio()
    elif step == "recherche":
        recherche()
    elif step == "balade":
        balade()
    elif step == "apres":
        home()
        time.sleep(120)
tag("fin")
