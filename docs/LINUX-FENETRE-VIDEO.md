# Linux — la fenêtre vidéo, et ce qu'elle décide

> ⚠️ **29/11/2026 — le bureau est l'app GPUI (Rust) de `apps/desktop/`** ; la coquille CEF n'a jamais été livrée et
> est archivée (code seul, `~/Desktop/Archives bureau Tentacle/`). Ce carnet reste le RELEVÉ des coquilles d'avant ;
> le bureau d'aujourd'hui : `docs/BUREAU.md`.

> **Carnet de la coquille Electron** (bureau jusqu'à la 1.4x, retirée à la 1.50.0). Les
> faits sur Wayland, X.Org, le HDR et mpv restent mesurés ; la colle KWin, XWayland-auto
> et les fichiers `apps/desktop-electron/…` cités ici n'existent plus. La coquille CEF
> compose la vidéo dans SA fenêtre (sous-surface Wayland, API de rendu sous X11) :
> `apps/desktop-cef/docs/INTERFACES.md`, « Surface vidéo » et « Linux ».

Relevé de faisabilité mené AVANT d'écrire la coquille Electron pour Linux, le 25.08.2026.
Il tranche trois questions dont dépend toute l'architecture, et dont la documentation ne
donne pas la réponse. Chacune a été mesurée, pas supposée.

## Le problème, en une phrase

Sous Tauri, mpv dessinait DANS notre fenêtre (Render API dans un `GtkGLArea`, la webview
transparente composée par-dessus par GTK). Electron n'offre aucun équivalent : il faut donc
passer au montage de Windows et de macOS — **mpv ouvre sa propre fenêtre, on la cale sous la
nôtre, et la page cesse de peindre son fond**. Reste à savoir si Linux le supporte, et à
quel prix.

Deux vérités s'y opposent :

1. **X11 n'aura jamais de HDR.** X.Org l'a annoncé, il n'y a pas de protocole et il n'y en
   aura pas. Le HDR sous Linux passe par `wp-color-management-v1`, un protocole **Wayland**.
2. **Sur Wayland, un client ne place pas ses fenêtres.** Le protocole ne l'autorise pas.
   Une fenêtre vidéo ne peut donc être calée sur la nôtre qu'en **plein écran**, où la
   position ne se discute pas.

## Poste de mesure

Bazzite (Fedora 44), KDE Plasma 6.7.4 / KWin 6.7.4, session Wayland.
RTX 5090, pilote NVIDIA open 610.57.04. mpv 0.41.0 (`mpv-libs` de Fedora).
Écran DP-4 : 3840×2160 @ 240 Hz, **HDR activé**, pic 1015 nits (surchargé à 980),
`Wide Color Gamut: enabled`. Trois écrans, bureau global 9984×4096.
Electron 43.2.0, koffi 3.1.2.

Protocoles annoncés par KWin : `wp_color_manager_v1`, `wp_color_representation_manager_v1`,
`zwp_idle_inhibit_manager_v1`. Extensions Vulkan présentes : `VK_EXT_swapchain_colorspace`,
`VK_EXT_hdr_metadata`.

## Méthode

Un banc jetable : un processus Electron qui charge libmpv **par koffi dans son processus
principal** (pas de sous-processus mpv, pas d'addon compilé), ouvre une fenêtre transparente
plein écran portant deux carrés témoins pleins (vert, bleu), et prend lui-même une capture
de l'écran entier. Le comptage des pixels tranche sans avoir à regarder :

- du **rouge** (la vidéo mpv) → notre fenêtre est transparente ET mpv est dessous
- du **vert/bleu** → notre contenu est bien AU-DESSUS
- du **noir** partout → la transparence a échoué

Le carré témoin fait 240×240 points logiques ; à l'échelle 2 de l'écran et après réduction
d'un facteur 4 pour l'analyse, il doit peser 14 400 px. Mesuré : 14 572. La correspondance
est ce qui fait la preuve — un carré partiellement masqué se verrait au compte.

## Résultats

| Question | Verdict |
|---|---|
| libmpv chargée par koffi depuis le processus principal | **oui** — `mpv_initialize -> 0` |
| `setlocale(LC_NUMERIC, "C")` par koffi sur la libc | **oui**, indispensable (cf. plus bas) |
| Fenêtre Electron `transparent: true` sur Wayland | **oui** |
| Interface au-dessus de mpv plein écran, sur KWin Wayland | **oui, si remappée en dernier** — voir l'empilement multi-écrans |
| mpv `fullscreen=yes` + `focus-on=never` | **oui**, mpv ne prend jamais le focus |
| HDR réel transmis à l'écran | **oui** — détail ci-dessous |
| Electron sous XWayland (`--ozone-platform=x11`) sur CE poste | **non** — voir la réserve |
| libmpv de la distribution suffisante | **non** — pas de décodeur HEVC |

### Le HDR passe, et le rendu l'écrit

Fichier PQ / bt.2020, `vo=gpu-next`, `gpu-api=vulkan`, `gpu-context=waylandvk`,
`target-colorspace-hint=yes` :

```
[vo/gpu-next/wayland] Compositor supports setting mastering display primaries.
[vo/gpu-next/wayland] target: min_luma=0.005, max_luma=980, max_cll=980, max_fall=265
[vo/gpu-next/wayland] Setting preferred transfer to PQ for HDR output.
[vo/gpu-next] reconfig to 1920x1080 yuv420p10 bt.2020-ncl/bt.2020/bt.1886/limited
[vo/gpu-next/libplacebo] Picked surface configuration 7:
        VK_FORMAT_A2B10G10R10_UNORM_PACK32 + VK_COLOR_SPACE_HDR10_ST2084_EXT
```

Les 980 nits lus par mpv sont exactement ceux que `kscreen-doctor -o` déclare pour l'écran :
le compositeur et le rendu se parlent réellement.

⚠️ **Le témoin qui vaut, et celui qui ment.** Comme sur macOS, `video-params/gamma` décrit ce
que mpv **calcule** — il vaut `bt.1886` ici, pour un film qui sort en PQ. Le seul témoin qui
dit ce qui est POSÉ sur l'écran est **`video-target-params`** :

```
video-target-params/gamma     = pq
video-target-params/primaries = bt.2020
video-target-params/sig-peak  = 3.813229     (980 nits / 257 nits de référence)
current-vo                    = gpu-next
```

`sig-peak` est l'équivalent Linux du headroom EDR de macOS : c'est la plage réellement
accordée, pas la capacité de l'écran. C'est cette propriété que le panneau de diagnostic
doit afficher.

À noter, parce que ça surprend : le swapchain Vulkan reste en `SRGB_NONLINEAR` jusqu'au
`reconfig`, et bascule en `HDR10_ST2084` seulement quand la vraie vidéo arrive. C'est la
raison d'être de `force-window=no` — la même que sur macOS, où une couche Metal née en sRGB
ne se voit jamais accorder de headroom ensuite.

### Ce que la locale casse

`mpv_create` échoue si `LC_NUMERIC` n'est pas `C` : libmpv analyse ses nombres avec
`strtod`, et une locale française lit `0.5` comme `0`. Electron initialise GTK, qui pose la
locale de l'environnement. L'appel koffi sur `libc.so.6` est donc obligatoire **avant**
`mpv_create`, exactement comme le faisait `main.rs` sous Tauri.

### La libmpv de la distribution ne suffit pas

Sur un fichier HEVC, la `mpv-libs` de Fedora 44 rend :

```
[vd] (no decoders)
[vd] Failed to initialize a decoder for codec 'hevc'.
```

Le paquet est bâti contre un FFmpeg amputé des codecs brevetés. Un client Jellyfin sans HEVC
ne lit pas la moitié d'une médiathèque. **C'est la justification, mesurée, de la décision de
livrer notre propre libmpv** — LGPL, comme sur macOS — plutôt que de dépendre du système.

### L'empilement multi-écrans : deux gestes, chacun mesuré seul (27.08.2026)

Sur un poste à trois écrans, deux questions distinctes décident de ce que voit
l'utilisateur : **sur quel écran** la fenêtre de mpv naît-elle, et **qui est
devant** quand les deux fenêtres partagent le même écran. Les mesures
précédentes mélangeaient les remèdes ; celles-ci isolent chaque geste, avec un
comptage **par écran** (`zones.mjs`) — le comptage global comptait le bureau
(un navigateur ouvert sur le Samsung pèse 0,5 % de rouge) et surtout ne
distinguait pas deux écrans de même définition.

Disposition : DP-3 Dell 1440p portrait en (0,0) ; DP-4 ASUS 4K à l'échelle 2
(celui qui porte la fenêtre Electron) ; DP-2 Samsung 1080p à l'échelle 1.
Clip `rouge.mp4`, repères HTML vert/bleu de 240×240 points dans notre fenêtre.

| Variante (montage identique, gestes isolés) | mpv finit sur | rouge/vert/bleu sur l'ASUS | Verdict |
|---|---|---|---|
| témoin — visée par bounds d'`attach()` | **Dell** (letterbox 31,6 % du Dell) | 0 / 2,8 / 2,8 % | mauvais écran |
| re-visée tardive (après `file-loaded`) | **Dell**, identique au témoin | 0 / 2,8 / 2,8 % | **sans aucun effet** |
| visée MESURÉE avant `loadfile` | **ASUS** | **100** / 0 / 0 % | bon écran, mais mpv DEVANT |
| re-mappage seul (hide/show/plein écran/focus) | **Dell** | 0 / 2,8 / 2,8 % | inutile sans cible |
| **visée avant `loadfile` + re-mappage après `file-loaded`** | **ASUS** | **94,4 / 2,8 / 2,8 %** | complet **sur bureau au repos** — voir la suite |

94,4 + 2,8 + 2,8 = 100,0 : l'écran se partage exactement entre la vidéo, vue
au travers de notre fenêtre transparente, et les deux repères posés dessus.

**Deux illusions dissipées au passage.**

1. Les « 20,29 % » du relevé précédent valaient « un écran 3840×2160 entier » —
   or l'ASUS et le Samsung pèsent **la même aire** dans la capture. Les runs
   « gagnants » d'alors avaient mpv plein écran sur le *Samsung*, où la visée
   par bounds (tributaire du curseur au lancement) l'avait envoyé **à la
   naissance**. La « re-visée qui fait rejoindre mpv » n'a jamais existé :
   rejouée seule, elle ne déplace rien. `fs-screen-name` n'est lu qu'à
   l'ENTRÉE en plein écran de mpv — après, c'est trop tard.
2. Les « 7,30 % » du témoin étaient la vidéo plein écran **letterboxée sur le
   Dell portrait** : 1152×648 points sur 1152×2048, soit 31,6 % de cet
   écran-là — et non « un peu de vidéo » sur le bon.

**Ce que ce relevé fixe.** `fs-screen-name` doit être écrit **avant le premier
`loadfile`**, avec l'écran identifié par le trio
`innerWidth`/`innerHeight`/`devicePixelRatio` mesuré par la page une fois la
fenêtre mappée en plein écran — 202-203 ms de stabilisation mesurés, sur les
trois runs. La visée par `getBounds()` est fausse par construction sur Wayland
et disparaît.

#### La suite, le même jour : le re-mappage meurt dès que l'utilisateur vit

Rejoué dans l'application réelle pendant que l'utilisateur se servait de la
machine, le re-mappage a produit l'inverse du banc, et le relevé de l'ordre
d'empilement de KWin (script D-Bus `Scripting`, couches lues sur pièce) dit
pourquoi :

```
tentacle-tv | sortie=DP-2 | pleinEcran=false | couche=2   notre fenêtre : Samsung, FENÊTRÉE
mpv         | sortie=DP-4 | pleinEcran=true  | couche=5   seul sur l'ASUS, couche « plein écran actif »
```

Le `hide()` DONNE l'activation à mpv (la fenêtre active disparue, KWin active
la suivante — `focus-on=never` n'empêche que mpv de la *demander*) ; le
`show()` replace la fenêtre sur l'écran où l'utilisateur s'active ; le
`focus()` est refusé (anti-vol de focus). Le banc, lui, tournait sur un bureau
au repos : focus accordé, replacement au même endroit. Deux remèdes de plus,
mesurés morts dans la foulée :

| Remède | Relevé | Verdict |
|---|---|---|
| `setAlwaysOnTop(true)` (couches) | Electron répond `true`, la fenêtre reste **couche 2** | inerte sur Wayland |
| `app.focus({steal:true})` après `file-loaded` | mpv reste couche 5, repères 0 % | refusé sans geste utilisateur frais |
| **activer notre fenêtre** (script KWin, l'équivalent d'un clic) | **mpv retombe couche 2, nous couche 5 — 94,4 / 2,8 / 2,8 %** | **c'est l'activation qui décide, à elle seule** |

**La règle, mesurée : la fenêtre plein écran ACTIVE est promue (couche 5),
l'autre retombe (couche 2).** Aucun geste de fenêtre ne contourne ça — et il
n'y a rien à contourner : il suffit d'être la fenêtre active. D'où le montage
retenu : (1) visée mesurée avant `loadfile` ; (2) une demande de focus 300 ms
après `file-loaded` — la fenêtre de mpv doit être née, sinon elle arrive après
nous et reprend le dessus. Portée par le jeton du clic « lecture », la demande
est honorée ; lancée sans geste utilisateur (reprise automatique), elle peut
être refusée et l'interface reste derrière **jusqu'à la première activation
venue** — clic, alt-tab — qui remet tout en ordre. Le « oui » de la ligne
« interface au-dessus » du tableau des résultats vaut à cette condition-là.

## X11, validé — dans un serveur X imbriqué

La première tentative avait échoué et la conclusion était prématurée : voir la
réserve plus bas. Un serveur X **imbriqué** (`Xephyr :5`) avec `openbox` et
`picom` donne un vrai environnement X11 depuis une session Wayland, et le
montage y a été éprouvé de bout en bout — vraie fenêtre Electron, vraie fenêtre
mpv, vrai fichier vidéo.

| Mesure | Résultat |
|---|---|
| Fenêtre de mpv trouvée par `_NET_CLIENT_LIST` | `WM_CLASS = "mpvk", "mpv"`, même PID que nous |
| Numéro de notre fenêtre (`getNativeWindowHandle`) | 4 octets, XID réel — `1` sur Wayland, donc inutilisable |
| Calage sur la zone client | au pixel : 900×532+120+118 |
| Suivi d'un déplacement + redimensionnement | 1000×572+300+228, vidéo suivie |
| Vidéo visible sous le repère HTML | 36,2 % de l'écran pour une fenêtre qui en occupe 39,7 % — l'écart EST le repère |

⚠️ **Un compositeur est nécessaire, et c'est la découverte qui compte.** Mêmes
fenêtres, même film, seul le compositeur change :

```
openbox seul      vidéo visible sur  0,0 % de l'écran, noir sur 92,7 %
openbox + picom   vidéo visible sur 92,7 % de l'écran, noir sur  0,0 %
```

Sans composition, X11 ne mélange pas le canal alpha : notre fenêtre transparente
peint du noir opaque et masque la vidéo. Tous les bureaux modernes composent
(KWin, Mutter, Xfwm, Cinnamon) ; un gestionnaire de fenêtres nu, non.

## ⚠️ Le backend X11 de mpv est GPL — et sans lui, aucune image

Découvert en compilant la chaîne. `meson` refuse net :

```
ERROR: Feature x11 cannot be enabled: the build is not GPL!
```

Le code X11 de mpv vient de MPlayer et n'est pas relicenciable. **Une libmpv
LGPL n'a donc AUCUNE sortie vidéo sous X11.** Sur macOS la question ne se posait
pas — il n'y a pas de X11 — mais ici, livrer une chaîne LGPL reviendrait à
n'afficher strictement rien pour tous les utilisateurs restés sur X11.

mpv est donc bâti en **GPL** pour Linux, FFmpeg restant en LGPL (ni x264 ni
x265 : ce sont des encodeurs). Le prix est nul du côté de la distribution —
Linux n'a pas de store à satisfaire, MIT et GPL sont compatibles, la recette
est publiée dans le dépôt et les sources de mpv et FFmpeg sont publiques. La
contrainte qui a fait retirer VLC de l'App Store ne concerne qu'Apple.

## La réserve initiale : XWayland, sur ce poste

Sous `--ozone-platform=x11`, le processus GPU de Chromium meurt en boucle :

```
MESA-LOADER: failed to open dri: /usr/lib64/gbm/dri_gbm.so: Permission non accordée
GPU process exited unexpectedly: exit_code=139
```

Testé et écarté : la transparence (le plantage a lieu aussi en fenêtre opaque), la
coexistence avec mpv (il a lieu aussi sans mpv), et le bac à sable GPU
(`--disable-gpu-sandbox` n'y change rien). En rendu logiciel le processus ne meurt plus,
mais la fenêtre ne s'affiche toujours pas.

Le défaut est donc **propre à ce poste** — Bazzite est immuable et sous SELinux, et le refus
porte sur un objet de Mesa — et il concerne XWayland, pas une vraie session X11. Il ne dit
rien de la validité du montage sur X11.

**Conséquence sur le plan** : le chemin X11 s'écrit quand même (beaucoup d'utilisateurs y
sont), sur le modèle exact de `video/win32.ts`, mais **Wayland devient le chemin principal
et le mieux éprouvé**. La validation X11 se fera sur une vraie session X11, en machine
virtuelle ou sur un autre poste, avant la livraison.

## Ce que ce relevé fixe pour la suite

1. Montage retenu : **fenêtre mpv sous une fenêtre Electron transparente**. Pas de Render
   API, pas de surimpression dessinée dans mpv.
2. Sur Wayland : les deux fenêtres en plein écran, `focus-on=never`, aucun calage manuel.
3. Sur X11 : calage et empilement par libX11, à l'image de `win32.ts`.
4. Témoin HDR : `video-target-params/gamma` et `sig-peak`, jamais `video-params`.
5. `setlocale(LC_NUMERIC, "C")` avant `mpv_create`, sans exception.
6. libmpv livrée avec l'application, mpv bâti en **GPL** (X11), FFmpeg en LGPL.
7. Sous X11, un compositeur est requis — à dire dans la documentation, pas à
   supposer.

## Reproduire

Le banc n'est pas versionné (il est jetable, et il dépend d'un écran HDR réel). Pour le
refaire : un `package.json` Electron minimal, `koffi.load("libmpv.so.2")`, les options
ci-dessus, une page transparente à carrés témoins, `spectacle -f -b -n -o` pour la capture,
et `ffmpeg -vf scale=iw/4:ih/4:flags=neighbor -f rawvideo -pix_fmt rgb24` pour compter les
pixels sans rien interpréter.

## Le verdict HDR réel — TRANSMIS (28.08.2026)

Conditions : même poste, KDE 6.7.4 Wayland, HDR **activé** dans KDE sur l'ASUS
XG27UCDMG (DP-4, 3840x2160@240) — pic 1015 nits plafonné à 980, blanc SDR 260 nits,
Wide Color Gamut actif (`kscreen-doctor -o`). Les deux autres écrans sont SDR.

### Le barrage sur la route : FFmpeg sans TLS

Premier essai sur un film de la médiathèque (réseau, https) : `start-file` →
`end-file (raison 4)`, deux fois, puis bascule de secours. Sonde sur la libmpv
livrée : `https` → « No protocol handler found … disabled at compile-time »,
`MPV_ERROR_LOADING_FAILED (-13)` ; `http` → réponse HTTP du serveur (le réseau
existe, seul TLS manque). **Le seul test réel d'avant était un fichier local.**
Correctif : `--enable-gnutls`, en DYNAMIQUE sur la gnutls du système — SONAME
`libgnutls.so.30` identique sur toutes les distributions (libssl diverge), et le
magasin de certificats reste celui de la distribution. Vérifié : audit NEEDED
propre, 0 symbole `av_` exporté, https ouvert contre le serveur Jellyfin réel.
Découvert au passage : le lecteur web de secours ne peut PAS lire un média
réseau depuis la coquille — `PlaybackInfo`/`ActiveEncodings` bloqués par CORS
depuis l'origine `tentacle://app` (fiche dédiée créée).

### La mesure, dans l'application réelle

Film HDR 4K (HEVC main10, PQ) de la médiathèque, lecture directe réseau :

```
[video] mpv visera DP-4 (ASUSTek COMPUTER INC XG27UCDMG)
[video] mpv → file-loaded
[hdr] contenu pq → sortie pq/bt.2020 · pic 3.81×
```

Panneau F9 (capture `~/.cache/tentacle-bench-linux/capture-panneau2.png`) :
« HDR : RÉEL — pq / bt.2020, pic 3.813229, couche en plage étendue », flux
RÉSEAU 5,6 Mo/s en lecture directe, décodage matériel Vulkan, 23.976 → écran
240 Hz, 0 image perdue, première image en 1,06 s. Le pic se lit à sa source :
`sig-peak = 3.813 ≈ 980 nits (plafond KDE) / 260 nits (blanc SDR KDE)`.

### La contre-mesure — le piège vérifié en vrai

Sur l'écran laissé en HDR, un clip SDR sort LUI AUSSI en PQ (banc
`hdr-couple.py`, options exactes de l'app) : `rouge.mp4` (bt.1886/bt.709) →
sortie `pq/bt.2020 · sig-peak 3.813`. Le verdict qui ne lit que la sortie
mentirait ; celui du COUPLE dit « SDR converti » et ne porte aucun verdict
(`transmissionHdr() = null`). `hdrpq.mp4` → `pq → pq/bt.2020` : transmis.

### Leçon d'empilement au passage

Une lecture SANS geste (reprise automatique) laisse l'overlay derrière la
fenêtre mpv — connu — et tout ce que la page affiche alors se joue hors de
toute vue : l'avis « première fois » du plein écran s'y est consommé invisible.
D'où la garde `document.hasFocus()` sur cet avis. L'activation par script KWin
(`activate-tentacle.js`, classe `tentacle-tv`) repasse l'overlay devant — la
règle des couches (« la fenêtre plein écran ACTIVE est promue ») rejouée en
sens inverse, pile à l'appui.

## Le fenêtré Wayland — la colle KWin (28.08.2026, nuit)

La consigne utilisateur a rouvert l'arbitrage : « la lecture doit suivre la
fenêtre, comme sur Windows — au pire on sacrifie le HDR en fenêtré ». Un client
Wayland ne place pas ses fenêtres, mais le COMPOSITEUR fait ce qu'il veut, et
KWin expose une API de script publique (`org.kde.KWin /Scripting`, D-Bus).

### Le moteur JS de KWin ne sait PAS écrire la géométrie — le déclaratif, si

Mesuré pas à pas sur KWin 6.7.4, contre-lecture indépendante à chaque essai :

| Écriture de `frameGeometry` depuis un script JS (D-Bus) | Résultat |
|---|---|
| objet nu `{x,y,width,height}` | ignorée EN SILENCE |
| `Qt.rect(...)` | `ReferenceError: Qt is not defined` |
| copie mutée puis réassignée | la copie est IMMUABLE (`g.x` ne change pas) |
| assignation même-type (`b.frameGeometry = h.frameGeometry`) | ignorée en silence |
| chaîne | `Cannot assign QString to KWin::RectF` — le type maison, inconstructible |

Le moteur DÉCLARATIF (QML, `loadDeclarativeScript`) : `Workspace` (majuscule,
wrapper différent — `windows` est une propriété, pas `windowList()`),
`Qt.rect` converti, écriture EFFECTIVE (fenêtre déplacée, contre-lue), et
`Workspace.raiseWindow` présent. Deux pièges mesurés : l'écriture ASYNCHRONE
(la relire aussitôt rend l'ancienne valeur) et la réponse gdbus typée
(`(int32 7,)` → le DERNIER nombre fait foi). Le troisième — le chargement du
fichier QML lui-même — a demandé une nuit de plus : voir « Le dossier neuf ».

### La colle, mesurée au banc puis dans l'application

Le gabarit (`linux/kwinGlue.ts`) apparie par PID (libmpv vit dans notre
processus : les deux fenêtres portent le même), copie la géométrie de l'hôte
vers mpv sur `frameGeometryChanged`, tient la paire par
`raiseWindow(video)` + `raiseWindow(hote)` sans toucher au focus, rend
l'activation à l'hôte quand le compositeur active la fenêtre mpv naissante, et
habille mpv (`noBorder`, `skipTaskbar`, `skipSwitcher`). Côté mpv, la saveur
collée pose `fullscreen=no` (jamais promue couche 5) et `keepaspect-window=no`
(mesuré au banc : sinon mpv rogne sa fenêtre au ratio du clip).

Dans l'app réelle (film 4K HEVC PQ, réseau, lecture directe) :
- lecture lancée FENÊTRÉE : mpv collé exactement (1152x828), ordre
  `mpv < tentacle-tv`, hôte actif ;
- déplacement/redimensionnement : suivi au pixel (1250,620 1200x700) ;
- plein écran (hôte) : les deux à 1920x1080, hôte couche 5, mpv juste
  dessous ; SORTIE : retour exact à l'état d'avant ;
- **HDR fenêtré : `contenu pq → sortie pq/bt.2020 · pic 3.81×` DANS une
  fenêtre de 1200x700** — KWin sert le PQ aux surfaces fenêtrées, rien n'est
  sacrifié. Captures : `app-colle-{1,2,3}.png`.

### Le panneau du bureau passait DEVANT la vidéo (15.09)

Symptôme rapporté : film en plein écran sur l'écran 1, la souris revient de
l'écran 2, et la barre des tâches s'affiche par-dessus l'image. Le relevé de la
pile KWin (même script D-Bus que plus haut) montre pourquoi — les panneaux
Plasma (`dock=true`) coiffent TOUTES les fenêtres ordinaires :

```
   8 cls=mpv          dock=false           la vidéo, couche normale
   9 cls=tentacle-tv  dock=false           notre fenêtre, juste au-dessus
  13 cls=plasmashell  dock=true            les trois panneaux, au-dessus des deux
```

En plein écran, seul l'hôte ACTIF est promu au-dessus du panneau : mpv reste
dessous, le panneau s'intercale entre les deux, et notre fenêtre étant
TRANSPARENTE, il se voit à travers elle. Rien n'est « passé devant la vidéo » —
il n'a jamais été derrière.

Remède mesuré sur KWin 6.7.5, deux fenêtres témoins (`konsole`), une par rôle :

| État | Pile relevée (de bas en haut) |
|---|---|
| hôte plein écran ACTIF, vidéo `keepAbove` | panneaux 13-15 · **vidéo 16** · **hôte 17** |
| hôte plein écran INACTIF, vidéo `keepAbove` | **hôte 12** · panneaux 14-16 · **vidéo 17** |
| hôte fenêtré, `keepAbove` retiré | vidéo · hôte · panneaux 15-17 |

La première ligne est le correctif : `keepAbove` monte la fenêtre mpv d'une
couche — au-dessus du panneau, sous l'hôte plein écran actif. **La deuxième
dit pourquoi la condition d'activation n'est pas décorative** : un hôte plein
écran qui perd le focus retombe en couche normale, et une vidéo laissée
`keepAbove` recouvrirait alors l'interface et tout le reste du bureau. D'où
`video.keepAbove = hote.fullScreen && hote.active`, rejoué sur
`activeChanged` et `fullScreenChanged`, et rendu à la destruction de
l'instance QML (décrochée en pleine lecture, la fenêtre mpv survit quelques
instants au démontage du lecteur).

Non traité, faute de banc : **X11**, où la fenêtre mpv est calée par nous et
subit la même règle de couches. Le montage X11 est celui du repli, sans HDR.

### Le dossier neuf, ou pourquoi la colle mourait au 2e lancement (28.08, soir)

Symptôme rapporté : « parfois quand je lance un média, la fenêtre mpv n'est plus
rattachée ; quand je redémarre le PC c'est bon ». Le journal du compositeur, lui,
est sans ambiguïté :

    Component failed to load: QList(file:///tmp/tentacle-colle/colle-19277-…qml:
                                    File name case mismatch)

Le fichier existe pourtant, avec ce nom exact, lisible par KWin (même
propriétaire, `user_tmp_t`, KWin `unconfined_t`, aucun AVC dans le journal
d'audit). Ce n'est ni les droits, ni un `/tmp` privé, ni une histoire de casse.
**Le moteur QML de KWin ne voit pas un fichier apparu dans un dossier qu'il a
déjà servi.** Relevé sur une journée entière :

| Ce qui est demandé | Résultat |
|---|---|
| 1re pose après un démarrage de KWin | chargée — `[tentacle-colle] posée, hote=true` |
| 9 poses suivantes, MÊME chemin (même pid) | chargées |
| tout NOUVEAU nom dans le MÊME dossier | `File name case mismatch` |
| le même QML dans un dossier NEUF | chargé |
| un second dossier neuf, d'affilée | chargé |

D'où le montage actuel : **un dossier neuf par pose**,
`tentacle-colle-<pid>-<n>/glue.qml`. Le redémarrage du poste « réparait » parce
qu'il relançait KWin ; le deuxième lancement de l'application échouait toujours.

Deux corollaires du même banc :

- **les types QML sont qualifiés** (`Qml.QtObject`, `Qml.Timer`, `Kwin.Workspace`)
  — un type nu se résout d'abord contre le dossier du fichier, ce qui avait déjà
  tué la colle une première fois (un fichier parasite de `/tmp` à la place de
  `Timer`). L'objet attaché `Component` doit être qualifié LUI AUSSI, sinon
  « Non-existent attached object » emporte le composant entier ;
- **un script chargé survit au processus qui l'a posé.** Deux fantômes traînaient
  sur `/Scripting` sans aucune instance de l'application. La colle porte donc un
  nom, `tentacle-colle-<pid>` : KWin refuse (`-1`) un nom déjà chargé, on décroche
  donc avant chaque pose, au départ de l'application, et au lancement suivant pour
  les pids qui ne répondent plus (`linux/glueCleanup.ts`).

Enfin, l'échec était MUET : `loadDeclarativeScript` rend un numéro et `run`
réussit même quand le composant n'a jamais été construit. On ne peut donc pas
croire la pose sur parole — 300 ms après `video-reconfig` (et non `file-loaded`,
où la sortie vidéo n'existe pas encore : voir « Le démarrage, mesuré »), la taille de la fenêtre
mpv (`osd-dimensions`) est comparée à celle de l'hôte ; si elle ne suit pas, la
colle est reposée une fois, et le journal porte les deux tailles
(`linux/glueCheck.ts`).

### La réduction s'annulait, et Alt+Tab montrait une fenêtre vide (23.09.2026)

Deux symptômes rapportés ensemble, sous KDE Wayland : « quand je réduis la
fenêtre avec mpv démarré, la fenêtre mpv ne suit pas et tout bugue », et « dans
Alt+Tab je vois l'application mais pas la vidéo ». Diagnostiqués dans les
sources de KWin 6.7 (branche `Plasma/6.7`), faute de pouvoir rejouer au banc.

**La réduction.** `Window::setMinimized` passe `m_minimized` à vrai, puis
`XdgToplevelWindow::doMinimize()` appelle `activateNextWindow` : le focus va à
la fenêtre suivante de la chaîne — mpv, juste dessous. La colle, voyant mpv
actif, rendait l'activation à l'hôte… et `Workspace::activateWindow` dé-réduit
ce qu'il active (`activation.cpp` : `if (window->isMinimized())
window->setMinimized(false)`). La réduction s'annulait dans son propre élan ;
`minimizedChanged` partait avec un hôte déjà restauré, mpv ne se réduisait
jamais. Remède : `reprendreActivation` ne touche JAMAIS à un hôte réduit — elle
réduit la vidéo un tour de boucle plus tard (`Qml.Timer` à 0 ms, hors de la pile
d'activation de KWin). L'ordre de KWin rend la ré-entrance sûre :
`Workspace::setActiveWindow` pose `m_activeWindow` AVANT d'émettre
`activeChanged`.

**Alt+Tab.** `WindowThumbnailItem` ne rend que le `windowItem()` de la fenêtre
désignée : la vignette de l'hôte est l'interface, transparente là où la vidéo se
trouve. Pendant la lecture, la colle échange donc `skipSwitcher` — la fenêtre
mpv représente l'application, sa vignette montre l'image, et la choisir rend la
main à l'hôte. Pour qu'elle y porte notre identité :

| Quoi | Comment | Source |
|---|---|---|
| titre | option `title` = titre de notre fenêtre (`$` doublé : mpv développe `${…}`) | `update_window_title` |
| icône | app-id = CHEMIN ABSOLU d'un `.desktop` écrit dans `userData/video-window/`, `Icon=` absolu | `Window::findDesktopFile`, `QIcon::fromTheme` |
| reconnaissance | la colle reçoit cet app-id comme classe de la vidéo ; « mpv » reste accepté | `kwinGlueTemplate.ts` |

Garée (3 s entre deux épisodes), la fenêtre mpv montre du noir : son titre est
vidé AVANT `stop` — l'idle avec `force-window` le pousse à la fenêtre
(`handle_force_window` → `update_window_title(…, true)`) — et un titre vide rend
la place à l'hôte. Il est rétabli à la reprise, avant le `loadfile`.

Au passage, la vidéo suit aussi les bureaux virtuels, les activités, et le
« toujours au-dessus / en dessous » de l'hôte : sans quoi une fenêtre
s'intercalait entre les deux, visible par la transparence.

**X11** (repli) : la surface n'écoutait pas `minimize` non plus. Elle réduit et
rend la fenêtre mpv par le gestionnaire (`XIconifyWindow`, `XMapWindow`), et
reprend le focus quand `_NET_ACTIVE_WINDOW` désigne mpv (Alt+Tab l'y propose,
elle passait devant l'interface) — jamais quand l'hôte est réduit. L'entrée
« mpv » reste visible dans Alt+Tab sous X11 : la retirer demanderait un message
client EWMH (`_NET_WM_STATE`), non écrit faute de banc.

À vérifier sur le poste : réduire / restaurer en lecture (fenêtré et plein
écran), Alt+Tab pendant la lecture et pendant les 3 s de parking, déplacer la
fenêtre sur un autre bureau virtuel.

### La frontière, assumée

La colle demande l'API de script de KWin : **KDE Plasma seulement**. Ailleurs
sous Wayland (GNOME, wlroots), `surfaceWayland.ts` — plein écran forcé —
reste le montage, avec l'avis pédagogique. X11 inchangé. La détection
(`detecterFenetrage`, un ping D-Bus avant la fenêtre) choisit seule.

## Le démarrage, mesuré (17.09.2026)

Symptôme rapporté : « l'initialisation mpv est très longue, même pour un
épisode léger en réseau local » — là où Windows et macOS sont instantanés.
Banc : l'application de développement sur l'hôte (KWin 6.7.5 Wayland,
RTX 5090, pilote 615.71), `TENTACLE_AUTOWATCH` sur Rick et Morty S1E1 (HEVC
1080p 10 bits, 3,5 Mb/s, MKV, lecture directe HTTPS par le nom public),
`TENTACLE_HEARTBEAT_MS=50`, journal verbeux de mpv (`tentacle_mpv_log`),
journal de KWin. La ligne `[mpv] démarrage` (`video/startupClock.ts`) est
celle qu'on lit — dans tous les builds.

### Avant

| Phase | 1er film | Épisode suivant |
|---|---|---|
| arrêt du précédent (dix tours de 50 ms avant `quit`) | — | ~500 ms, gels de 216 et 81 ms |
| init + attache | 8 + 19 ms | 5 + 30 ms |
| `loadfile` envoyé à | +108 ms | +105 ms |
| ouverture (`loadfile` → `file-loaded`) | 1 043 ms | 962 ms |
| sortie vidéo → première image | 60 + ~200 ms | 117 + ~100 ms |
| **première image après `loadfile`** | **1 195 ms** | **1 080 ms** |

Le journal verbeux dit où passe la seconde d'« ouverture » — ce n'est PAS le
réseau :

    tcp + TLS + en-têtes HTTP                  106 ms
    en-têtes MKV + pochette (3,2 Mo)            44 ms
    énumération des extensions Vulkan          134 ms  (slow!) — 12 couches implicites
    vkCreateDevice (NVIDIA)                    569 ms  (slow!)
    chargement du décodeur cuda (nvdec)         62 ms
    reconfig + première image                 ~100 ms

`file-loaded` n'est émis qu'après l'init des chaînes vidéo et audio : trois
quarts de seconde de création de périphérique Vulkan par INSTANCE, donc par
épisode — Windows (D3D11) et macOS (MoltenVK) créent le leur en quelques
dizaines de millisecondes. C'est LA différence Linux. Et le journal KWin, sur
sept jours : la colle posée DEUX fois à chaque lecture (verdict « libre » sur
`attendu 1440x1000 ×1.25` pour une fenêtre `2304x1656` qui suivait — l'échelle
lue était celle d'un autre écran), et 2 827 `TypeError` de gestionnaires
morts, un par pose décrochée et par évènement de fenêtre.

Écartés par la mesure : `gdbus` (1-2 ms l'appel, quatre par pose), fontconfig
(`fc-match` 5-14 ms), le cache de pilote NVIDIA (présent, 468 Mo).

### Après

| Phase | 1er film | Épisode suivant (instance reprise) | Film HDR 4K repris |
|---|---|---|---|
| arrêt du précédent | — | 0 ms | 0 ms |
| relance de la page | — | 76-107 ms | 91 ms |
| init + attache | 4 + 18 ms | 0 | 0 |
| `loadfile` envoyé à | +26 ms | +80 ms | +94 ms |
| ouverture | 757 ms | 143 ms | 306 ms |
| sortie vidéo | 121 ms | 39 ms | 41 ms |
| **première image depuis `mpv_destroy`** | (+1 025 ms depuis `mpv_init`) | **262 ms** | **543 ms** |

Journal verbeux de la reprise : `Opening done` +136 ms, `Using hardware
decoding (nvdec)` +160, `VO: [gpu-next]` +169, `playback restart complete`
+179 — et aucune ligne `Spent … creating vulkan device`. `[hdr] contenu pq →
sortie pq/bt.2020 · pic 3.81×` sur le film HDR chargé dans une sortie vidéo
née en SDR : le compositeur suit la reconfiguration, le HDR ne dépend pas de
la naissance de la fenêtre. Journal KWin : UNE pose par lancement,
`colle vérifiée — mpv 2304x1656 · attendu 2304x1600 (hôte 1152x800 ×2)`, zéro
`TypeError`. Aucun `[battement]` sur le chemin de lecture ; un seul, 107 ms, à
l'expiration du parking au retour à la bibliothèque — `mpv_destroy` du dernier
client attend la fin du cœur, invisible là.

### Ce qui a changé, et ce qui reste

- `mpvProperties.ts` : Linux lit et écrit par la file, comme macOS — c'étaient
  les gels de 216, 84 et 81 ms, pris au moment où le cœur monte sa chaîne vidéo.
- `mpvShutdown.ts` : `quit` dès l'évènement `idle` (vérifié dans
  `player/playloop.c` de mpv 0.41 : `uninit_video_out` précède
  `MPV_EVENT_IDLE`) ; déjà à l'idle, `force-window=no` puis `quit`
  (`player/command.c` rejoue `handle_force_window` au changement de l'option).
- `mpvPark.ts` / `ipc/videoLifecycle.ts` : mpv gardé au chaud trois secondes
  après `mpv_destroy` (`force-window=yes` puis `stop`), repris par un `mpv_init`
  aux mêmes options — montage collé seulement, la seule fenêtre garée garantie
  sous la nôtre.
- `liveGlue.ts` / `kwinGlue.ts` / `waylandGlueSurface.ts` : une pose par
  processus, `lacher()` à la destruction, contre-lecture sur `video-reconfig`
  + 300 ms à l'échelle de la page, doute confirmé avant toute repose.
- `mpvShaderCache.ts` : le cache de nuanceurs, mort sous libmpv (`config=no`
  → `mp_get_platform_path` rend NULL pour « cache »), rallumé sous le dossier
  de données.
- `useDesktopPlayer.ts` : les réglages d'ouverture d'un trait — `loadfile` à
  +26 ms au lieu de +108.

Reste, pour le PREMIER film d'un lancement : les ~700 ms de Vulkan (énumération
+ `vkCreateDevice`). Une piste : préchauffer l'instance à l'ouverture de la
page de lecture, en recouvrant le `PlaybackInfo`. Non fait — un VkDevice tenu à
vide garde un GPU dédié éveillé sur un portable Optimus, et la mesure ne
l'exigeait pas. Autre reste, préexistant : l'application de développement sort
en SIGSEGV à la fermeture par `window.close()`, avant comme après ce chantier,
une fois le ménage de la colle fait.

## Le démarrage, deuxième passe — préchauffer (29.09.2026)

Symptôme rapporté : « le premier titre est toujours lent ; si je reviens sur le
même titre c'est rapide, mais un AUTRE titre est lent » — alors que Windows est
instantané. Le parking de la première passe ne couvrait que trois secondes après
une lecture : le retour à la bibliothèque les dépasse, et la première lecture
d'un lancement n'avait rien à reprendre. Chaque titre neuf repayait donc la
naissance de la sortie vidéo.

### Trois bancs, rien sur la session de l'utilisateur

Mesuré pendant que l'utilisateur regardait une série sur la même machine : rien
ne s'affiche sur sa session, rien ne sort sur ses haut-parleurs, rien ne touche
son compte.

1. **libplacebo seule** (`plbench.c`) : la `libplacebo.so.351` du dépôt appelée
   EXACTEMENT comme mpv 0.41 (`mppl_create_vulkan` : files, extensions, chaîne de
   fonctionnalités), sans fenêtre — instance et périphérique chronométrés, dix-huit
   créations.
2. **libmpv seule** (`mpvbench.c`) : la `libmpv.so.2` du dépôt, les options de
   l'app (Linux, montage collé), `ao=null`, dans un **KWin VIRTUEL** —
   `kwin_wayland --virtual` sous `dbus-run-session`, dossiers XDG à lui, clavier
   virtuel coupé dans son `kwinrc` (sinon il réveille des portails qui, eux, se
   connectent à `wayland-0`). Le Vulkan de la RTX 5090 y présente normalement
   (`vkcube`, 60 i/s). Flux Jellyfin en lecture directe (clé admin, `Static=true`,
   rien dans l'historique).
3. **L'application de dev** dans ce même KWin virtuel (`XDG_DATA_HOME`/`CONFIG`/
   `CACHE` à elle, `PULSE_SERVER` inexistant + ALSA `null`), connectée au compte
   de TEST par un backend jetable (données sans plugins, jeton d'appareil signé),
   pilotée par CDP : soit les gestes du lecteur par le pont (`mpv_init`,
   `loadfile`, `mpv_destroy`), soit la vraie page `/watch/<id>`. Captures du
   KWin virtuel par `spectacle -b -n -f` lancé DANS la session imbriquée.

⚠️ Jellyfin 12.1 refuse désormais l'en-tête `X-Emby-Token` (401) :
`Authorization: MediaBrowser Token="…"`. Le paramètre `api_key` des URL de flux
passe toujours.

### Où va la seconde — libplacebo seule

| Demande | `vkCreateDevice` | destruction |
|---|---|---|
| celle de mpv (files graphique + calcul + transfert + décodage vidéo) | 545-597 ms | 150 ms |
| sans la file de décodage vidéo | 550 ms | 145 ms |
| sans extensions ni fonctionnalités optionnelles | 553 ms | 150 ms |
| sans la file de **transfert** asynchrone | 544-560 ms | 149 ms |
| sans la file de **calcul** asynchrone | 390-406 ms | 108 ms |
| une seule file, rien d'optionnel | 347-366 ms | 94 ms |

Le pilote NVIDIA (615.71) paie ~350 ms par périphérique, quoi qu'on lui demande,
et à CHAQUE création — une instance ou un périphérique gardés vivants à côté
n'y changent rien (l'instance, elle, passe de 45 à 15 ms : les ICD restent
chargés). La file de calcul coûte ~160 ms à elle seule : le manuel de mpv dit
de `--vulkan-async-compute` « Nvidia users may want to disable it ». Coupée sur
NVIDIA (`linux/mpvBaseOptions.ts`) ; vingt secondes de 4K HDR (nvdec, HDR10+ et
Dolby Vision) et de 4K AV1 décodé au processeur : zéro image perdue ou retardée,
avec comme sans.

### libmpv seule — de `loadfile` à la première image, quatre titres différents

| Montage | 1re image | image qui bouge |
|---|---|---|
| instance neuve (l'app hors parking) | 687-810 ms | 871-1019 ms |
| instance neuve, sans file de calcul | 547-615 ms | 728-824 ms |
| instance reprise (garée après une lecture) | 78-87 ms | 252-294 ms |
| instance préchauffée, jamais lue | 79-154 ms | 253-364 ms |

À froid, dans le journal de mpv : ouverture réseau 65 ms, **Vulkan 658 ms**
(dont `vkCreateDevice` 591), **interop CUDA 63 ms**, décodeur et image 35 ms.
L'instance préchauffée paie encore l'interop CUDA à son premier titre (~70 ms),
jamais ensuite. L'« image qui bouge » attend en plus le remplissage de
`cache-pause-wait` (15 s de flux) — choix du lecteur, pas de Linux.

### La mémoire, qui a décidé du recyclage

| Instance au repos | VRAM | RSS |
|---|---|---|
| préchauffée, jamais lue | 91 Mio | 290 Mo |
| garée après un 1080p nvdec | 864 Mio | 1 Go |
| garée après un 4K HDR nvdec | **2 079 Mio** | 700 Mo |
| garée après un 1080p décodé au processeur | 153 Mio | 830 Mo |

Garée, une instance garde le pool de surfaces du décodeur, retenu par la
dernière image : charger un fichier logiciel minuscule (`av://lavfi:color`) le
libère (2 079 → 670 Mio). Forcer des redessins pour vieillir les blocs de
libplacebo (`MAXIMUM_SLAB_AGE` = 32 présentations, jamais atteintes par une
fenêtre garée qui ne présente plus rien) et `malloc_trim` ne rendent rien.
Deux gigas gardés indéfiniment, sur une carte de 8 Go d'un poste qui joue aussi,
c'était non. D'où le schéma retenu (`video/mpvPark.ts`, `ipc/videoPrewarm.ts`) :

- une instance **mince** naît d'avance — la page la demande (`mpv_prewarm`) deux
  secondes après la connexion, avec les options mêmes de `mpv_init`, sinon la
  signature du parking diffère et rien n'est repris ;
- après une lecture, l'instance **chaude** reste 60 s (enchaînement, retour),
  puis elle est arrêtée et une mince la remplace, à la dernière demande de la page ;
- sur batterie, le comportement d'avant (3 s, ni recyclage ni préchauffage), et
  le passage sur batterie arrête l'instance garée ; la mise en veille aussi (un
  périphérique NVIDIA peut revenir perdu du réveil), une neuve naît au réveil ;
- garée, la pompe d'évènements passe de 20 à 250 ms ;
- `mpv_init`, `mpv_destroy`, le préchauffage, l'expiration et l'alimentation
  passent par UNE file (`serialized`), et l'expiration ne touche que l'instance
  qu'elle a garée (poignée comparée).

Mesuré dans l'app de dev : après recyclage, 66 Mio de VRAM pour tout le
processus principal (2 037 Mio juste avant, instance chaude après un 4K HDR).
Relevé KWin : la fenêtre mince naît titre vide, hors barre des tâches et hors
Alt+Tab, sous l'hôte et à sa géométrie ; l'hôte reste actif.

### Dans l'application

Par le pont (mêmes gestes que le lecteur), de `mpv_init` à la première image :
**989 ms** à froid, **141 ms** instance reprise, **283 ms** 4K HDR depuis une
instance mince (interop CUDA comprise). Par la vraie page, du clic à la première
image : **1 183-1 498 ms** à froid, **306-333 ms** au calme depuis une instance
préchauffée ou chaude. Ces derniers chiffres sont bruités — l'accueil recharge
des listes de 150 ms à 1,5 s à chaque retour, pendant que mpv ouvre le titre
suivant — et la page met elle-même 150 à 250 ms avant d'envoyer le fichier
(fiche du titre, préférences) : ce coût-là est aussi celui de Windows.

### Écarté, et pourquoi

- **`force-window=yes` dès l'init**, pour monter la sortie vidéo pendant
  l'ouverture réseau : le cœur de mpv est BLOQUÉ dans `vo_create` le temps de la
  création Vulkan, et le `loadfile` attend derrière (mesuré : 529-621 ms contre
  547-615, aucun recouvrement).
- **Une instance ou un périphérique Vulkan « témoins »** gardés vivants pour
  réchauffer le pilote : `vkCreateDevice` coûte pareil.
- **Filtrer les ICD et couches implicites** du chargeur Vulkan (douze pilotes
  Mesa chargés pour rien, `VK_LAYER_MESA_device_select`) : ~30 ms d'instance,
  pour un risque de mauvais GPU sur les machines hybrides.
- **Précharger l'interop CUDA** dans l'instance mince : ~70 ms au premier titre,
  contre des centaines de Mio de VRAM gardés sans lecture.
- **`probesize`/`analyzeduration`** de `demuxer-lavf-o` : ~10 ms sur un MP4, sans
  effet sur un MKV (démuxeur de mpv).

### Le disque du serveur, réchauffé à l'intention

Une fois Vulkan hors du chemin, un titre que le serveur n'a JAMAIS lu restait
lent : dans l'app, instance chaude, 298 / 558 / 1 000 ms d'ouverture. Le
journal de mpv le décompose — premier octet 55-365 ms, puis l'index en fin de
MKV (Cues, Tags) 95-410 ms : le NAS qui cherche. Lus une fois, les mêmes
fichiers s'ouvrent en 35-80 ms. D'où `media_warm` (`ipc/mediaWarm.ts`) : la
fiche ouverte depuis 0,6 s, ou une carte survolée 0,4 s, fait lire au serveur
2 Mio de tête et 1 Mio de fin du fichier que « Lire » jouerait — par la
coquille, en Node : depuis la page, le CORS l'interdit vers le Jellyfin direct,
et un `Range` écarté en mode opaque aurait fait lire le fichier ENTIER. Au banc,
ces plages exactes : titres jamais lus ouverts en 94-110 ms (index lu en 13-15
ms). Dans l'app, fiche puis « Lire » : **253-377 ms** du clic à la première
image, contre 553-1 039 ms sans. Vaut pour les trois systèmes.

### Ce qui reste

- Une reprise en milieu de fichier lit un endroit que rien n'a préchargé : la
  position en octets ne se connaît qu'après l'index.
- Le parcours accueil → lecture paie 150-250 ms de page (la fiche du titre, les
  préférences) ; fiche → « Lire », 40 ms seulement : la fiche a déjà tout.
- Les montages sans parking (X11, GNOME en plein écran forcé) : seule la file de
  calcul coupée les accélère.

## Le plein écran et l'écran voisin (09.10.2026)

Symptôme rapporté : « en plein écran, si je clique sur une autre fenêtre, la barre
des tâches s'affiche toute seule par-dessus la vidéo, et les notifications aussi ».
Tant que l'application reste active, rien ne passe devant.

### La règle de KWin, lue dans ses sources (6.7.5)

`Window::isActiveFullScreen` garde une fenêtre plein écran dans la couche ACTIVE
(au-dessus des panneaux et des notifications) quand elle est la fenêtre active —
**ou quand la fenêtre active est sur un AUTRE écran** (`!ac->isOnOutput(output())`).
La colle, elle, ne montait la vidéo (`keepAbove`) que si l'hôte était actif. Un clic
sur l'écran voisin laissait donc l'hôte transparent en haut, et faisait retomber la
vidéo en couche normale : le panneau (couche « au-dessus ») et les notifications
(couche « notification ») se voyaient au travers. Et pourquoi seulement après ce
clic : Plasma coupe les notifications tant que la fenêtre ACTIVE est plein écran
(`DoNotDisturb/WhenFullscreen`, vrai par défaut, `libnotificationmanager/fullscreentracker.cpp`).

### Le banc

KWin virtuel à DEUX écrans (`--output-count 2`), un plasmashell imbriqué (vrais
panneaux, vraies notifications), une libmpv du dépôt chargée par koffi dans une mini-app
Electron, une souris factice (`org_kde_kwin_fake_input`, permise dans CE compositeur
seulement par `KWIN_WAYLAND_NO_PERMISSION_CHECKS=1`) : rien sur la session de
l'utilisateur. Banc gardé hors dépôt, `~/.cache/tentacle-test/pip/`.

| Vidéo plein écran sur l'écran 1, clic sur une fenêtre de l'écran 2 | vidéo | panneau | notification | écran 1 |
|---|---|---|---|---|
| ancienne colle | couche 2 | couche 3, **devant** | couche 4, **devant** | 88,3 % de vidéo, le panneau et la bulle visibles |
| colle corrigée | couche 5 | dessous | dessous | 93,9 % de vidéo + 5,6 % de repères de la page = 99,5 % |

### Le correctif

La vidéo passe en plein écran AVEC l'hôte (`video.fullScreen = hote.fullScreen`) :
KWin lui applique alors sa propre règle, écran par écran — exactement celle d'une
application plein écran ordinaire. Hôte actif : rien ne change (vidéo `keepAbove`,
au-dessus du panneau). Fenêtre activée sur le MÊME écran : les deux retombent, comme
toute fenêtre plein écran inactive. Piège mesuré au passage : la vidéo sort du plein
écran quand mpv l'a ACCUSÉ, après l'hôte — le recollage se fait donc sur son propre
`fullScreenChanged`, sinon elle gardait la taille de l'écran.

## Le PiP — réduire la lecture et continuer dans l'application (09.10.2026)

Demande : « un petit bouton en haut à gauche pour réduire la vidéo et continuer à
naviguer ; la vidéo en bas à droite ; une fenêtre qu'on bouge dans tout l'OS — ou
gardée dans l'application, il faudra tester les deux ». Linux seulement pour l'instant.

### Le montage

- **Une petite fenêtre PiP**, transparente et sans cadre, que la colle KWin reconnaît
  à son TITRE (`pip/pipCaptions.ts`) et à laquelle elle colle mpv à la place de l'hôte
  (`linux/glueQml/pipQml.ts`). Le titre porte aussi le mode, et le changer le bascule :
  la seule voie de la coquille vers la colle, sans aller-retour D-Bus.
- **Ouverte par la page** (`window.open`), fabriquée par la coquille (`pip/pipWindow.ts`,
  filtre `window.open` armé par `pip_open`, à usage unique) : la page y rend les
  contrôles par un portail React — mêmes traductions, gestes du lecteur appelés
  directement, aucun relais IPC.
- **Le lecteur hors des routes** (`apps/web/src/pictureInPicture/PlayerStage.tsx`) :
  sous `/watch/:itemId`, il mourait à la première navigation. Rendu par ses propres
  `Routes` — la route courante quand on y est, celle que la session PiP garde sinon —,
  React garde l'instance : mpv ne s'arrête jamais. Monté seulement là où `pip_open`
  existe (Wayland + colle KWin) ; ailleurs, la route rend le lecteur comme avant.
- **Les deux pistes, gardées toutes les deux** : flottant (défaut — au-dessus de tout,
  sur tous les bureaux, coin bas-droit de la zone utile de l'écran à la marge du PiP
  natif de KDE, 20 px) et ancré (coin bas-droit de la zone client de l'application,
  qu'il suit). Un bouton du PiP passe de l'un à l'autre ; le mode est retenu.

### Ce que le banc a fixé

KWin virtuel à deux écrans, plasmashell imbriqué, mini-app Electron + libmpv du dépôt,
souris factice (cf. « Le plein écran et l'écran voisin ») :

| Geste | Résultat |
|---|---|
| PiP flottant | 480×270 au coin bas-droit (marge 20, panneau exclu), `keepAbove`, hôte toujours actif |
| glisser jusque sur l'écran 2 | la vidéo suit au pixel (`app-region: drag` alors — abandonné le jour même, voir « deuxième passe ») |
| PiP flottant sur une application PLEIN ÉCRAN active | visible : `Workspace.constrain` (6.5+) tient hôte < vidéo < PiP à travers les couches |
| PiP ancré | suit les déplacements, se réduit avec l'application, reste devant elle quand elle est ACTIVE (contraintes) |
| bascule ancré ↔ flottant | sur place, par le titre |
| taille changée par la coquille | grandit depuis le haut-gauche côté client ; la colle garde fixe le coin le plus proche du bord, rabattu dans la zone utile |
| retour au lecteur | géométrie exacte, plein écran rendu s'il l'était |

Trois impasses, mesurées :

- **Aucun bord de redimensionnement.** Une fenêtre Electron 43 sans cadre ET translucide
  n'a aucune marge (`ElectronFrameViewLayoutLinux` : insets nuls) — le coin déplace au
  lieu de redimensionner. D'où la molette (±10 %, ratio de l'image gardé, largeur
  retenue), puis les coins tirés de la deuxième passe.
- **`Workspace.slotWindowResize`** démarre un redimensionnement « clavier » qui TÉLÉPORTE
  le curseur au coin bas-droit (`performWindowOperation`) : inutilisable pour une poignée.
- **Une fonction QML nommée comme le signal d'une propriété** (`pipChanged` pour
  `property var pip`) : « Duplicate method name », le composant entier ne se charge pas.

### L'identifiant de script réattribué — un défaut de la colle elle-même

Vu sur la session réelle : une sonde chargée sous l'identifiant 2 ne s'exécutait jamais.
KWin 6.7.5 donne à un script `scripts.size()` comme identifiant (`scripting.cpp`) ;
après un déchargement — le ménage des colles mortes en fait au démarrage —, il est
réattribué alors que le script vivant qui le porte garde `/Scripting/Script<id>` :
l'enregistrement D-Bus du nouveau échoue en silence, et `run` réveille l'ancien, déjà
lancé. La colle pouvait ainsi ne jamais s'exécuter (« colle SANS EFFET après une seconde
pose »). `runScript` appelle désormais `Scripting.start` après `run` : il lance tout
script chargé et pas encore lancé, le nôtre quel que soit son identifiant.

### Dans l'application

- **KWin virtuel**, application de développement, backend JETABLE (sa SQLite migrée de
  la MariaDB de test, lue seulement ; jeton d'appareil du compte de test inscrit dans
  cette copie), pilotage CDP : réduire (bouton, touche I) → accueil + PiP ; survol ;
  pause et reprise par les boutons ; molette 480 → 581 px, coin bas-droit fixe ;
  navigation (favoris, fiche — « Reste 17 min » suit la lecture) ; mode ancré 538×303 ;
  épisode suivant enchaîné DANS le PiP ; retour au lecteur, plein écran rendu ;
  fermeture par le bureau (comme Alt+F4) → lecture arrêtée, page intacte.
- **Session réelle, écran de droite**, un jeu actif sur l'écran principal : aucun vol de
  focus (KWin n'active une fenêtre neuve que sur jeton d'activation, `mayActivate`) ;
  plein écran de l'application → vidéo en couche active avec l'hôte, barre des tâches
  dessous ; PiP au coin bas-droit de l'écran de droite ; retour au lecteur plein écran.

### Le cadre, le survol, les gestes — deuxième passe (09.10.2026)

Retour de l'utilisateur sur la première : « la fenêtre est carrée, moche, sans
encadrement, et je dois survoler le bouton pour voir les contrôles ». Mesuré au banc avec
la souris factice — elle émet bien des mouvements (`pointer_motion_absolute`) ; c'est sa
DISPARITION en fin de commande qui envoie un `mouseout` à la page, donc la garder vivante
pendant une capture. Fenêtre de test transparente sans cadre :

| Ce qu'on fait | Ce que la page reçoit |
|---|---|
| bouger au-dessus d'une zone `app-region: drag` | RIEN — ni `mousemove`, ni molette |
| passer d'un bouton (`no-drag`) à la zone de glisser | `mouseout` sans `relatedTarget`, comme une sortie de la fenêtre |
| double-cliquer la zone de glisser | rien — et la fenêtre s'AGRANDIT en plein écran, même `maximizable: false` (non implémenté sous Linux) |
| `setShape` (zone de saisie réduite) | aucun effet sous Wayland : la marge transparente capte toujours la souris |
| bouton tenu, curseur hors de la fenêtre | `pointermove` en coordonnées négatives (capture, prise implicite) |

D'où le montage actuel :

- **Plus aucune zone `app-region: drag`.** La page garde toute la souris : survol,
  sortie, molette, double-clic (retour au lecteur) marchent partout. Glisser et tirer un
  coin sont des GESTES qu'elle annonce dans le titre (`<titre> [move 162 102]`,
  `<titre> [top-left]` — `pip/pipCaptions.ts`) ; la colle les exécute en suivant
  `Workspace.cursorPosChanged`, que KWin met à jour pendant que la page tient le bouton
  (`linux/glueQml/pipGestureQml.ts`). Glisser porte le point saisi : sans lui, la
  fenêtre partait avec ~20 points de retard (seuil de 4 points + aller-retour vers la
  colle). Banc : glisser de (−600, −400) → PiP déplacé de (−600, −400) exactement ; coin
  haut-gauche tiré de (−160, −90) → vidéo 480×270 → 640×360, coin bas-droit fixe ;
  ancré, le glisser est refusé et seul le coin haut-gauche agit.
- **Le cadre** (`pip/pipFrame.ts`) : la fenêtre PiP déborde de la vidéo d'un liseré
  OPAQUE de 4 points, qui recouvre les coins carrés de mpv et dessine un arrondi de 13
  (au plus `liseré / (1 − 1/√2)` : au-delà, la pointe du coin de mpv dépasse), et d'une
  marge transparente de 14 points pour l'ombre. La colle place mpv à 18 points du bord ;
  les marges de placement se comptent au cadre VISIBLE. `pip_open` rend ces valeurs à la
  page : une seule source.
- **Un gestionnaire de `Workspace` survit au script qui l'a posé** : une sonde déchargée
  pendant qu'elle suivait le curseur continuait d'écrire « Cannot read property … of
  null » à chaque mouvement. `release()` finit donc tout geste en cours.

### Ce qui reste

- **Le HDR**, invérifiable ici : les sorties du KWin virtuel n'en ont pas, l'écran de
  droite est SDR. Rien ne change pour mpv (même instance, `target-colorspace-hint`) ; à
  vérifier sur l'écran HDR : retour au lecteur en plein écran → `[hdr] contenu pq →
  sortie pq/bt.2020`, et le PiP glissé d'un écran SDR à l'écran HDR.
- Les gestes à la VRAIE souris : la souris factice passe par KWin comme une vraie
  (survol, sortie, glisser, coin, double-clic vérifiés), mais pas une main — sensation du
  glisser et du coin à juger sur la session réelle.
- X11 et GNOME : pas de PiP (commandes non enregistrées, bouton absent). macOS (Apple
  Silicon) et Windows l'ont depuis le 10.10.2026 — voir ci-dessous.

### Ce que macOS et Windows ont changé pour Linux aussi (10.10.2026)

La page du PiP est la même partout ; ces retours de Damien valent donc sous Linux :
bouton dans la barre du bas, juste avant le plein écran (« Lecture en incrustation
(I) ») ; PiP TOUJOURS ancré au départ ; liseré neutre (presque noir, deux filets d'un
point) ; la page ne quitte le lecteur qu'une fois la fenêtre PiP à l'écran, et au retour
le lecteur reparaît SOUS le PiP avant sa fermeture ; cadre et contrôles effacés pendant
un changement de taille ; molette proportionnelle (douce au pavé tactile) ; poignées
élargies vers l'intérieur ; une lecture lancée pendant le PiP (fiche, carte) s'y joue,
le PiP reste ouvert — comme sur YouTube.

Ce que Linux n'a PAS : les animations d'entrée, de retour et de molette. C'est la colle
qui place la fenêtre PiP (un client Wayland ne place pas ses fenêtres) ; `pip_restore`
y rend la main aussitôt. Les porter demanderait d'animer `frameGeometry` dans le QML de
la colle — à mesurer sur KDE. Le cadre effacé pendant un redimensionnement ne servait
qu'à masquer le retard de mpv sur macOS et Windows ; sous KWin, qui déplace les deux
fenêtres dans la même image, il n'est que cohérence.
