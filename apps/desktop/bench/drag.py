#!/usr/bin/env python3
"""Un GLISSER par le canal de banc : drag.py <port> <x0> <y0> <x1> <y1> [pas]

    apps/desktop/bench/drag.py 5890 400 300 400 520

Appuie en (x0, y0), passe par `pas` positions intermédiaires bouton tenu (`pointer` avec
`"pressed": true`), relâche en (x1, y1). Une pause de 40 ms entre deux étapes : GPUI ne pose la
cible de dépôt (`on_drop`, `drag_over`) qu'à l'image suivant le départ du glisser — envoyés dans la
même image, le dépôt n'arrive jamais. Contrat : apps/desktop/bench/CANAL.md (`down`, `pointer`, `up`).
"""
import json
import socket
import sys
import time

port = int(sys.argv[1])
x0, y0, x1, y1 = (float(value) for value in sys.argv[2:6])
steps = int(sys.argv[6]) if len(sys.argv) > 6 else 8
with socket.create_connection(("127.0.0.1", port), timeout=30) as channel:
    stream = channel.makefile("rw", encoding="utf-8")

    def ask(request):
        stream.write(json.dumps(request) + "\n")
        stream.flush()
        answer = json.loads(stream.readline() or "{}")
        if not answer.get("ok"):
            sys.exit(f"refus : {request} → {answer}")
        time.sleep(0.04)

    ask({"op": "pointer", "x": x0, "y": y0})
    ask({"op": "down", "x": x0, "y": y0})
    for step in range(1, steps + 1):
        t = step / steps
        ask({"op": "pointer", "x": x0 + (x1 - x0) * t, "y": y0 + (y1 - y0) * t, "pressed": True})
    ask({"op": "up", "x": x1, "y": y1})
print("glisser joué")
