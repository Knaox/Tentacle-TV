#!/usr/bin/env python3
"""Une SUITE d'images par le canal de banc : burst.py <port> <dossier> <secondes> [requête préalable …]

    apps/desktop/bench/burst.py 5830 /tmp/suite 4 '{"op":"waitCalm"}'

Joue d'abord les requêtes données, puis enchaîne `shot` aussi vite que le canal répond pendant
<secondes> ; écrit `NNN.png` et `times.txt` (ms depuis la première capture, une ligne par image).
Contrat du canal : apps/desktop/bench/CANAL.md. Analyse : apps/desktop/tools/motion_track.py.
"""
import json
import os
import socket
import sys
import time

port, folder, seconds = int(sys.argv[1]), sys.argv[2], float(sys.argv[3])
os.makedirs(folder, exist_ok=True)
with socket.create_connection(("127.0.0.1", port), timeout=60) as channel:
    stream = channel.makefile("rw")

    def ask(request):
        stream.write(json.dumps(request) + "\n")
        stream.flush()
        answer = json.loads(stream.readline() or "{}")
        if not answer.get("ok"):
            sys.exit(f"refus : {request} → {answer}")
        return answer

    for raw in sys.argv[4:]:
        ask(json.loads(raw))
    start = time.perf_counter()
    times = []
    index = 0
    while time.perf_counter() - start < seconds:
        at = time.perf_counter()
        ask({"op": "shot", "path": os.path.abspath(os.path.join(folder, f"{index:03d}.png"))})
        times.append(f"{(at - start) * 1000:.0f}")
        index += 1
with open(os.path.join(folder, "times.txt"), "w", newline="\n") as out:
    out.write("\n".join(times) + "\n")
print(f"{index} images en {seconds} s → {folder}")
