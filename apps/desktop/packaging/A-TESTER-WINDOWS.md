# À tester sous Windows — vingt et un gestes, dix minutes

Refait le 25/12/2026 (nuit « Linux et Windows »). Rien de cette nuit n'a tourné sur un vrai PC : **ce qui suit n'est
vérifié que par la compilation, les essais et, pour les lignes marquées 🍷, par l'app Windows lancée sous Wine** (sans
DirectComposition : donc ni vidéo, ni PiP, ni HDR). Une ligne par geste ; si l'attendu manque, le numéro suffit.

Il faut : Windows 10 ou 11, une souris à molette ; un portable pour 6 et 7, un écran HDR pour 20. L'app : la dernière du
Store, ou l'artefact `tentacle-tv-msix` d'un run Windows de `desktop.yml`.

## Les titres

Avant tout : **les grands titres sont dans la police étroite de l'app**, pas dans celle de Windows. Celle-ci ne la trouvait
pas (« Condensed » dans un nom de famille y est une largeur) ; corrigé le 25/12.

## Le mouvement

| # | Où | Geste | Ce qui doit se voir |
|---|---|---|---|
| 1 | Bureau de Windows (un portable, si possible) | Lancer Tentacle TV | la fenêtre paraît d'un coup, DÉJÀ dessinée (pas une barre de titre au-dessus d'un trou), ENTIÈRE dans l'écran, barre de titre comprise 🍷 ; puis l'ouverture du poulpe |
| 2 | Barre de titre | La regarder, changer de thème (Réglages › Apparence), lancer un film | elle a la couleur de la page et la suit ; noire pendant le film ; ses trois boutons se lisent toujours (Windows 10 : seulement sombre ou claire) |
| 3 | Accueil | Un cran de molette, puis dix d'affilée | la page GLISSE et s'arrête en douceur, sans saut ni dépassement 🍷 ; un clic l'arrête net |
| 4 | Accueil | Survoler une affiche une demi-seconde, puis cliquer | la carte s'ouvre en 16:9, ses voisines s'écartent ; au clic elle devient la page ; Échap l'y ramène |
| 5 | Accueil | Survoler une affiche, puis sortir VITE de la fenêtre par un côté | la carte se referme ; aucune bande-annonce ne part une fois la souris dehors 🍷 |
| 6 | Paramètres › Système › Alimentation | « Économiseur d'énergie » sur « Toujours », PC sur secteur | les animations se jouent toujours |
| 7 | Même chose, portable débranché | | elles se calment (des fondus courts), 30 images par seconde |
| 8 | Paramètres › Accessibilité › Effets visuels | Couper « Effets d'animation » | en deux secondes : plus de voyage ni de cascade, des fondus ; les remettre les ramène |
| 9 | Paramètres › Souris | « Faire défiler un écran à la fois », puis un cran sur l'accueil | un écran, pas toute la page ; remettre le réglage : pris sans relancer |

## La fluidité

| # | Où | Geste | Ce qui doit se voir |
|---|---|---|---|
| 10 | Accueil | Dès l'ouverture, faire défiler pendant que les rangées se chargent | aucun à-coup pendant le chargement |
| 11 | Une grande bannière | La regarder bouger lentement (travelling) | un mouvement régulier, sans tressautement ; aucun liseré d'un pixel au bord de l'image |
| 12 | Coin de la fenêtre | Le tirer vite dans tous les sens, dix secondes | la page suit la main |
| 13 | Écran à 120, 144 ou 240 Hz | Molette et survols | aussi fluide que le bureau. **Deux écrans de cadences différentes : essayer sur chacun**, attendre trois secondes, et noter lequel est le principal — c'est le point le moins sûr (journal : `DwmFlush bat trop lentement` si le garde-fou a servi) |
| 14 | Deux écrans | Écrire dans une autre app sur le premier, faire défiler Tentacle à la molette sur le second, sans cliquer dedans | aussi fluide que si elle était active |

## Le plein écran et le PiP

| # | Où | Geste | Ce qui doit se voir |
|---|---|---|---|
| 15 | N'importe quelle page | F11, puis F11 | plein écran, puis retour 🍷 |
| 16 | Lecteur | Plein écran (F), puis Échap jusqu'à la fiche | la fenêtre REDEVIENT une fenêtre, avec sa barre de titre |
| 17 | Lecteur | Bouton PiP | l'image vole dans le coin en bas à droite, sans saccade |
| 18 | PiP ancré | Cliquer pause dessus, puis faire défiler la page dessous | la page reste fluide (elle tombait à 30 images par seconde) ; ses raccourcis répondent |
| 19 | PiP détaché | Le tirer par un coin, puis double clic | l'image suit au bon rapport ; elle regagne le lecteur |
| 20 | Film HDR, écran HDR allumé dans Windows | Lire | image juste, ni délavée ni sombre |
| 21 | Lecteur | Fermer l'app par la croix pendant un film, relancer | aucune erreur ; la reprise est là, à quelques secondes près |

## En cas de souci

`%LOCALAPPDATA%\Packages\DamienROUGE.Tentacle_nc896ct3kqbem\LocalCache\Roaming\com.tentacle.media\logs\tentacle-gpui.log`

## Le reste

- Le passage d'Electron au bureau Rust : `A-TESTER-WINDOWS-PROFIL.md`. Les mises à jour : `A-TESTER-MISE-A-JOUR.md`. Le PiP en
  détail : `A-TESTER-PIP.md`.
- Vérifier du code Windows sans PC : `packaging/cross/windows.sh` (types, clippy, un `.exe` pour Wine).
