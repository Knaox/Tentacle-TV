"""La COURBE de mémoire d'une app qu'on parcourt (`mem_defile.py`) : un relevé toutes les 500 ms, à part du parcours."""
import csv
import json
import socket
import threading
import time

import mem_linux

IMAGES = ["entries", "decodedMb", "cpuMb", "inUseMb", "encodedMb", "loads", "evictions"]
CURVE = ["t", "etape", "tenu", "rss", "anon", "fichiers", "swap", "vram", "defile", "pages"] + IMAGES
PARTS = {"rss": "VmRSS", "anon": "RssAnon", "file": "RssFile", "swap": "VmSwap"}


class Channel:
    """Une connexion au canal de banc (il en sert plusieurs)."""

    def __init__(self, port):
        self.stream = socket.create_connection(("127.0.0.1", port), timeout=120).makefile("rw")

    def ask(self, op, **fields):
        self.stream.write(json.dumps({"op": op, **fields}) + "\n")
        self.stream.flush()
        return json.loads(self.stream.readline() or "{}")


class Curve(threading.Thread):
    """La courbe, relevée à part du parcours."""

    def __init__(self, port, pid, path):
        super().__init__(daemon=True)
        self.channel, self.pid, self.step, self.over = Channel(port), pid, "départ", False
        self.start_at, self.peaks, self.out = time.time(), {}, open(path, "w", newline="", encoding="utf-8")
        self.rows = csv.writer(self.out)
        self.rows.writerow(CURVE)

    def run(self):
        rank, vram = 0, None
        while not self.over:
            began = time.time()
            try:
                status = mem_linux.status(self.pid)
                state = self.channel.ask("state")
            except (OSError, ValueError):
                return
            if rank % 6 == 0:
                vram = mem_linux.vram_mb(self.pid)
            rank += 1
            mib = {key: round(status.get(name, 0) / 1024, 1) for key, name in PARTS.items()}
            images = state.get("images", {})
            self.rows.writerow(
                [round(began - self.start_at, 1), self.step, round(mib["anon"] + mib["swap"], 1), mib["rss"], mib["anon"], mib["file"], mib["swap"], vram]
                + [state.get("scrollTop"), state.get("pagesAlive")]
                + [images.get(key) for key in IMAGES]
            )
            self.out.flush()
            peak = self.peaks.setdefault(self.step, {"tenu": 0, "rss": 0, "vram": 0, "decodedMb": 0})
            held = round(mib["anon"] + mib["swap"], 1)
            seen = {"tenu": held, "rss": mib["rss"], "vram": vram or 0, "decodedMb": images.get("decodedMb") or 0}
            for key, value in seen.items():
                peak[key] = max(peak[key], value)
            time.sleep(max(0.0, 0.5 - (time.time() - began)))
