#!/usr/bin/env python3
"""Parle au canal de banc : ask.py <port> '<requête JSON>' … — une réponse JSON par ligne.

    apps/desktop/bench/ask.py 5710 '{"op":"waitCalm"}' '{"op":"state"}' '{"op":"shot","path":"/tmp/a.png"}'

Sort en erreur (1) si une réponse dit `"ok": false`. Contrat : apps/desktop/bench/CANAL.md.
"""
import json
import socket
import sys

port = int(sys.argv[1])
failed = False
with socket.create_connection(("127.0.0.1", port), timeout=60) as channel:
    stream = channel.makefile("rw")
    for request in sys.argv[2:]:
        stream.write(request + "\n")
        stream.flush()
        answer = stream.readline().strip()
        print(answer)
        failed |= not json.loads(answer or "{}").get("ok", False)
sys.exit(1 if failed else 0)
