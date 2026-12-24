#!/usr/bin/env python3
"""Le parcours d'une minute : défile, survole, change de couleurs dans une app OUVERTE AVEC SON CANAL DE BANC, et dit ce
que chaque image a coûté et combien l'écran en a manqué.

    pnpm dev:desktop -- --debug                  # ouvre l'app (son port s'affiche)
    apps/desktop/bench/fluide.py <port>          # une minute ; ne clique sur rien, n'écrit rien
    apps/desktop/bench/fluide.py <port> --json releve.json accueil bibliotheque

L'app joue elle-même les gestes, un par image de l'écran (`play`, `frames` : CANAL.md) : le relevé ne dépend pas de la
vitesse de ce script. Fenêtre au premier plan, ou `TENTACLE_BENCH_RATE=full` : sans cela, GPUI bride une fenêtre
inactive à 30 images par seconde.

Les colonnes : images dessinées ; processeur (fil de l'interface) et carte graphique, en ms par image (médiane, 95 %,
pire) ; images manquées. À 120 Hz, une image a 8,3 ms. Un changement de couleurs avance par pas : il ne dessine pas à
chaque image, ses « manquées » n'en sont pas.
"""
import json
import socket
import sys
import time


class App:
    def __init__(self, port):
        self.stream = socket.create_connection(("127.0.0.1", port), timeout=60).makefile("rw")
        window = self.ask("state")["window"]
        self.width, self.height = window["width"], window["height"]

    def ask(self, op, **fields):
        self.stream.write(json.dumps({"op": op, **fields}) + "\n")
        self.stream.flush()
        return json.loads(self.stream.readline() or "{}")

    def go(self, route):
        self.ask("go", route=route)
        self.ask("waitCalm", ms=4000)
        time.sleep(0.4)

    def play(self, *steps):
        self.ask("play", steps=[*steps, {"do": "wait", "frames": 6}])
        while self.ask("frames")["playing"]:
            time.sleep(0.1)
        time.sleep(0.12)
        return self.ask("frames")

    def marks(self, name):
        return self.ask("find", name=name)["marks"]

    def wheel(self, dy, frames, **more):
        at = {"x": self.width * 0.6, "y": self.height * 0.6}
        return {"do": "wheel", **at, "dx": 0, "dy": dy, "frames": frames, **more}


def scroll(app, route):
    """Descendre au pavé, avec son élan ; remonter ; redescendre, les images déjà là."""
    app.go(route)
    down = [app.wheel(-45, 70), app.wheel(-45, 60, coast=True)]
    up = [app.wheel(60, 60), app.wheel(60, 60, coast=True)]
    yield "descendre", app.play(*down)
    yield "remonter", app.play(*up)
    yield "redescendre", app.play(*down)


def hover(app, route):
    """Balayer une rangée de cartes, puis s'arrêter sur l'une : elle s'ouvre."""
    app.go(route)
    app.ask("wheel", x=app.width * 0.6, y=app.height * 0.6, dx=0, dy=-700)
    app.ask("waitCalm", ms=2000)
    seen = [m for m in app.marks("card.") if 150 < m["y"] < app.height - 150 and m["width"] < 260]
    if not seen:
        return
    y = min(mark["y"] for mark in seen) + 90
    right = app.width - 60
    move = lambda a, b, frames: {"do": "move", "x": a, "y": y, "x1": b, "y1": y, "frames": frames}
    yield "balayer", app.play(move(right, 280, 90), move(280, right, 60))
    yield "ouvrir", app.play(move(420, 424, 4), {"do": "wait", "frames": 170})
    app.ask("leave")


def colours(app, route):
    """La page prend les couleurs d'un film, puis les rend. Le thème choisi n'est pas touché."""
    app.go(route)
    film = lambda code: {"do": "ask", "request": {"op": "skin", "film": code}}
    yield "un film", app.play(film("mue-335-85-172-130-82"), {"do": "wait", "frames": 95})
    yield "le thème", app.play(film(None), {"do": "wait", "frames": 95})


def rest(app, route):
    """Rien ne bouge : rien ne doit se dessiner."""
    app.go(route)
    time.sleep(1)
    app.ask("frames", start=True)
    time.sleep(2.5)
    yield "2,5 s", app.ask("frames", stop=True)


def journey(app):
    """Les pages de CETTE bibliothèque : l'accueil dit les siennes."""
    app.go("/")
    library = next((m["name"][len("nav-tab-lib-"):] for m in app.marks("nav-tab-lib-")), None)
    title = next((m["name"][len("card."):] for m in app.marks("card.")), None)
    stops = [("accueil", scroll, "/"), ("survol", hover, "/")]
    if library:
        stops += [("bibliotheque", scroll, f"/library/{library}"), ("couleurs", colours, f"/library/{library}")]
    if title:
        stops.append(("fiche", scroll, f"/media/{title}"))
    return [*stops, ("stats", scroll, "/stats"), ("reglages", scroll, "/settings/appearance"), ("repos", rest, "/stats")]


def line(name, told):
    screen = told.get("screen", {})
    three = lambda of: " ".join(f"{(of or {}).get(key) or 0:5.1f}" for key in ("median", "p95", "max"))
    missed = screen.get("missed", "-")
    return f"{name:26}{told['frames']:5}   {three(told['cpuMs'])}   {three(screen.get('gpuMs'))}   {missed:>6}"


def main():
    args = sys.argv[1:]
    keep = args.pop(args.index("--json") + 1) if "--json" in args else None
    args = [arg for arg in args if arg != "--json"]
    if not args or not args[0].isdigit():
        sys.exit(__doc__)
    app, only, told, missed = App(int(args[0])), args[1:], {}, 0
    print(f"{'':26}{'images':>5}   {'processeur (ms)':17}   {'carte (ms)':17}   manquées")
    for name, run, route in journey(app):
        if only and name not in only:
            continue
        for part, measure in run(app, route):
            told[f"{name} {part}"] = measure
            missed += 0 if name in ("couleurs", "repos") else measure.get("screen", {}).get("missed") or 0
            print(line(f"{name}, {part}", measure), flush=True)
    app.go("/")
    print(f"\nImages manquées pendant les gestes : {missed}")
    if keep:
        with open(keep, "w", encoding="utf-8") as out:
            json.dump(told, out, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
