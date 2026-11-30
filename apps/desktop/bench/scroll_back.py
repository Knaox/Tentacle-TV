#!/usr/bin/env python3
"""Le RETOUR dans une bibliothèque défilée (I-7) : les affiches reviennent-elles sans attente ?

    python3 apps/desktop/bench/scroll_back.py <port> <bibliothèque> [pas]

Défile jusqu'en bas, attend le calme (les affiches du haut sont relâchées, puis évincées), puis
REMONTE pas à pas (600 points, toutes les 80 ms, la vitesse d'une molette) et relève après chaque
pas, sans attendre : `imagesLoading` (images en chargement : à l'écran ou à l'approche) et le temps
de réponse du canal (un rendu bloqué se verrait). Dit le nombre de pas où des images chargeaient
encore, et le pire. Puis une capture en haut, au calme (aucune affiche grise attendue).
Contrat du canal : apps/desktop/bench/CANAL.md.
"""
import json
import socket
import sys
import time

port, library = int(sys.argv[1]), sys.argv[2]
step = int(sys.argv[3]) if len(sys.argv) > 3 else 600
channel = socket.create_connection(("127.0.0.1", port), timeout=120)
stream = channel.makefile("rw")


def ask(op, **fields):
    stream.write(json.dumps({"op": op, **fields}) + "\n")
    stream.flush()
    return json.loads(stream.readline() or "{}")


for _ in range(4):
    if not ask("state").get("modal"):
        break
    ask("key", key="escape")
    time.sleep(0.6)
ask("go", route=f"/library/{library}")
ask("waitCalm", ms=15000)
for _ in range(200):
    ask("wheel", x=700, y=500, dx=0, dy=-step)
    time.sleep(0.08)
ask("waitCalm", ms=15000)
time.sleep(35)  # au-delà de 30 s, les affiches du haut ne sont plus gardées en mémoire
before = ask("state").get("images", {})
loading_steps, worst, slowest, steps = 0, 0, 0.0, 0
for _ in range(200):
    ask("wheel", x=700, y=500, dx=0, dy=step)
    time.sleep(0.08)
    started = time.time()
    state = ask("state")
    slowest = max(slowest, time.time() - started)
    steps += 1
    loading = state.get("imagesLoading", 0)
    if loading:
        loading_steps += 1
        worst = max(worst, loading)
    if state.get("scrollTop", 1) == 0 and steps > 3:
        break
ask("waitCalm", ms=15000)
after = ask("state").get("images", {})
print(
    f"{steps} pas de remontée : {loading_steps} avec des images en chargement (au pire {worst}) ; "
    f"réponse du canal la plus lente {slowest * 1000:.0f} ms ; chargements {before.get('loads')} → "
    f"{after.get('loads')}, décodées {after.get('decodedMb')} Mo"
)
