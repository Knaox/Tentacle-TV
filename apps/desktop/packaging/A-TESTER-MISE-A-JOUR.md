# Mises à jour du bureau Rust — ce qui reste à essayer sur de vraies machines

Ce que les bancs ont prouvé est dans `MISE-A-JOUR.md` et dans le rapport de la session. Ici :
ce qu'AUCUN banc ne peut prouver à ta place, système par système. Partout, les trois niveaux
se jouent de la même façon : un flux local signé par la clé de test, deux paquets de versions
différentes (`update-bench/bench.mjs` pour macOS ; le même principe ailleurs).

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

## Linux, X11 et Wayland (l'assistant prouvé en conteneur ; l'app jamais lancée sous Linux ici)

1. Une VRAIE AppImage (runtime type 2) : `$APPIMAGE` est lu, l'assistant est copié hors du montage,
   l'échange se fait sur le fichier, la relance repart du nouveau fichier — sous X11 puis Wayland.
2. x86_64 (le conteneur était en aarch64) ; ext4, btrfs, xfs ; un dossier non inscriptible (`/opt`)
   → l'écran dit comment, rien n'est téléchargé.
3. Paquets `.deb`, `.rpm`, pacman (`TENTACLE_UPDATE_MANAGED_BY=deb|rpm|pacman`) : l'avis dit de
   passer par le gestionnaire de paquets, le bouton ouvre la page de téléchargement ; une
   obligatoire bloque si le paquet est au flux.
