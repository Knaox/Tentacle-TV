"""Les gestes du banc X11 (`parcours.py`) : de vraies entrées X11 par `x11.sh x <port> xdotool …`, relues par
le canal de banc (`../ask.py`). `PORT` se pose avant le premier geste (`drive.PORT = …`)."""
import json
import os
import subprocess
import time

HERE = os.path.dirname(os.path.abspath(__file__))
PORT = None


def sh(*args, stdin=None, check=False):
    """Une commande de `x11.sh` ; rend sa sortie standard."""
    run = subprocess.run(["bash", f"{HERE}/x11.sh", *args], input=stdin, capture_output=True, text=True, timeout=120)
    if check and run.returncode != 0:
        raise RuntimeError(f"{args}: {run.stderr.strip()}")
    return run.stdout


def x(*args, stdin=None):
    return sh("x", PORT, *args, stdin=stdin)


def ask(*requests):
    out = sh("ask", PORT, *[json.dumps(r) for r in requests])
    return [json.loads(line) for line in out.splitlines() if line.startswith("{")]


def state():
    return ask({"op": "state"})[-1]


def calm():
    ask({"op": "waitCalm"})


def mark(prefix):
    marks = ask({"op": "find", "name": prefix})[-1].get("marks", [])
    return marks[0] if marks else None


def window():
    return x("xdotool", "search", "--name", "Tentacle TV").split()[0]


def click(m, button=1):
    """Un vrai clic X11 au centre d'un repère du canal : ses points (repère de la fenêtre) × l'échelle
    = les pixels de l'écran que xdotool attend."""
    scale = state()["window"]["scale"]
    cx, cy = int((m["x"] + m["width"] / 2) * scale), int((m["y"] + m["height"] / 2) * scale)
    x("xdotool", "mousemove", "--window", window(), str(cx), str(cy), "sleep", "0.15", "click", str(button))
    time.sleep(0.6)


def key(*keys):
    x("xdotool", "key", "--delay", "60", *keys)
    time.sleep(0.4)


def type_text(text):
    x("xdotool", "type", "--delay", "40", text)
    time.sleep(0.4)


def clipboard():
    return x("xclip", "-o", "-selection", "clipboard")


def frame():
    """Bord gauche, droit, haut, bas de la décoration du gestionnaire (`_NET_FRAME_EXTENTS`)."""
    out = x("xprop", "-id", window(), "_NET_FRAME_EXTENTS")
    try:
        return [int(v) for v in out.split("=")[1].split(",")]
    except (IndexError, ValueError):
        return [0, 0, 0, 0]


def geometry():
    out = x("xdotool", "getwindowgeometry", "--shell", window())
    values = dict(line.split("=") for line in out.split() if "=" in line)
    return int(values["X"]), int(values["Y"]), int(values["WIDTH"]), int(values["HEIGHT"])


def drag(start, delta, steps=6):
    """Un glisser d'écran PROGRESSIF (bouton tenu, petits pas espacés) : un gestionnaire ne prend un
    déplacement qu'au-delà de son seuil, mouvement après mouvement."""
    moves = ["mousemove", str(start[0]), str(start[1]), "sleep", "0.2", "mousedown", "1", "sleep", "0.2"]
    for i in range(1, steps + 1):
        moves += ["mousemove", str(start[0] + delta[0] * i // steps), str(start[1] + delta[1] * i // steps), "sleep", "0.08"]
    x("xdotool", *moves, "sleep", "0.3", "mouseup", "1")
