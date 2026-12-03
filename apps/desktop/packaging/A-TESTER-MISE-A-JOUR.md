# Mises à jour du bureau — ce qui reste à essayer sur de vraies machines

Ce que les bancs ont prouvé est dans `MISE-A-JOUR.md` et dans le rapport de la session. Ici :
ce qu'AUCUN banc ne peut prouver à ta place, système par système. Partout, le principe est le
même : un flux local signé par la clé de test, deux paquets (de versions différentes pour les
trois niveaux ; de la même version et de builds différents pour le canal `dev`).

⚠️ Les sections macOS et Windows datent du bureau Rust d'avant (14/11) : leur banc
(`update-bench/bench.mjs`) est resté dans le clone du chantier, retiré depuis — seul le banc Linux
(`update-bench/linux.sh`) vit dans ce dépôt. Les parcours à voir restent les mêmes.

## Linux — voir la mise à jour de ses yeux (03/12 : le banc a tout joué dans un KWin virtuel)

Le banc local (`update-bench/linux.sh`) a prouvé, sans rien afficher : l'avis, l'échange, la relance,
la période d'essai, le retour arrière, la pose à la fermeture, les refus (archive corrompue, build
identique ou inférieur), un vrai clic sur le bouton — et le même clic dans une session connectée
(`run connected`), l'app revenant sur la page d'avant. Reste ce qu'il ne peut pas juger — l'app sur TA session :

```bash
export CARGO_TARGET_DIR=~/.cache/tentacle-desktop/target
```

```bash
bash apps/desktop/packaging/update-bench/linux.sh build
```

```bash
bash apps/desktop/packaging/update-bench/linux.sh demo
```

`demo` dit la commande à lancer dans un autre terminal (l'AppImage du build N, profil jetable). À voir :

1. l'avis paraît en bas à droite une dizaine de secondes après l'ouverture, sans voler le focus, et
   nomme la sortie avec son build (« 1.50.0+1001 ») ;
2. « Mettre à jour » : l'app se ferme et REVIENT seule, devant toi, sur le même écran ;
3. « Plus tard », puis fermer la fenêtre : au lancement suivant, c'est le build N+1 (posé à la fermeture) ;
4. pendant un film (profil connecté) : l'avis attend la fin de la lecture ;
5. X11 (une session X.Org, ou `WAYLAND_DISPLAY= ` vide) : jamais essayé.

**Le vrai canal dev, par la CI** (après les gestes de la clé, `MISE-A-JOUR.md`) :

```bash
gh workflow run desktop.yml --ref dev -f channel=dev -f targets=linux
```

puis prendre l'AppImage dans la Release `desktop-dev`, la poser où tu veux (un dossier inscriptible :
`~/Applications`), `chmod +x`, l'ouvrir. Relancer la même commande `gh workflow run` : au prochain
contrôle (8 s après l'ouverture, puis toutes les 6 h, ou À propos › « Rechercher une mise à jour »),
l'app installée propose le nouveau build. Le profil est celui de l'app installée.

## macOS, fenêtre VISIBLE (Apple Silicon)

Le banc a tout joué en arrière-plan : parcours, captures face à la surcouche CEF (cadres identiques au point
près), clics réels, clavier de l'écran plein, pause du lecteur (`bench.mjs look`, `gestures`). Reste à voir de tes
yeux, fenêtre devant (`serve` refait des paquets ORDINAIRES, une vingtaine de secondes, avant de servir le flux) :

```bash
export CARGO_TARGET_DIR="$HOME/.cache/tentacle-coeur/target/refonte-comptes-82b7cd"
node ui/crates/tentacle-desktop/packaging/update-bench/bench.mjs prepare
```

puis, dans deux terminaux (le flux, puis l'app) — remplace `normal` par `important` ou `mandatory` :

```bash
node ui/crates/tentacle-desktop/packaging/update-bench/bench.mjs serve normal
```

```bash
~/.cache/tentacle-coeur/update-test/install/Tentacle.app/Contents/MacOS/Tentacle --mute --user-data="$HOME/.cache/tentacle-coeur/update-test/profile"
```

1. **Normale** : l'avis paraît en bas à droite une fois la copie prête, sans voler le focus ;
   « Mettre à jour » → l'app se ferme et REVIENT seule, sur le même écran ; « Plus tard » → plus
   d'avis pour cette version, même au lancement suivant.
2. **Importante** : l'avis insiste ; « Plus tard » le fait taire jusqu'au lendemain.
3. **Obligatoire** : l'écran plein couvre tout (connexion, pages, lecteur) ; ni clic derrière, ni
   Échap, ni Tab ne l'évitent ; pendant une lecture, la vidéo se met en pause ; la raison se lit ;
   la barre de progression avance ; « Mettre à jour » relance.
4. `/about` (page « À propos », à joindre par l'adresse tant que le menu de l'avatar n'y mène
   pas) : la version, « Rechercher une mise à jour », l'interrupteur « Ne plus m'informer ».
5. ⌘Q avec une mise à jour prête : au lancement suivant, la nouvelle version.
6. Fenêtre étroite (900 × 600), français et anglais : rien ne déborde. Thème clair : le bureau force encore le
   sombre (`root.rs`) ; avis et écran plein gardent de toute façon leurs encres sombres (comme la référence).
7. Ce qu'aucun banc ne juge : les mouvements (rien n'est animé à l'entrée des panneaux, la référence glisse en
   320 ms), Espace frappé par réflexe quand l'écran plein paraît sur un film (il vaut le bouton), et le vrai
   clavier fenêtre active (Tab, Échap) — le banc frappe ses touches sans que la fenêtre soit active.

## Mac Intel (jamais construit ici)

Le code est commun ; la clé d'archive `macos-x86_64` existe, et la préparation refuse un paquet
qui n'a pas l'architecture du Mac. À faire sur ton Mac Intel, avec un paquet x86_64 ou universel :
les parcours 1 à 5 ci-dessus, et un sixième : servir à l'Intel une archive Apple Silicon seule →
l'avis ne doit JAMAIS paraître (préparation refusée, « architecture » dans le journal), et une
obligatoire doit prévenir sans bloquer.

## Paquet signé Developer ID (jamais essayé : pas de certificat dans la session)

- la nouvelle copie signée par la MÊME équipe passe ; une copie signée par une autre équipe, ou
  ad hoc, est refusée (`signature-team`) — par l'app à la préparation ET par l'assistant juste
  avant l'échange ;
- l'app lancée depuis `/Applications` d'un compte standard (dossier non inscriptible), depuis
  l'image disque, ou « transloquée » par Gatekeeper : aucun téléchargement, l'écran dit comment ;
- la notarisation survit à l'échange (Gatekeeper ne redemande rien au relancement).

## Windows 10 et 11 (compilé en croisé sans lier, JAMAIS exécuté)

1. Construire avec MSVC ; `cargo test -p tentacle-updater` (le premier passage réel sous Windows).
2. Installation par utilisateur (`%LOCALAPPDATA%\Programs\Tentacle`), zip à un seul dossier :
   normale → relance ; obligatoire → écran plein → relance ; fermeture → posée sans bruit.
3. La nouvelle version qui ne démarre pas → retour à l'ancienne.
4. Ce que l'assistant doit encaisser : les fichiers retenus quelques secondes après la sortie de
   l'app (il réessaie 30 s), un antivirus qui verrouille le dossier fraîchement extrait, les
   chemins longs, `tar.exe` absent (Windows 10 d'avant la 1803).
5. **Le contrôle de l'éditeur (Authenticode)** est écrit (`tentacle-updater/src/authenticode.rs`, 14/11) et
   compilé en croisé, **jamais exécuté** : `WinVerifyTrust` sans interface ni réseau, puis le nom du sujet du
   certificat du signataire, comparé à celui de l'app en cours — sur l'exécutable ET sur l'assistant de la
   nouvelle copie, par l'app à la préparation puis par l'assistant juste avant l'échange. À éprouver, avec un
   vrai certificat de signature de code :
   - app signée → archive signée par le MÊME éditeur : passe ; par un AUTRE éditeur : refusée (`signature-team`
     dans le journal, aucun avis, une obligatoire prévient sans bloquer) ; NON signée, ou un octet de
     l'exécutable retouché après signature : refusée (`signature`) ;
   - app NON signée (construction de développement) : rien n'est exigé — une livraison ne doit donc JAMAIS
     partir non signée (à tenir par la CI : `signtool verify /pa` avant de publier le flux) ;
   - le nom comparé est celui que rend `CertGetNameString` (`CERT_NAME_SIMPLE_DISPLAY_TYPE`, en général le CN) :
     le relever sur le vrai certificat (`Get-AuthenticodeSignature Tentacle.exe | % SignerCertificate | % Subject`)
     et vérifier qu'un RENOUVELLEMENT du certificat garde ce nom — sinon la mise à jour qui change de certificat
     serait refusée par toutes les apps installées ;
   - une machine sans la racine du certificat (rare, Windows très ancien ou hors ligne depuis toujours) :
     `WinVerifyTrust` refuse → la mise à jour ne se pose pas, rien ne bloque ; la révocation n'est PAS consultée
     en ligne (une mise à jour ne dépend jamais d'un serveur tiers) ;
   - un certificat de signature EXPIRÉ mais horodaté : la signature doit rester valide (horodatage à exiger à
     la signature : `signtool sign /tr … /td sha256`).
6. Paquet MSIX du Microsoft Store (`TENTACLE_UPDATE_MANAGED_BY=microsoft-store`) : le bouton ouvre
   la fiche ; une obligatoire ne bloque qu'une fois l'entrée `microsoft-store` au flux.

## Linux — ce que le banc n'a pas couvert

1. X11 ; aarch64 ; ext4 et xfs (le poste est en btrfs) ; un dossier non inscriptible (`/opt`) → l'écran
   dit comment, rien n'est téléchargé (codé, essayé par `channel.rs`, jamais vu à l'écran).
2. Une AppImage faite par le VRAI `appimagetool` (le banc assemble la sienne : l'amorce du cache
   d'electron-builder + squashfs) et l'amorce statique récente (sans libfuse2).
3. Paquets `.deb`, `.rpm`, pacman (`TENTACLE_UPDATE_MANAGED_BY=deb|rpm|pacman`) : l'avis dit de
   passer par le gestionnaire de paquets, le bouton ouvre la page de téléchargement ; une
   obligatoire bloque si le paquet est au flux.
4. Les niveaux « importante » et « obligatoire » dans l'app GPUI sous Linux : la règle est commune
   (essais du moteur), l'écran plein n'a pas été rejoué ici (le canal dev n'en publie jamais).
