#!/usr/bin/env python3
"""LA MÉMOIRE AU DÉFILEMENT sous Linux : le même parcours, d'une version à l'autre, et sa courbe.

    python3 apps/desktop/bench/mem_defile.py <port> <pid> <dossier> [étapes…]

L'app tourne déjà, canal ouvert (`CANAL.md`), à l'échelle de l'écran visé : une instance À LA FOIS (le PSS se
partage avec les autres bancs). Deux versions se comparent sur `tenu` = anonyme + ÉCHANGE : une machine chargée pousse
l'anonyme en échange d'un coup, ce qui ressemble à une mémoire rendue. À lancer sur l'hôte, là où `/proc/<pid>` se lit. Étapes, dans l'ordre donné (défaut : `parcours`, puis `repos`) :

  parcours   l'accueil défilé jusqu'en bas et remonté ; chaque bibliothèque de la colonne, entière, et remontée ;
             trois fiches ; l'accueil
  repos      60 s sans rien toucher (`REPOS_S`)
  tours      dix allers-retours accueil ↔ bibliothèque ↔ fiche (`TOURS`), un relevé par tour : la courbe doit être plate ;
             chaque bibliothèque a `LECTURE_S` (5) pour finir de se lire
  extension  la première page d'extension de la colonne, défilée et remontée
  couleur    la plus longue bibliothèque (`ROUTES`), ouverte, à peine défilée, quittée : ce qu'elle laisse
  octave     la bibliothèque d'Octave (ses pochettes), défilée et remontée

`<dossier>/courbe.csv` : un point toutes les 500 ms (tenu, résident, anonyme, fichiers, échange, carte graphique une fois
sur six, et le cache des images). `<dossier>/etapes.csv` : au bout de chaque étape, avec le PSS et la mémoire du pilote.
`<dossier>/pics.csv` : le plus haut de chaque étape. `ROUTES=/library/a,/library/b` impose les bibliothèques.
`SOURIS="<commande>"` : la molette et le pointeur d'une VRAIE souris factice, dont la commande lit `glide`, `wheel`,
`sleep` sur son entrée (`fakeinput -` dans un KWin virtuel) : quatre crans, une pause sur une affiche, et ainsi de
suite, comme une main. Les cartes s'y survolent : ce que le canal seul ne fait pas.
`TAS=<dossier>` : au bout de chaque étape, qui tient le tas (`heap_trace.py` ; l'app lancée avec
`TENTACLE_HEAP_TRACE=<dossier>`, binaire `bench`).
"""
import csv
import os
import pathlib
import shlex
import subprocess
import sys
import time

import mem_linux
from mem_curve import IMAGES, Channel, Curve

STEPS = ["etape", "t", "tenu", "pss", "rss", "anon", "fichiers", "swap", "vram", "fils", "route", "pages"] + IMAGES


class Walk:
    def __init__(self, port, pid, out):
        self.channel, self.pid, self.out = Channel(port), pid, out
        self.ask = self.channel.ask
        self.curve = Curve(port, pid, out / "courbe.csv")
        self.steps = open(out / "etapes.csv", "w", newline="", encoding="utf-8")
        self.rows = csv.writer(self.steps)
        self.rows.writerow(STEPS)
        self.curve.start()
        # La plus longue bibliothèque vue (`tours` y revient).
        self.longest = None
        self.heaps = 0
        hand = os.environ.get("SOURIS")
        pipe = {"stdin": subprocess.PIPE, "stdout": subprocess.DEVNULL, "text": True}
        self.hand = subprocess.Popen(shlex.split(hand), **pipe) if hand else None

    def calm(self, ms=12000):
        self.ask("waitCalm", ms=ms)

    def close_modal(self):
        """Les fenêtres d'un profil neuf (nouveautés, personnage) arrêtent la molette, et l'une vient tard : Échap."""
        quiet = 0
        for _ in range(24):
            if self.ask("state").get("modal"):
                self.ask("key", key="escape")
                quiet = 0
            else:
                quiet += 1
            if quiet >= 8:
                return
            time.sleep(0.6)

    def begin(self, name):
        self.curve.step = name

    def note(self, name=None):
        name = name or self.curve.step
        totals, _, _ = mem_linux.measure(self.pid)
        state = self.ask("state")
        images = state.get("images", {})
        line = [name, round(time.time() - self.curve.start_at, 1)]
        held = totals["anon"] + totals["swap"]
        line += [round(held, 1)] + [round(totals[key], 1) for key in ("pss", "rss", "anon", "file", "swap")]
        line += [totals["vram"], totals["threads"], state.get("route"), state.get("pagesAlive")]
        self.rows.writerow(line + [images.get(key) for key in IMAGES])
        self.steps.flush()
        shown = f"tenu {held:.0f} · PSS {totals['pss']:.0f} · RSS {totals['rss']:.0f} · carte {totals['vram']}"
        print(
            f"{time.strftime('%H:%M:%S')} {name:<22} {shown} · images {images.get('entries')} "
            f"({images.get('decodedMb')} Mo, en usage {images.get('inUseMb')}) · évictions {images.get('evictions')}",
            flush=True,
        )

        if os.environ.get("TAS"):
            folder, self.heaps = pathlib.Path(os.environ["TAS"]), self.heaps + 1
            (folder / "ask").touch()
            written = folder / f"heap-{self.heaps}.txt"
            for _ in range(40):
                if written.exists():
                    break
                time.sleep(0.25)
            print(f"  tas : {written.name} = {name}", flush=True)

    def scroll(self, down, limit=int(os.environ.get("CRANS", "3000"))):
        """Une molette tenue (240 points toutes les 40 ms) jusqu'au bout de la page ; ou une main (`SOURIS`)."""
        last, same = None, 0
        for rank in range(limit):
            if self.hand:
                self.burst(rank, down)
            else:
                self.ask("wheel", x=960, y=620, dx=0, dy=-240 if down else 240)
                time.sleep(0.04)
                if rank % 5:
                    continue
            state = self.ask("state")
            top = state.get("scrollTop")
            # Une suite qui arrive allonge la page : le bout n'est sûr qu'après quelques pas sans bouger ni rien attendre.
            same = same + 1 if top == last and not state.get("inFlight") else 0
            # … ni avant cinq secondes : une bibliothèque rangée par couleur lit toute sa suite derrière l'écran.
            if same >= (25 if down else 2):
                break
            last = top
        self.calm()
        return last

    def burst(self, rank, down):
        """Quatre crans, puis la main s'arrête sur une affiche."""
        x, y = 560 + 190 * (rank % 6), 420 + 110 * (rank % 4)
        self.hand.stdin.write(f"glide {x} {y} 120\nwheel {4 if down else -4} 40\n")
        self.hand.stdin.flush()
        time.sleep(0.8)

    def go(self, route):
        self.ask("go", route=route)
        self.calm()

    def there_and_back(self, name):
        self.begin(name + "-bas")
        bottom = self.scroll(True)
        self.note()
        self.begin(name + "-haut")
        self.scroll(False)
        self.note()
        print(f"  {name} : défilé jusqu'à {bottom}", flush=True)
        return bottom or 0

    def libraries(self):
        if os.environ.get("ROUTES"):
            return os.environ["ROUTES"].split(",")
        marks = self.ask("find", name="nav-tab-lib-").get("marks", [])
        return ["/library/" + mark["name"][len("nav-tab-lib-") :] for mark in marks]

    def titles(self):
        """Des fiches à ouvrir : les cartes de la page courante."""
        found = []
        for mark in self.ask("find", name="card.").get("marks", []):
            parts = mark["name"].split(".")
            if len(parts) == 2 and parts[1] not in found:
                found.append(parts[1])
        return found


def walk(on):
    on.begin("accueil")
    on.go("/")
    time.sleep(6)
    on.note()
    on.there_and_back("accueil")
    libraries = on.libraries()
    if not libraries:
        print("aucune bibliothèque dans la colonne", file=sys.stderr)
        return
    titles, reached = [], -1
    for rank, library in enumerate(libraries, 1):
        on.begin(f"biblio-{rank}")
        on.go(library)
        on.note()
        found = on.titles()
        bottom = on.there_and_back(f"biblio-{rank}")
        if bottom > reached:
            reached, titles, on.longest = bottom, found, library
    on.begin("fiches")
    for title in titles[:3]:
        on.go(f"/media/{title}")
        time.sleep(3)
    print(f"  fiches ouvertes : {len(titles[:3])}", flush=True)
    on.note()
    on.begin("retour-accueil")
    on.go("/")
    time.sleep(2)
    on.note()


def rest(on):
    on.begin("repos")
    time.sleep(int(os.environ.get("REPOS_S", "60")))
    on.note()


def rounds(on):
    on.go("/")
    library = on.longest or on.libraries()[-1]
    for rank in range(1, int(os.environ.get("TOURS", "10")) + 1):
        on.begin(f"tour-{rank}")
        on.go("/")
        on.scroll(True)
        on.go(library)
        # Rangée par couleur, elle lit sa suite derrière l'écran : quittée avant la fin, elle n'en garde rien, et deux
        # passages ne se comparent plus.
        time.sleep(int(os.environ.get("LECTURE_S", "5")))
        titles = on.titles()
        on.scroll(True)
        if titles:
            on.go(f"/media/{titles[rank % len(titles)]}")
            time.sleep(1.5)
        on.go("/")
        on.note()


def extension(on):
    on.go("/")
    marks = on.ask("find", name="nav-tab-page-").get("marks", [])
    route = os.environ.get("EXTENSION") or (marks and marks[0]["name"])
    if not route:
        print("aucune page d'extension", file=sys.stderr)
        return
    on.begin("extension")
    if route.startswith("/"):
        on.go(route)
    else:
        on.ask("click", find=route)
        on.calm()
    time.sleep(3)
    on.there_and_back("extension")


def color(on):
    """La plus longue bibliothèque, ouverte et à peine défilée ; l'accueil, et vingt-cinq secondes de calme."""
    on.go("/")
    on.begin("ouverte")
    on.go(on.libraries()[-1])
    time.sleep(15)
    on.note()
    on.begin("défilée")
    for _ in range(40):
        on.ask("wheel", x=960, y=620, dx=0, dy=-600)
        time.sleep(0.1)
    on.note()
    on.begin("quittée")
    on.go("/")
    time.sleep(25)
    on.note()


def octave(on):
    on.begin("octave")
    on.go(os.environ.get("OCTAVE", "/octave/library"))
    time.sleep(3)
    on.there_and_back("octave")


KNOWN = {"parcours": walk, "couleur": color, "repos": rest, "tours": rounds, "extension": extension, "octave": octave}


def main():
    port, pid, out = int(sys.argv[1]), int(sys.argv[2]), pathlib.Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    on = Walk(port, pid, out)
    on.go("/")
    on.close_modal()
    for name in sys.argv[4:] or ["parcours", "repos"]:
        KNOWN[name](on)
    on.curve.over = True
    on.curve.join(5)
    with open(out / "pics.csv", "w", newline="", encoding="utf-8") as peaks:
        rows = csv.writer(peaks)
        rows.writerow(["etape", "tenu", "rss", "vram", "decodedMb"])
        for step, peak in on.curve.peaks.items():
            rows.writerow([step] + list(peak.values()))


if __name__ == "__main__":
    main()
