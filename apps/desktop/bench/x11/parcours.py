#!/usr/bin/env python3
"""Le parcours X11 du bureau : de VRAIES entrées X11 (xdotool, XTEST) sur l'app d'une session ouverte par
`x11.sh up …` puis `x11.sh app …` — clavier, souris, presse-papiers, fenêtre —, relues par le canal de banc.

    python3 apps/desktop/bench/x11/parcours.py <port> <dossier> [étape …]

Étapes (toutes par défaut, dans cet ordre) : debug saisie menus reglages detail watch-together chat
plein-ecran fenetre sortie (`chat` : la page de banc `/dev/chat`, si le binaire l'a).
`sortie` ferme l'app par Alt+F4 (le gestionnaire de fenêtres), sinon par le bouton × : à relancer après. Le profil doit être
CONNECTÉ pour saisie, menus, réglages et détail (sinon : « sauté »). Chaque étape écrit une ligne
`OK|ÉCHEC|SAUTÉ étape : détail` et une capture `<dossier>/<n>-<étape>.png` ; code de sortie 1 si un échec.
"""
import os
import subprocess
import sys
import time

import drive
from drive import HERE, ask, calm, click, clipboard, drag, frame, geometry, key, mark, sh, state, type_text, window, x

PORT = drive.PORT = sys.argv[1]
OUT = sys.argv[2]
STEPS = sys.argv[3:] or ["debug", "saisie", "menus", "reglages", "detail", "watch-together", "chat", "plein-ecran",
                         "fenetre", "sortie"]
os.makedirs(OUT, exist_ok=True)
failed = False
shots = 0


def report(step, ok, detail):
    global failed, shots
    shots += 1
    path = os.path.join(OUT, f"{shots:02d}-{step}.png")
    sh("shot", PORT, path)
    verdict = {True: "OK", False: "ÉCHEC", None: "SAUTÉ"}[ok]
    failed |= ok is False
    print(f"{verdict} {step} : {detail}", flush=True)


def connected():
    return not state().get("route", "").startswith("/login")


def step_debug():
    """F9 (vraie touche) ouvre le menu de débogage ; « Copier » écrit le diagnostic, qui nomme la coquille."""
    key("F9")
    copy = mark("dbg-copy")
    if copy:
        click(copy)
    text = x("sh", "-c", "cat ${TMPDIR:-/tmp}/tentacle-debug/diagnostic.txt 2>/dev/null")
    label = next((line for line in text.splitlines() if "GPUI · Linux" in line), "")
    copied = "GPUI · Linux (X11)" in clipboard()
    report("debug", "GPUI · Linux (X11)" in label and copied,
           f"{label.strip() or 'diagnostic introuvable'} ; au presse-papiers X11 : {'oui' if copied else 'NON'}")
    key("F9")


def step_input():
    """Accents, touches mortes, Compose, puis copier (app → X11) et coller (X11 → app), relus par xclip."""
    if not connected():
        return report("saisie", None, "profil non connecté")
    # Un vrai clavier AZERTY, Compose sur Alt Gr : touches mortes et Compose NATIVES. Sur le clavier US de
    # la session, xdotool ré-affecte une touche le temps d'un appui : une app que le rendu logiciel en 4K
    # ralentit lit l'appui après la remise de la carte, et la touche morte se perd (relevé du 06/12).
    x("setxkbmap", "-layout", "fr", "-option", "compose:ralt")
    key("ctrl+k")
    type_text("Amélie")
    calm()
    key("ctrl+a", "BackSpace")
    type_text("f")
    key("dead_circumflex", "e")
    type_text("te ")
    key("Multi_key", "apostrophe", "e")
    type_text(" ")
    key("dead_diaeresis", "i")
    key("ctrl+a", "ctrl+c")
    typed = clipboard()
    ok = typed == "fête é ï"
    # Coller : xclip tient la sélection pour dix demandes (la relecture, TARGETS et le texte du collage, et
    # sous KWin le pont Xwayland ↔ Wayland qui la lit dès qu'elle change de main), au PREMIER plan
    # (`-quiet` : sinon il passe en arrière-plan en quittant son parent, et sous KWin son conteneur `--rm`
    # s'arrête avec) ; son démarrage se guette par la relecture.
    paste = subprocess.Popen(["bash", f"{HERE}/x11.sh", "x", PORT, "xclip", "-i", "-quiet", "-selection", "clipboard",
                              "-loops", "10"], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL,
                             stderr=subprocess.DEVNULL, text=True)
    paste.stdin.write("collé depuis X11 ✓")
    paste.stdin.close()
    for _ in range(20):
        time.sleep(0.5)
        if clipboard() == "collé depuis X11 ✓":
            break
    key("ctrl+a", "ctrl+v")
    time.sleep(0.5)
    paste.kill()
    key("ctrl+a", "ctrl+c")
    pasted = clipboard()
    ok &= pasted == "collé depuis X11 ✓"
    report("saisie", ok, f"tapé → copié « {typed} » ; collé → relu « {pasted} »")
    key("Escape")


def step_menus():
    """Les menus de la colonne (dans la fenêtre) s'ouvrent au clic et se ferment à Échap."""
    if not connected():
        return report("menus", None, "profil non connecté")
    seen = []
    for name, expected in (("nav-customize", "editor"), ("nav-avatar", "account")):
        m = mark(name)
        if not m:
            seen.append(f"{name} absent")
            continue
        click(m)
        opened = state().get("navMenu")
        key("Escape")
        seen.append(f"{name} → {opened} puis {state().get('navMenu')}")
        if opened != expected:
            seen.append("ÉCHEC")
    click(mark("nav-avatar"))
    report("menus", "ÉCHEC" not in seen, " ; ".join(seen))
    key("Escape")


def step_settings():
    """Le compte → réglages, puis cinq crans de molette X11 (boutons 4/5)."""
    if not connected():
        return report("reglages", None, "profil non connecté")
    click(mark("nav-avatar"))
    entry = mark("nav-account-settings") or mark("nav-account-")
    if entry:
        click(entry)
    calm()
    route = state().get("route", "")
    x("xdotool", "mousemove", "--window", window(), "900", "600", "click", "--repeat", "5", "--delay", "80", "5")
    time.sleep(1.2)
    top = state().get("scrollTop", 0)
    report("reglages", route.startswith("/settings") and top > 0, f"route {route}, défilé de {top}")


def step_detail():
    """Un vrai clic sur « Voir la fiche » de la scène de l'accueil ouvre la fiche du titre."""
    if not connected():
        return report("detail", None, "profil non connecté")
    click(mark("nav-tab-home"))
    calm()
    info = mark("scene.details")
    if info:
        click(info)
        time.sleep(1)
        calm()
    route = state().get("route", "")
    report("detail", route.startswith("/media/"), f"route {route}")


def step_wt():
    """Le bouton Watch Together de la barre ouvre son panneau (un popup dans la fenêtre), Échap le ferme."""
    if not connected():
        return report("watch-together", None, "profil non connecté")
    ask({"op": "go", "route": "/"})
    time.sleep(1)
    calm()
    button = mark("nav-wt")
    if not button:
        return report("watch-together", None, "pas de bouton (le serveur ne le propose pas)")
    click(button)
    calm()
    opened = mark("wt-") or mark("wt.")
    report("watch-together", opened is not None, f"repère du panneau : {opened['name'] if opened else 'aucun'}")
    key("Escape")


def step_chat():
    """Le chat de Watch Together sans séance (`/dev/chat`, page de banc du menu de débogage, s'il est dans
    ce binaire) : un vrai clic dans la saisie, du texte avec touche morte et emoji tapés en X11, relu par
    le presse-papiers."""
    ask({"op": "go", "route": "/dev/chat"})
    time.sleep(1.5)
    send = mark("wt-chat-send")
    if not send:
        return report("chat", None, "pas de /dev/chat dans ce binaire")
    click({**send, "x": send["x"] - 160})
    type_text("Salut ")
    key("dead_circumflex", "o")
    type_text(" 🐙")
    key("ctrl+a", "ctrl+c")
    typed = clipboard()
    report("chat", typed == "Salut ô 🐙", f"saisie relue « {typed} »")
    key("Escape")


def has_wm():
    return "window id" in x("xprop", "-root", "_NET_SUPPORTING_WM_CHECK")


def step_fullscreen():
    """F11 prend puis rend le plein écran (la fenêtre revient à sa taille)."""
    if not has_wm():
        return report("plein-ecran", None, "aucun gestionnaire : le plein écran est un état EWMH qu'il applique")
    before = state()["window"]
    key("F11")
    time.sleep(1)
    on = state()["window"]
    key("F11")
    time.sleep(1)
    off = state()["window"]
    ok = on["fullscreen"] and not off["fullscreen"] and off["width"] == before["width"]
    report("plein-ecran", ok, f"{before['width']:.0f}×{before['height']:.0f} → {on['width']:.0f}×{on['height']:.0f} "
           f"(plein écran {on['fullscreen']}) → {off['width']:.0f}×{off['height']:.0f}")


def step_window():
    """Barre de titre du gestionnaire : double clic (agrandir, rendre), glisser (déplacer) ; coin bas droit
    tiré (redimensionner) ; une taille sous le minimum de l'app est refusée (960 × 600)."""
    notes = []
    left, right, top, bottom = frame()
    if top == 0:
        return report("fenetre", None, "pas de décoration serveur (aucun gestionnaire ?)")
    gx, gy, gw, gh = geometry()
    title = (str(gx + gw // 3), str(gy - top // 2))
    x("xdotool", "mousemove", *title, "click", "--repeat", "2", "--delay", "120", "1")
    time.sleep(1.2)
    maxi = state()["window"]["maximized"]
    gx2, gy2, _, _ = geometry()
    x("xdotool", "mousemove", str(gx2 + 300), str(gy2 - top // 2), "click", "--repeat", "2", "--delay", "120", "1")
    time.sleep(1.2)
    notes.append(f"double clic : agrandie {maxi}, rendue {not state()['window']['maximized']}")
    gx, gy, gw, gh = geometry()
    drag((gx + gw // 3, gy - top // 2), (-160, 60))
    time.sleep(0.8)
    nx, ny, _, _ = geometry()
    moved = (nx, ny) != (gx, gy)
    notes.append(f"glissée de ({gx},{gy}) à ({nx},{ny})")
    # Le coin bas droit, fenêtre ramenée en haut à gauche de l'écran (le glisser a pu la pousser dehors).
    x("xdotool", "windowmove", window(), "60", "60")
    time.sleep(0.8)
    nx, ny, _, _ = geometry()
    # Dans un bord fin (openbox : 1 px à droite) ; sinon 2 px au-delà du client — dans le bord de xfwm4
    # (5 px), dans la prise invisible de Breeze sous KWin (bords de 0 px). Éprouvé à la main sur les trois.
    corner = (nx + gw + (right - 1 if 0 < right < 3 else 2), ny + gh + (bottom - 1 if 0 < bottom < 3 else 2))
    before = state()["window"]
    drag(corner, (-200, -150))
    time.sleep(1)
    resized = state()["window"]
    notes.append(f"coin tiré : {resized['width']:.0f}×{resized['height']:.0f}")
    x("xdotool", "windowsize", window(), "700", "400")
    time.sleep(1)
    small = state()["window"]
    notes.append(f"700×400 demandé : {small['width']:.0f}×{small['height']:.0f}")
    x("xdotool", "windowsize", window(), "1440", "900")
    time.sleep(1)
    ok = maxi and moved and resized["width"] < before["width"] and small["width"] >= 960 and small["height"] >= 600
    report("fenetre", ok, " ; ".join(notes))


def step_exit():
    """Alt+F4 : le gestionnaire demande la fermeture (WM_DELETE_WINDOW) → la porte de sortie (`exit.rs`)."""
    x("xdotool", "windowactivate", "--sync", window())
    key("alt+F4")
    time.sleep(3.5)
    how = "Alt+F4"
    if x("xdotool", "search", "--name", "Tentacle TV").strip():
        # Un gestionnaire sans ce raccourci (le KWin du banc, `--no-global-shortcuts`) : le bouton × de
        # sa barre de titre, à droite.
        _, _, top, _ = frame()
        gx, gy, gw, _ = geometry()
        x("xdotool", "mousemove", str(gx + gw - 12), str(gy - top // 2), "sleep", "0.3", "click", "1")
        time.sleep(3.5)
        how = "bouton × (pas d'Alt+F4 chez ce gestionnaire)"
    if x("xdotool", "search", "--name", "Tentacle TV").strip():
        # Aucun gestionnaire (ni raccourci ni barre de titre) : « Quitter » de l'app, Ctrl+Q sous Linux.
        key("ctrl+q")
        time.sleep(3.5)
        how = "Ctrl+Q (ni Alt+F4 ni bouton × : aucun gestionnaire)"
    gone = not x("xdotool", "search", "--name", "Tentacle TV").strip()
    report("sortie", gone, f"{how} : fenêtre fermée, processus parti" if gone else f"{how} : toujours là")


ACTIONS = {"debug": step_debug, "saisie": step_input, "menus": step_menus, "reglages": step_settings,
           "detail": step_detail, "watch-together": step_wt, "chat": step_chat, "plein-ecran": step_fullscreen,
           "fenetre": step_window, "sortie": step_exit}
for name in STEPS:
    try:
        ACTIONS[name]()
    except Exception as error:  # une étape cassée n'arrête pas le parcours
        failed = True
        print(f"ÉCHEC {name} : {error}", flush=True)
sys.exit(1 if failed else 0)
