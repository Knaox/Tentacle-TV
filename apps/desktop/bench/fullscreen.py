#!/usr/bin/env python3
"""Le plein écran de la fenêtre, par le canal de banc : fullscreen.py <port> [--watch <itemId>]

Linux (le défaut du 03/12 : « F11 ne rend pas la fenêtre ») — l'app dans un KWin VIRTUEL, fenêtre
NORMALE et active (sans TENTACLE_BACKGROUND : le raccourci vise la fenêtre qui a le clavier).

  PAGE     F11 prend le plein écran ; F11 le rend, la fenêtre à sa taille d'avant.
  LECTEUR  (--watch, une session connectée) : F dans le lecteur, sortie → la fenêtre est RENDUE ;
           plein écran pris AVANT la lecture (F11), sortie → il RESTE ; F11 le rend.

Sur un compte réel : binaire `--features bench` ET `TENTACLE_BENCH_NO_REPORTS=1`, la ligne « rapport
de lecture retenu » au journal. Sort en erreur (1) au premier attendu manqué. Contrat : CANAL.md.
"""
import json
import socket
import sys
import time

port = int(sys.argv[1])
item = sys.argv[sys.argv.index("--watch") + 1] if "--watch" in sys.argv else None
channel = socket.create_connection(("127.0.0.1", port), timeout=60)
stream = channel.makefile("rw")
failed = False


def ask(**request):
    stream.write(json.dumps(request) + "\n")
    stream.flush()
    return json.loads(stream.readline() or "{}")


def window():
    return ask(op="state")["window"]


def expect(label, fullscreen, size=None, within=3.0):
    """Attend l'état voulu (le compositeur répond en une image ou deux), puis le dit."""
    global failed
    deadline = time.monotonic() + within
    while True:
        seen = window()
        ok = seen["fullscreen"] == fullscreen and (size is None or (seen["width"], seen["height"]) == size)
        if ok or time.monotonic() > deadline:
            break
        time.sleep(0.05)
    failed |= not ok
    state = "plein écran" if seen["fullscreen"] else "fenêtrée"
    print(f"{'ok ' if ok else 'RATÉ'} {label} : {state}, {seen['width']:.0f} × {seen['height']:.0f}")


def key(name):
    ask(op="key", key=name)


start = window()
home = (start["width"], start["height"])
if start["fullscreen"]:
    sys.exit("la fenêtre est déjà en plein écran : rien à éprouver")

key("f11")
expect("page, F11", True)
key("f11")
expect("page, F11 de nouveau (taille d'avant)", False, home)

if item:
    def watch():
        ask(op="go", route=f"/watch/{item}")
        time.sleep(4.0)

    def leave():
        ask(op="back")

    watch()
    key("f")
    expect("lecteur, F", True)
    leave()
    expect("sortie du lecteur : plein écran RENDU", False, home)
    key("f11")
    expect("page, F11 avant la lecture", True)
    watch()
    leave()
    time.sleep(1.0)
    expect("sortie du lecteur : le plein écran de l'utilisateur RESTE", True)
    key("f11")
    expect("page, F11 : rendue", False, home)

sys.exit(1 if failed else 0)
