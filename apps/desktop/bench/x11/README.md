# Le banc X11 du bureau GPUI

Le bureau GPUI a deux moteurs de fenêtres sous Linux (`wayland` et `x11`, compilés tous deux :
`apps/desktop/Cargo.toml`). GPUI prend X11 quand `WAYLAND_DISPLAY` est vide et `DISPLAY` nommé — une
session X.Org, ou une app lancée hors de Wayland. Ce banc ouvre l'app dans une session X11 À SOI, sans
rien montrer ni faire entendre sur l'écran de l'utilisateur, et la pilote par de VRAIES entrées X11
(XTEST : clavier, souris, presse-papiers, gestionnaire de fenêtres).

| Environnement | Commande | Rendu | Gestionnaire |
|---|---|---|---|
| Xwayland d'un KWin virtuel | `x11.sh up kwin <port>` | la vraie carte (Vulkan) | KWin (compositeur) |
| Xvfb en conteneur | `x11.sh up xvfb <port> openbox` | Vulkan logiciel (llvmpipe) | openbox, SANS compositeur |
| | `x11.sh up xvfb <port> xfwm4` | | xfwm4, compositeur intégré |
| | `x11.sh up xvfb <port> xfwm4-nocomp` / `none` | | xfwm4 sans compositeur / aucun |

```bash
export CARGO_TARGET_DIR=…                    # le binaire : cargo build --profile fast -p tentacle-gpui --features bench
apps/desktop/bench/x11/x11.sh up xvfb 5811 openbox 1920x1080 96
apps/desktop/bench/x11/x11.sh app 5811                       # canal de banc 5811, menu DEBUG, muette
python3 apps/desktop/bench/x11/parcours.py 5811 /tmp/x11-openbox
apps/desktop/bench/x11/x11.sh shot 5811 /tmp/ecran.png       # l'écran entier de la session
apps/desktop/bench/x11/x11.sh x 5811 xdotool key F9          # toute commande X11 dans la session
apps/desktop/bench/x11/x11.sh down 5811
X11_PROFILE_SOURCE=<profil de banc connecté> apps/desktop/bench/x11/matrice.sh /tmp/matrice   # tout
```

Fichiers : `x11.sh` (les sessions), `parcours.py` (les étapes), `drive.py` (les gestes : clic au centre
d'un repère du canal, touches, glisser progressif, presse-papiers), `matrice.sh` (chaque environnement,
le parcours entier : kwin, openbox, xfwm4, xfwm4-nocomp, none, openbox à 192 et à 144 dpi),
`Containerfile` (l'image de Xvfb).

- **Le choix de X11 se prouve** par le menu de débogage (F9) : son en-tête dit « GPUI · Linux (X11) »
  (`tentacle-gpui-kit/src/debug/platform.rs`), « Copier » l'écrit dans `<tmp>/tentacle-debug/diagnostic.txt`
  (étape `debug` du parcours).
- **Le parcours** (`parcours.py`) : F9 et le diagnostic ; recherche avec accents, touches mortes (ê, ï) et
  touche Compose (é), relus par le presse-papiers X11 (copier de l'app → `xclip -o`, puis `xclip -i` →
  coller dans l'app) ; menus de la barre ; réglages et molette X11 ; une fiche ; F11 aller-retour ; barre de
  titre du gestionnaire (double clic, glisser), coin tiré, taille minimale (960 × 600) ; Alt+F4 → la porte
  de sortie (`exit.rs`). Les étapes connectées exigent un profil CONNECTÉ (sinon « SAUTÉ ») : un serveur de
  test à soi — p. ex. un Jellyfin jetable en conteneur (`jellyfin/jellyfin`, assistant par l'API
  `/Startup/*`), connexion par Quick Connect ou par l'écran de connexion. Jamais le compte de l'utilisateur.
- **Le profil** : `<travail>/profil` (`~/.cache/tentacle-test/x11-bench/<port>/`), ou `X11_PROFILE` ; le
  coffre en FICHIER (`TENTACLE_VAULT=file`) pour que la session tienne d'un lancement à l'autre — un profil
  connecté se recopie d'une session de banc à l'autre (sans son `tentacle-profile.lock`). Un profil de
  l'utilisateur est refusé.

## Pièges

- **KWin : la demande « Contrôle à distance »** — le Xwayland de KWin fait passer XTEST (xdotool) par le
  portail des entrées émulées, qui ouvre une demande d'autorisation dans la session virtuelle. Le `kwinrc`
  du banc pose `[Xwayland] XwaylandEisNoPrompt=true` (ce KWin est jetable).
- **KWin : `--no-global-shortcuts`** — Alt+F4 et les autres raccourcis du gestionnaire n'y existent pas :
  la sortie par le gestionnaire s'éprouve sous openbox ou xfwm4 (ou par le bouton × de la barre de titre).
- **xvfb : la glibc** — le binaire construit sur l'hôte se lance dans l'image parce qu'elle prend la
  Fedora de l'hôte (`--build-arg FEDORA=$(rpm -E %fedora)`, construite une fois par `x11.sh`). Une autre
  distribution (Ubuntu, Debian…) : c'est le paquet qu'il faut y éprouver (`packaging/linux/package.sh`).
- **xvfb : le rendu logiciel coûte** (llvmpipe, surtout à 3840 × 2160) : l'app y tourne en `nice -n 15`
  avec `LP_NUM_THREADS=2`.
- **xvfb : `Xft.dpi` se pose APRÈS le gestionnaire**, puis se relit (`xrdb -query`) : posé juste après
  le démarrage de Xvfb, il manquait parfois à l'arrivée (l'app restait à l'échelle 1).
- **Les coordonnées du canal sont en POINTS**, xdotool veut des pixels : `drive.click` multiplie par
  `state.window.scale`.
- **xvfb : réseau de l'hôte** — le canal de banc se joint sur `127.0.0.1` ; Xvfb n'écoute ni en TCP ni sur
  la socket abstraite (`-nolisten local`), seulement dans le `/tmp` du conteneur. `DISPLAY` = `:2x`.
- **Les coordonnées** se prennent par `{"op":"find"}` (repères du canal), jamais à l'œil : l'écran de
  connexion bouge pendant que les serveurs découverts arrivent (un clic « dans le champ » tombait dessous).
- **Touches mortes et Compose : un clavier `fr`** (`setxkbmap -layout fr -option compose:ralt`, posé par le
  parcours). Sur le clavier US de la session, xdotool ré-affecte une touche le temps d'un appui
  (`dead_circumflex`, `Multi_key`…) ; une app ralentie (rendu logiciel en 3840 × 2160) lit l'appui après la
  remise de la carte et la touche morte se perd (« fete », « 'e » : artefact du banc, 3/3 justes en `fr`).
- **Un coin de fenêtre** se prend dans un bord fin (openbox : 1 px) ; sinon 2 px au-delà du client (bord
  de 5 px de xfwm4, prise invisible de Breeze sous KWin, bords de 0 px).
- **Sans gestionnaire** (`none`) : ni plein écran (un état EWMH), ni barre de titre ; on sort par Ctrl+Q.
- **Un glisser de barre de titre** doit être progressif (petits pas espacés) : openbox ne prend un
  déplacement qu'au-delà de son seuil.
- **xclip dans la session KWin** : absent de l'hôte (Bazzite), il tourne dans l'image du banc, branché sur
  la SEULE socket du Xwayland du banc (`--timeout 60`). `xclip -i` garde la sélection : toujours `-loops`
  et `-quiet` (sans lui, xclip passe en arrière-plan en quittant son parent, et le conteneur `--rm` s'arrête
  avec). Sous KWin, le pont Xwayland ↔ Wayland LIT la sélection dès qu'elle change de main : deux demandes
  de plus à prévoir dans `-loops`.
- **L'échelle HiDPI sous X11** : GPUI lit `GPUI_X11_SCALE_FACTOR` (un nombre ou `randr`), puis `Xft.dpi`
  (`dpi / 96`), puis RandR, sinon 1 — jamais `GDK_SCALE` ni les XSettings. `x11.sh up xvfb … <dpi>` pose
  `Xft.dpi` par `xrdb`. Une valeur de `GPUI_X11_SCALE_FACTOR` qui n'est pas un nombre fait PANIQUER GPUI.
- **La vidéo** n'est pas de ce banc : sous X11 la surface vidéo est un autre chantier (`video/surface/`).
