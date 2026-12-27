# Le bureau de Tentacle TV — l'app GPUI, sur le moteur Rust

Depuis le 29/11/2026, le bureau (macOS, Windows, Linux) est l'app **GPUI** de `apps/desktop/` : l'interface refaite en Rust sur
[GPUI](https://github.com/zed-industries/zed) (le cadre d'interface de Zed), identique à la coquille CEF qu'elle remplace,
au-dessus du **moteur Rust** de `core/` (le même pour toutes les plateformes, `core/README.md`). Plus de webview : chaque
écran est natif ; la vidéo est **libmpv**, rangée SOUS la vue de GPUI dans la même fenêtre.

L'histoire : Electron jusqu'à la 1.49.x ; la coquille CEF (C++ : CEF + SDL3 + libmpv, `apps/desktop-cef`) prévue pour la
1.50.0 n'a jamais été livrée ; le bureau Dioxus / Blitz du chantier a été abandonné le 15/11 (trop lent) ; le bureau GPUI,
construit dans le clone du chantier (`Tentacle-Coeur`, vagues 4 à 4G), est entré dans ce dépôt le 29/11 — rangé le même jour
dans `apps/desktop/`, tout le bureau Rust au même endroit (plus de `desktop/` ni de `ui/` à la racine). Les anciens bureaux
sont archivés, code seul, dans `~/Desktop/Archives bureau Tentacle/` (et dans l'historique git).

## Lancer, construire, contrôler

```bash
pnpm dev:desktop                  # construit (profil `fast`) et ouvre le bureau ; options : pnpm dev:desktop -- --fresh
pnpm dev:desktop -- --debug       # + le canal de banc (apps/desktop/bench/CANAL.md) et un journal détaillé
pnpm dev:desktop -- --sans-verre  # verre coupé (allumé d'office sur macOS 26)
pnpm build:desktop                # le paquet de livraison du système hôte, hors du dépôt
pnpm desktop:deps                 # la libmpv de développement (macOS : fork de mpv + nos correctifs), une fois
pnpm check:desktop                # fmt, zones, thème, clippy, essais — bureau et moteur
```

- **Prérequis** : la chaîne Rust (`rustup` ; la version est fixée par `rust-toolchain.toml`), Node et pnpm (outils),
  Python 3 (contrôle du thème). macOS : Xcode (Metal) ; pour `desktop:deps`, Homebrew (`meson`, `ninja`, `nasm`…).
  Windows : Git pour Windows (son shell joue les scripts, trouvé par `apps/desktop/tools/sh.mjs` même hors du PATH) et
  les Build Tools de Visual Studio (C++).
- **Le profil** : `pnpm dev:desktop` ouvre le profil de l'APP INSTALLÉE — même session, mêmes réglages, mêmes titres
  gardés, même musique (décision de Damien : macOS le 01/12, les trois systèmes le 03/12). UNE règle, pure et testée,
  dans le binaire (`apps/desktop/crates/tentacle-gpui-shell/src/launch/profile/rule.rs`, table système × état du dossier
  × variables × app ouverte) ; `run.sh` ne fait que dire la consigne `TENTACLE_DEV_PROFILE=partage`.
  - **Linux** : toujours `~/.local/share/com.tentacle.media` (le dossier de l'AppImage d'Electron hier, du paquet GPUI
    demain — rien ne l'enferme), même s'il faut le créer ; le dev y fait lui-même la reprise unique ci-dessous.
  - **macOS, Windows** : l'app installée est enfermée (conteneur `com.tentacle.mobile` ; dossier privé du paquet MSIX,
    `%LOCALAPPDATA%\Packages\DamienROUGE.Tentacle_nc896ct3kqbem\LocalCache\Roaming\com.tentacle.media`). Le dev prend
    son dossier dès que le bureau GPUI LIVRÉ l'a repris (son `tentacle-store.json` y est) ; avant, un avis et le profil
    d'essai. Windows : un profil réparti entre le dossier du paquet et le vrai `%APPDATA%` ne se partage pas (avis).
  - **Le coffre suit** : macOS, le Trousseau de l'app installée (macOS demande d'y autoriser le binaire d'essai, de
    nouveau après une recompilation) ; Windows et Linux, le fichier 0600 du profil, le même pour les deux.
  - **Les gardes**, avant que quoi que ce soit ne s'ouvre : `--fresh` refusé sur ce profil (code 2) ; app installée
    ouverte → refus (code 5 : `pgrep` de `/Applications/Tentacle TV.app` sous macOS ; verrou `SingletonLock` de Chromium
    sous Linux — l'AppImage d'Electron le pose dans `~/.config/Tentacle TV`, PAS dans son profil (vu sur la vraie 1.42.0),
    et un lien resté d'un arrêt brutal ne bloque pas — ; `lockfile` de Chromium ou processus `Tentacle.exe` sous Windows) ; verrou du profil (`tentacle-profile.lock`, pris par TOUT lancement du bureau, app livrée comprise : un
    binaire de développement refuse un profil déjà ouvert, code 5) ; **sauvegarde des bases** dans
    `<profil>/backups/<date UTC>-<raison>/` avant la PREMIÈRE ouverture partagée (`…-premiere-ouverture-partagee`,
    jamais purgée) et avant toute montée de schéma, dans tout profil (`…-schema-v11-vers-v12`, les cinq dernières) —
    bases, journaux WAL et réglages, jamais le coffre ni les médias ; sauvegarde impossible ou base plus récente que le
    binaire : le profil partagé ne s'ouvre pas (code 6). Revenir en arrière : `RESTAURER.txt` de la sauvegarde.
  - **Avec l'ancien bureau encore installé** (Linux : l'AppImage d'Electron, schéma v11) : le dev fait monter
    `tentacle-local.db` en v12 (une colonne de plus, avec défaut) ; Electron la rouvre sans rien y perdre (ses paliers
    s'arrêtent à 11, il ne redescend rien, ses requêtes nomment leurs colonnes). Ce qui ne se partage PAS : la session
    et les réglages, repris UNE fois d'Electron puis tenus chacun de son côté (`localStorage` d'un côté,
    `tentacle-store.json` de l'autre) ; un « marquer non vu » fait hors ligne par le bureau GPUI n'est compris que de lui.
  - **Le profil d'ESSAI** (`TENTACLE_DEV_PROFILE=essai`, et tout binaire lancé SANS consigne : un banc qui oublie son
    dossier ne touche jamais le vrai profil) est persistant et À PART : `com.tentacle.media.gpui-essai`, voisin du dossier
    de l'app livrée. `TENTACLE_DATA_DIR=<dossier>` (ou `--user-data=`) l'emporte toujours (un banc : un profil jetable),
    `TENTACLE_BACKGROUND=1` ouvre la fenêtre sans l'activer, `TENTACLE_MUTE=1` coupe le son.
- **L'app LIVRÉE** (un `build-info.json` là où le paquet le pose) range ses données dans **`com.tentacle.media`** — le
  dossier d'Electron, et de Tauri avant lui (macOS Mac App Store : dans le conteneur `com.tentacle.mobile`, le même pour
  Electron et pour ce bureau ; Windows : `%APPDATA%`, que l'identité MSIX range dans le dossier privé du paquet ; Linux :
  `~/.local/share`). Le hors ligne
  d'Electron (`tentacle-local.db`, `downloads/`) y est donc repris tel quel. Le reste de ce qu'Electron savait — session
  (jeton, compte, graine d'appareil : aucun « nouvel appareil »), profil de la Famille retenu, réglages, nouveautés vues —
  est REPRIS une fois au premier lancement depuis son `localStorage` (LevelDB de Chromium, lu seulement), sous les mêmes
  clés : `apps/desktop/crates/tentacle-gpui-shell/src/profile_import/` (J-1). La 1.50 TestFlight vivait encore dans le
  dossier d'essai : son profil (session, réglages, titres gardés) passe AVANT celui d'Electron — sous Linux, c'est le
  profil d'essai du dev qui entre ainsi dans le profil partagé, à sa première ouverture. Règles : rien de ce que
  l'app a déjà ne s'écrase, la session vient d'UNE source (J-2) ; le marqueur `tentacle_profile_import` dit ce qui a été
  repris (sans un secret) et arrête toute reprise suivante. `--fresh` marque la reprise faite sans rien reprendre.
- **Le dossier de compilation** vit HORS du dépôt : `~/.cache/tentacle-desktop/target` (ou `CARGO_TARGET_DIR`). La
  première fois, `apps/desktop/run.sh` reprend par copie instantanée celui de l'essai du chantier s'il existe.
- **libmpv** : chargée à l'exécution. Développement macOS : `~/.cache/tentacle-desktop/deps/mpv/b81be4b7/lib`
  (`pnpm desktop:deps`, ou recopiée de l'ancien cache de CEF). Windows : `apps/desktop/packaging/windows/mpv/libmpv-2.dll`
  (LGPL, mpv-winbuild), posée à côté de l'exécutable. Sans elle, l'app s'ouvre et dit que la lecture est indisponible.

## Ce qui vit où

| Chemin | Quoi |
|---|---|
| `apps/desktop/` | TOUT le bureau Rust. Son espace cargo (`apps/desktop/Cargo.toml`, son verrou) : `crates/tentacle-gpui` (le binaire), `-kit` (composants, thème, verre, images, traductions embarquées), `-shell` (fenêtre, barre, routes, mises à jour), `-player` (mpv, surfaces, PiP, aperçus), `-browse`, `-detail`, `-accounts`, `-admin`, `-social`, `-extensions` (le pont des vues d'extension), `-octave`, `-offline` ; `vendor/gpui-pre-apple` (le rendu Metal de GPUI RETOUCHÉ pour le verre natif) ; `vendor/gpui-pre-linux` (sa plateforme Linux, retouchée pour X11 : `vendor/README.md`) ; `bench/`, `recette/`, `tools/` ; `run.sh` ; `packaging/` |
| `apps/desktop/crates/tentacle-client`, `apps/desktop/crates/tentacle-updater` | la façade typée du moteur (`ask(Intent) → Answer`, la SEULE porte des écrans vers les données) et la mise à jour du bureau (enveloppe signée, assistant de remplacement) — rangées avec le bureau, mais de l'espace cargo RACINE (celui du moteur : ses lints, ses essais, `check.sh --core`) ; l'espace du bureau les écarte (`exclude`) |
| `core/` | le moteur Rust (`tentacle-core`, son habit natif, son module wasm), son contrat, ses cas de parité, ses outils — à la racine, à côté de `packages/` : il servira demain le web, le mobile et la TV |
| `Cargo.toml`, `Cargo.lock` (racine) | l'espace du moteur, DÉRIVÉ de celui du clone (voir plus bas) ; `rust-toolchain.toml`, `rustfmt.toml` et `.cargo/config.toml` valent pour les DEUX espaces |
| `apps/desktop/packaging/` | paquets par système, chaîne de lecture, icônes et visuels MSIX, contrôle Rust, synchronisation (`apps/desktop/packaging/README.md`) |

Règles du code du bureau (le carnet du chantier les détaille) : une zone (crate) ne dépend que de `tentacle-client`, du
kit, de GPUI et de `serde` (`apps/desktop/tools/gpui-deps-check.mjs`) ; aucune trace d'extension dans `core/` ni `apps/desktop/`
(`apps/desktop/tools/extension-traces-check.mjs`) : une extension se lit sur le CONTRAT qu'elle déclare (`docs/EXTENSIONS-VUES.md`) ;
le thème se génère (`apps/desktop/tools/gen-theme.py --check`) DEPUIS les jetons du web (`apps/web/src/theme/tokens.css`,
`liquidGlassTokens.css`) : un jeton changé dans un dépôt doit l'être dans l'autre, sinon le contrôle Rust échoue.

## Livrer (`desktop.yml`)

Les mêmes crans et la même page de déploiement qu'avant (`CLAUDE.md`, « Livraison ») — `targets`, `channel`, `version`,
`promote`, et `jellyfin_direct` (ci-dessous). La version est `versions.json` → `desktop`, lue À LA COMPILATION par le bureau.

**La connexion directe à Jellyfin** (H-11) : ÉTEINTE dans toute livraison qui ne la demande pas (`jellyfin_direct`, `false`
d'office ; un tag `desktop-v*` : éteinte). Elle se décide à la COMPILATION, dans le moteur (`tentacle-core`, fonction
`jellyfin-direct`, `core/…/session/direct_gate.rs`) — rien dans l'app ne la rallume. Éteinte : l'écran de connexion ne
parle que du serveur Tentacle, aucun Jellyfin proposé, ni Quick Connect de Jellyfin ni « Qui regarde ? » sans serveur ;
une adresse de Jellyfin « répond, mais ce n'est pas un serveur Tentacle ». En développement,
`pnpm dev:desktop` l'ALLUME d'office (comme le TestFlight, 01/12) — `TENTACLE_JELLYFIN_DIRECT=0 pnpm dev:desktop` pour le
rendu du Store ; un paquet local : `TENTACLE_JELLYFIN_DIRECT=1 pnpm build:desktop`. Chaque paquet porte `build-info.json` (dit par le
binaire : `tentacle-gpui --build-info`) — `Contents/Resources/` (macOS), à côté de `Tentacle.exe`, `usr/share/tentacle/`
(Linux) — et une reprise (`promote`) dont le binaire testé ne porte pas la valeur demandée est REFUSÉE dans `prepare`.

| Cible | Paquet | Crans |
|---|---|---|
| `macos` | UNE app universelle (arm64 HDR + MoltenVK ⊕ x86_64 SDR), signée pour le Mac App Store (`com.tentacle.mobile`), `.pkg` — chaque architecture se compile sur son runner, en même temps (`macos-slice`, `package.sh` en `TENTACLE_MAC_STAGE=slice`), puis `macos` les fusionne et signe (`assemble`) | test : TestFlight ; store : examen, mise en vente automatique |
| `windows` | MSIX x64 (`DamienROUGE.Tentacle`, la même identité qu'Electron), mise à jour par la fiche du Store ; obligatoire : plancher `microsoftStore.minVersion` | test : artefact ; store : soumission (case `mandatory` : job `windows-floor`) |
| `linux` | `.deb` (`tentacle-tv`), AppDir `.tar.gz`, AppImage si `appimagetool` est épinglé | test : pré-version ; store : Release publiée, manifeste d'Electron patché, flux signé `stable` (`linux/READY` posé le 07/12) |

Les décisions qui restent à Damien (Developer ID ou Mac App Store, mise à jour intégrée et sa clé, formats Linux) : le
rapport de la session `officiel` de la vague 4G (`DECISIONS.md`) ; les choix par défaut sont appliqués et réversibles.
Qualité : `quality.yml` › `rust` et le crochet `pre-push` jouent `apps/desktop/packaging/check.sh` à la portée du
changement (`.github/scripts/lib/rust-scope.mjs`) — la CI MORCEAU PAR MORCEAU, chacun sur sa machine, en même temps
(`check.sh --part`) : le moteur sous Linux (aucun code de Mac, et 10 à 11 Go pour le `rustc` de ses essais, plus que n'en a
un Mac de GitHub), le bureau et la mise à jour sur macOS. `rust-watch.yml` veille la chaîne et les avis de sécurité ;
Dependabot propose les montées cargo (jamais fusionnées d'office).

**Ce qui tient les durées** (27/12 ; avant : 59 à 88 min de qualité, PUIS 45 à 80 de construction) :

- **La construction n'attend plus la qualité** : `prepare` n'arrête que sur un rouge déjà connu, et rien ne se PUBLIE sans le
  vert (job `quality-gate`, ou la garde `require-quality` juste avant l'envoi ; `test/desktop-quality-gate.test.mjs` refuse un
  job qui publierait sans elle). Avec un bump (`version`), le commit et le tag partent d'abord : là, on attend le vert avant.
- **La LTO fine** (`apps/desktop/Cargo.toml`, qui dit la mesure et le prix) : la complète n'occupe qu'un cœur.
- **`tentacle-core-native` n'est qu'une `rlib`** : la `staticlib` et la `cdylib` du mobile se demandent à la construction.
- **Les caches** (`rust-cache-restore`, `rust-cache-save`) : les dépendances et `vendor/`, jamais nos crates.

## Le clone du chantier et la synchronisation

Le chantier du moteur continue dans le clone `Tentacle-Coeur` (vagues 4.5 : l'ancien web sur le moteur ; 5 : mobile et TV ;
6 : serveur). Ses retouches au web, au mobile, à la TV et au serveur n'entrent PAS ici avant leur vague. Le bureau, le moteur
et leurs outils, eux, se recopient d'un commit du clone :

```bash
node apps/desktop/packaging/official-sync.mjs --from <clone> --rev <sha> --to <worktree Tentacle-TV>          # écrit et indexe
node apps/desktop/packaging/official-sync.mjs --from <clone> --rev <sha> --to <worktree Tentacle-TV> --check  # compare, n'écrit rien
```

Le clone garde SA forme (`desktop/`, `ui/crates/`) jusqu'à la fin de la vague 4H ; le script pose chaque chemin À SA PLACE
d'ici (`apps/desktop/packaging/official-sync-paths.mjs`, essais `official-sync-paths.test.mjs`) : `core/` à la racine, le
bureau (`desktop/`) dans `apps/desktop/`, les deux crates de `ui/crates/` dans `apps/desktop/crates/`, les traductions
aplaties que le kit embarque à côté de lui (`tentacle-gpui-kit/src/i18n/generated`), et à leur place `rust-toolchain.toml`,
`rustfmt.toml`, `.cargo/config.toml`, la décision du flux de mise à jour (`.github/scripts/lib/desktop-feed*.mjs`) et deux
carnets. Il RÉÉCRIT les chemins de leurs textes (les chemins relatifs qui sortent vers la racine, les montées jusqu'à la
racine des scripts, les mentions depuis la racine, trois réécritures nommées qui doivent s'appliquer — sinon il s'arrête) ;
il DÉRIVE l'espace cargo racine (sans les copies de Blitz ni les crates de l'interface Dioxus, verrou élagué par cargo,
vérifié : aucune version ajoutée ni changée) ; il indexe sans commiter. `--check` refait tout dans un dossier jetable et
compare au HEAD : « aucun écart » prouve que la branche est exactement ce commit du clone, à ses places. **Ne retouchez donc jamais ces chemins ICI** : une retouche se fait
dans le clone (sinon la synchronisation suivante l'efface) — les icônes de `apps/desktop/packaging/icons/` aussi
(`brand/generate-icons.py`, puis la copie dans le clone). Ce qui ne vit qu'ici : `package.json`, `.gitignore`, `.github/`
(hors le flux), `.githooks/`, la doc, `brand/`.

## Repères des retours du 05/12

- **La mise à jour passe par la porte de sortie** : l'écran obligatoire et la pose ferment lecture, PiP, page qui joue et
  séance Watch Together (`tentacle-gpui-shell/src/update_ui/settle.rs`, règle pure), puis la pose sort par `exit.rs` sous
  Linux. L'avis paraît dès la lecture du flux (code `preparing`), sans attendre la copie prête.
- **Une modale sous une scène** : une modale du kit ouverte hors d'une scène plein cadre (`Chrome::Stage` : lecteur,
  bande-annonce) est suspendue — ni dessinée, ni au clavier — tant que la scène occupe la fenêtre, puis rendue avec son
  focus (`kit/components/modal_stage.rs`) ; `modal::covers` dit une modale MONTRÉE (canal de banc : `modalShown`).
- **Emoji sous Linux** : GPUI écarte toute police sans glyphe « m » (`cosmic_text_system::load_family`) ; la police
  d'emoji embarquée en porte un, muet (`tools/emoji_font.py`). Un repli de police se prouve par
  `theme/emoji_render_tests.rs` (le vrai système de texte, sans écran), jamais par `fc-list`.
- **Chat Watch Together** : la pile des bulles (`tentacle-gpui-social/src/wt/bubbles/`, quatre au plus : messages — les
  siens compris —, GIF animés par `kit::images::animated`, rafales d'emojis) ; écrire ou agir dans le chat retient les
  commandes du lecteur (`kit/playback/controls_hold.rs`) ; au-delà du débit, le moteur retient réactions et GIF
  (`watch_together/chat/outbox.rs`). Banc sans serveur : `/dev/chat` (`/bulle`, `/file`), menu DEBUG › « Bulles Watch
  Together » (`TENTACLE_WT_BUBBLES_DEMO=loop|panel`).
- **Pistes à l'ouverture** : `watchItem` remplace les pistes par défaut de Jellyfin par la résolution du serveur
  Tentacle (`accounts/library_prefs/opening.rs`, 2,5 s au plus) ; un titre gardé prend sa préférence par `localTracks`
  sur la copie de l'appareil (`tentacle_track_prefs` : photo, bibliothèques, file des gestes faits hors ligne, poussée
  au retour du réseau par `libraryPrefsSync`).

## Repères des retours du 06/12

- **La télécommande du tableau de bord** : « Sessions en direct » (Tentacle ou Jellyfin) commande le bureau qui lit. Le
  moteur traduit le canal de session (`session:command`, `session:general`, `session:message`, avec un serveur) et la
  socket du compte (`Playstate`, `GeneralCommand`, en direct) en `SessionEvent::Remote` ou `SessionEvent::AdminMessage`
  (`core/…/session/remote.rs`, portage de `useSessionRemote.ts` et `generalMessage.ts`). Le lecteur applique le geste
  par le moyeu des touches média (`tentacle-gpui-player/src/remote_control.rs`) ; le message paraît par-dessus tout
  (`tentacle-gpui-shell/src/admin_message.rs`). En direct, le bureau se dit pilotable à chaque ouverture de la socket
  (`/Sessions/Capabilities/Full`) : sans cela, Jellyfin le montre « non pilotable ».
- **Les bulles du chat Watch Together paraissent partout** dans l'app, panneau ouvert ou non (`wt/bubbles/feed.rs` › `take`).
- **Pistes : la langue primaire** — mpv lit la langue étendue des MKV (`fr-FR`, `fr-CA`), Jellyfin le code ISO (`fra`) :
  une piste de Jellyfin se relie à celle de mpv par la langue primaire (`playback/tracks/native.rs` › `canonical`),
  jamais par le code entier ; le titre gardé coupe la région comme `baseLang`. Tableau réel commun au moteur et au
  TypeScript : `core/parity/playback/tracks.realStreams.cases.json`.
- **« Reprendre » au retour du lecteur** : le moteur annonce `homeUpdate` (`continue_watching`, `watched`) quand
  Jellyfin a PRIS l'arrêt (`library/live/gesture.rs` › `tell_stop`, appelé par `reporter/run.rs`) ; la veille en direct
  démarre à la séance ouverte (`tentacle-gpui-shell/src/live_watch.rs`), pas au premier lecteur ; une rangée relue
  oublie sa clé `home.row/<clé>`. Banc : pointeur HORS de la rangée (`rail/held.rs` la fige au survol).
- **Octave, glisser un titre** : la rangée entière porte le glisser, la poignée reste ; le filet se pose du côté où le
  titre arrive (`row_drag.rs` › `lands_below`).
- **Tab dans un champ** : GPUI joue les liaisons avant les `key_down`, et `tab → FocusNext` (kit, sans contexte) passe
  avant toute liaison de contexte : une barre qui veut Tab écoute l'action `FocusNext` sur un parent du champ et rend la
  main quand il n'y a rien à prendre (`tentacle-gpui-kit/src/completion.rs`).
- **Windows, de bout en bout** : le paquet du Store est le seul canal, avec l'identité d'Electron (famille
  `DamienROUGE.Tentacle_nc896ct3kqbem`) — le passage d'Electron au bureau Rust est une mise à jour du Store, qui garde
  `LocalCache`. Le profil d'Electron (`%APPDATA%\com.tentacle.media`, rangé par Windows dans
  `…\Packages\<famille>\LocalCache\Roaming\`) est repris comme sous macOS, sans rien déchiffrer (Electron n'a jamais
  appelé `safeStorage`) : essai `profile_import/windows_tests.rs`. L'obligatoire se dit par le plancher
  `microsoftStore.minVersion` de `updates/store-versions.json` (cran store, case `mandatory`, job `windows-floor`, jamais
  baissé). Le paquet livré est une application fenêtrée (`windows_subsystem`, sans console). Rien n'a encore tourné sur
  un PC : gestes dans `A-TESTER-MISE-A-JOUR.md` et `A-TESTER-WINDOWS.md`.

## Repères de vitesse (« Mue », 24/12/2026)

Ce qui fait qu'une page n'attend pas, et comment ne pas le défaire.

- **Une page se montre à l'image qui suit le geste, toujours**, serveur lent ou non (`shell/src/navigate.rs`, demande de
  Damien du 24/12 : « le changement de page doit être réactif »). La page quittée ne tient plus l'écran : elle s'efface
  par-dessus en 120 ms (`transition.rs`), l'arrivée montre ce qu'on sait d'elle et se remplit sous nos yeux. Donc :
  - une page a TOUJOURS de quoi se dessiner sans ses données : son titre, sa barre, des squelettes à la forme de ce qui vient
    (`components::skeleton`, qui ne paraît qu'après 120 ms : une réponse rapide ne le montre jamais) ;
  - ce qui arrive ensuite ne déplace rien : la place d'une ligne qu'on attend est tenue (`banner.rs`), un nombre qu'on ne
    sait pas ne se dit pas (« 0 titre » mentirait) ;
  - ce que la page d'avant savait se remet (`arrival::hand_over`) : la fiche écrit son titre et prend ses couleurs avant de
    répondre (`detail/media/known.rs`), une personne son nom ;
  - où en est l'arrivée (données, puis images à l'écran) : `shell/src/settle.rs`. Ce verdict ne retient plus rien ; il dit
    quand la page est complète (barre d'attente, rideau d'un profil, banc). Une demande que la page ne montre pas tout de
    suite se fait sous `activity::aside`.
- **Le doigt d'abord** : une ligne de navigation (colonne, rubriques des réglages) part à l'APPUI (`route::leads`,
  `route::on_press`), une carte et un bouton au clic. Un second clic pendant le fondu change la page dessous, sans remontrer
  celle qui n'a fait que passer. Le second appui d'un double-clic sur une carte est avalé (`double_press.rs`) : il tomberait
  sur ce qui a pris sa place.
- **Garder** : `Resource::cached` (une réponse, fraîche un temps), `Resource::remembered` (ce que l'écran règle : montré tel
  qu'on l'a laissé, relu derrière), `.remembering(clé)` (une relecture par `reload` se garde aussi). `Resource::load` ne
  garde rien : la page le redemande à chaque visite ET l'attend. À réserver à ce qui ne se revoit pas.
- **Une demande en vol se partage** (`engine/flight.rs`) : même clé, même demande. Une réponse demandée avant un changement
  de compte n'entre jamais au cache.
- **Préparer** : une zone dit comment se prépare sa page (`route::on_prepare`, sous les MÊMES clés que la page), une ligne
  qui y mène se pose par `route::aimed` (60 ms de pointeur, ou l'appui). Si la page visée attend encore, chercher la demande
  oubliée : une seule de 36 octets suffit à la retenir.
- **Les images** (`images/slots.rs`) : l'écran d'abord, l'approche ensuite, ce qu'on a dépassé abandonné ; six connexions en
  HTTP/1.1, vingt-quatre demandes en HTTP/2. Une adresse ne se télécharge qu'une fois (`gates.rs`).
- **Le lancement** : AppKit et la fenêtre en font l'essentiel ; la deuxième image n'arrive qu'environ 100 ms après la
  première (macOS dit la fenêtre visible, puis lance sa source d'images). Ce qui doit se voir au lancement est donc prêt
  AVANT la fenêtre : miroir de l'accueil, colonne (`column/last.rs`), bascule d'Octave, images (`images/first_screen.rs`).
- **Mesurer** : l'horloge ment sur une machine chargée. Compter les demandes, lire `navTimes` (`reveal`, `whole`), et
  rejouer avec 80 puis 300 ms de latence : c'est là qu'une demande en série se voit.

## Repères du mouvement (nuit du 25/12/2026)

- **Quand l'app se calme** (`tentacle-gpui-shell/src/calm/`, réglage `kit/src/motion/setting.rs`) : « Réduire les animations » du
  système, ou son économie d'énergie SUR BATTERIE. Un PC fixe vit souvent au profil `power-saver` sans batterie à ménager : la
  1.60.0 y perdait toutes ses animations, et GPUI y bridait ses fenêtres à 30 images par seconde. Linux : UPower (`OnBattery`), le
  noyau en repli (`/sys/class/power_supply`, sans la pile d'une souris sans fil : `scope` = `Device`), et le portail pour le
  mouvement réduit ; Windows : `GetSystemPowerStatus`, `SPI_GETCLIENTAREAANIMATION` ; macOS : le mode vaut tel quel, comme avant.
- **Une seule réponse** : `device::reduced_motion()` et `App::reduce_motion()` disent la même chose (`setting::settle`) ; la bride des
  fenêtres suit (`App::override_power_mode`, retouche n° 7 de `vendor/gpui-pre`).
- **« Mode performances », Linux seulement, automatique d'office** (`tentacle-gpui-shell/src/power_hold/`, clé
  `tentacle_performance_mode` : absente ou `auto`, `true` toujours, `false` jamais) : l'app TIENT le profil « performance » de
  power-profiles-daemon ou de `tuned-ppd` (`HoldProfile`) tant que sa fenêtre est active, dès le lancement, et le rend quatre secondes
  après. Sur secteur quel que soit le profil du PC ; sur batterie à partir de 40 % et jusqu'à 35 %, jamais par-dessus une économie
  d'énergie. Règle pure : `rule.rs` ; ce que le fil retient : `ledger.rs`. Les deux services annoncent `ProfileReleased` AUSSI quand
  c'est l'app qui rend : seul un cookie encore tenu prouve une main. Un profil choisi à la main l'emporte jusqu'au prochain lancement,
  qu'il l'ait été profil tenu (le signal) ou l'app ailleurs (le profil du PC n'est plus celui d'avant) ; changé avec le câble, c'est
  le bureau qui suit le courant (KDE), pas une main. Un profil TuneD posé par l'utilisateur (`tuned-ppd` répond « unknown ») ne se
  recouvre pas : le service ne saurait pas le rendre.
- **Un banc ne tient jamais le profil de la machine** : `TENTACLE_BENCH_PORT` ou `TENTACLE_BACKGROUND` sans
  `DBUS_SYSTEM_BUS_ADDRESS` (un bus à lui, avec un faux service), et le mode performances ne demande rien.
- Le portail de Plasma garde l'ancienne `AnimationDurationFactor` jusqu'à la fin de la session : la clé de la norme
  (`org.freedesktop.appearance`, `reduced-motion`) l'emporte dès qu'elle existe.
- **Ce qui se referme s'éteint** (`Window::with_scene_parting`, retouche n° 8) : menu, feuille, panneau, voile, en 120 ms, sur les trois
  systèmes ; posé par `glass::surface`, rien à faire dans un écran.
- **Bancs** : `TENTACLE_REDUCE_MOTION=0|1`, `TENTACLE_POWER_MODE=low|normal`. Une main factice doit ralentir avant de s'arrêter, sinon
  l'app la croit de passage et aucune carte ne s'ouvre (`kit/src/front/rules.rs`).

## Repères de Windows (25/12/2026)

- **Vérifier sans PC** : `apps/desktop/packaging/cross/windows.sh` (mingw-w64, cible `x86_64-pc-windows-gnu`) — types et clippy
  de tout l'espace, et un vrai `.exe` qui s'ouvre sous Wine avec `GPUI_DISABLE_DIRECT_COMPOSITION=1` : moteur, pages, molette,
  clavier, barre de titre. Ni la vidéo, ni le PiP, ni le HDR (Wine n'a pas DirectComposition), ni la vraie cadence (son
  `DwmFlush` ne fait rien). Aucun job de `quality.yml` ne compile pour Windows : le jouer avant de pousser du `cfg(windows)`.
- **La plateforme de GPUI est retouchée** (`vendor/gpui-pre-windows`, ses retouches au `vendor/README.md`). Celle qui compte le
  plus : `WM_PAINT` ne sort de la file que vide, donc une tâche ou un mouvement de souris passait devant une image. Ce qui
  poste beaucoup de messages au fil de l'interface n'a plus à s'en soucier, tant qu'une tâche SEULE reste courte.
- **Un minuteur de Windows tombe tous les 15,6 ms** hors de l'app ; dans l'app, l'horloge est tenue à la milliseconde.
- **La barre de titre** est celle du système, peinte par DWM aux couleurs de la page (`tentacle-gpui-shell/src/title_bar.rs`).
- **Un nom de police** ne porte jamais un mot de style : DirectWrite lit « Condensed », « Light » ou « Bold » dans un nom de
  famille et l'en retire ; la police n'existe plus sous ce nom (`theme/fonts.rs`, un essai garde les nôtres).
- **La première lecture** se prépare une fois l'ouverture finie et l'app au calme, hors du fil de l'interface (`video/warm.rs`) : libmpv
  y pèse 96 Mo, et l'antivirus la relit.
- Ce qu'un vrai PC doit encore dire : `apps/desktop/packaging/A-TESTER-WINDOWS.md`.
## Repères de mémoire (25/12/2026)

La 1.60 montait au défilement là où la 1.52 redescendait. Ni une fuite, ni le cache des images (borné, il l'est resté) :
ce que chaque titre, chaque logo et chaque fil de travail gardait. Mesurer : `bench/mem_defile.py`, `bench/heap_trace.py`.

- **Le catalogue fait la mesure.** Avec 124 films, les deux versions finissaient au repos au même niveau ; avec
  2 480 films à vingt-sept pistes, 217 Mo contre 117. Rangée par couleur, une bibliothèque est lue EN ENTIER dès son
  ouverture (`library/rest.rs`) : le poids d'un titre se paie autant de fois qu'elle en a. Une carte ne porte donc que ce
  qu'elle montre (`browse/src/light.rs`), et ce qu'on ajoute à `TitleCard` se met dans une boîte (`Box`) s'il ne sert
  qu'à la carte survolée.
- **Une grille gardée se REPREND, elle ne se copie pas** (`library/memory.rs`, `take`) : la page qui la remontre la tient
  seule, et la remet en partant. Quatre au plus, trois mille titres en tout.
- **Une image peinte n'a plus rien à faire en mémoire vive** : la carte graphique l'a (`images/ghost.rs`). Le cache le fait
  pour les siennes ; qui tient une `Arc<RenderImage>` ailleurs appelle `images::painted` après l'avoir peinte. Les logos
  des titres l'avaient oublié : 22 Mo après un défilement de l'accueil.
- **Préparer n'est pas garder** : `images::warm` met sur le disque ; en mémoire, l'image préparée part après dix
  secondes. Une page quittée garde trente secondes ce qu'elle a PEINT, pas ce qu'elle a chargé à l'approche. Un logo tiré
  pour une carte qu'on ne fait que traverser : les trois derniers seulement (`title_logo/store.rs`).
- **Le tas** : mimalloc range par taille et par FIL. Vingt-six fils, des affiches encodées de 64 à 256 Kio : 42 Mo vivants
  en occupaient 92. Sous Linux, un bloc va droit au système dès 64 Kio (`big_alloc.rs`).
- **Compter anonyme + échange.** Sur un poste chargé, le noyau pousse 40 Mo en échange d'un coup : l'anonyme seul
  « redescend » sans que rien ne soit rendu. Jamais aux deux premiers lancements d'un binaire : le pilote y
  compile ses shaders, 15 Mo de plus pour toute la séance.

## Repères de fluidité sous Linux (25/12/2026)

- **Le budget** : à 240 Hz, une image a 4,2 ms de fil d'interface. La carte graphique n'est jamais en cause (0,2 ms par image
  en 3840 × 2160). Une page qui se REFAIT coûte 5 à 12 ms ; une page portée (`carry::pane`), 1 à 2.
- **Qui réveille ma page ?** `{"op":"frames"}` rend `wakes` : chaque réveil avec la ligne de code qui le demande, chaque vue
  portée refaite avec sa raison. À lire avant tout profil. `screen` (temps de carte, images manquées, heure d'arrivée) vaut
  maintenant sous Linux comme sous macOS.
- **Ce qui défait une page portée** : un `never_carry` posé par UN enfant (préférer `carry::bound` : la page se refait quand il
  change de côté, pas à chaque image) ; un `request_animation_frame` pour un fondu ou une entrée (préférer `motion::timed`,
  ou `motion::mover` : le mouvement se joue dans la scène) ; un `Input` de `gpui-base` nu (`ThemedInput`, `Field`).
- **Les cartes** ne sont portées qu'« au repos » (`cards/away.rs` › `at_rest`) : une condition toujours fausse, et toute grille
  se redessine en entier. Un essai la garde (`cards/view_tests.rs`).
- **Hors de vue, jamais tout dans la même image** : une ligne de grille se construit quatre cartes par image
  (`near::may_build`), ses affiches se demandent trois par image (`images/calls.rs`). Sous les yeux, tout de suite.
- **La molette** : un cran glisse (`vendor/gpui-pre`, retouche n° 9), en fractions de ligne sur une quarantaine d'images. Ce qui
  compte des crans lit `wheel::notches(event, window)`, jamais `event.delta`.
- **Une fenêtre visible mais inactive** garde la cadence de l'écran sous Linux (`main_window.rs`) : cachée, le compositeur ne
  lui demande plus d'image.
## Repères des titres à la demande (25/12/2026)

Un titre « à la demande » est gardé ou recommandé, pas encore sur le serveur : son identifiant est une clé TMDB (« movie:603 »).

- **Ma liste et Mes favoris les mêlent aux autres** : le moteur les y range avant filtres et tris (`library/absent/`), la page
  les dessine (`tentacle-gpui-browse/src/lists/absent.rs`, le filtre `presence.rs`, retenu par liste sur l'appareil :
  `tentacle_watchlist_presence`, `tentacle_favorites_presence`). Sans extension qui sache demander, il n'y en a pas (D-45).
- **D'où viennent leur nom et leur affiche** : du serveur (`watchlist.pendingTitles`, 1.60) ; d'un serveur d'avant, qui n'en
  donne que les clés, de ce que l'appareil a retenu (`tentacle_absent_titles`), puis d'une recherche en fond (`resolve.rs`).
- **« Aucun » ne se dit que si le serveur a répondu** : 503 `rights-unavailable` ou coupure, la page garde ce qu'elle savait ou dit
  qu'elle ne sait pas (`unread`), et relit seule.
- **Une seule mémoire de ces titres** (`tentacle-gpui-browse/src/titles/`) : `store` (états, droits), `marks` (Ma liste, J'aime : une
  écriture à la fois par marque, la dernière volonté gagne), `live` (les demandes, relues toutes les 10 s tant qu'une avance et
  qu'une page en montre). La réponse à une demande n'a ni page ni résumé : ceux d'avant se gardent (`after_request`).
- Mêmes mots et mêmes icônes qu'un titre présent, sur la carte, au clic droit et dans la scène de « Pour vous ».

## Ce qui n'est PAS fait (29/11/2026)

- **Linux : la vidéo sous Wayland en DÉVELOPPEMENT seulement** (02/12/2026, Bazzite, KDE Plasma Wayland, NVIDIA) — une
  sous-surface sous celle de la fenêtre, où mpv dessine par le contexte `wlhostvk` de la libmpv du fork
  (`tentacle-gpui-player`, `video/surface/linux_wayland.rs`, repris du bureau Rust d'avant). Elle exige la chaîne du fork
  (`apps/desktop/packaging/linux/deps.sh`, dans un conteneur Fedora ; `run.sh` la charge depuis
  `~/.cache/tentacle-desktop/deps/linux-<arch>/prefix`) ; une libmpv de distribution n'a pas `wlhostvk` : pas de vidéo.
  Banc du lecteur (`player_bench`) : `play` 11 cas sur 11, `hdr` 13 sur 13 — mire HDR10 4K décodée par VA-API, sortie de
  mpv en PQ / BT.2020 sur une chaîne 10 bits avec ses métadonnées (à l'œil sur l'écran HDR : à confirmer).
  ⚠️ **Défaut du pilote NVIDIA** (570 → 620 au moins) : détruire une VkInstance qui a présenté sous Wayland invalide
  une table commune au processus, et GPUI plantait à l'image suivante (fermer une lecture = segfault) — d'où le
  correctif mpv `0005` : l'instance de `wlhostvk` est créée une fois et JAMAIS détruite ; et l'app sort par `_exit`
  (`tentacle-gpui/src/main.rs`) — les destructeurs du pilote plantaient sous un fil de mpv encore vivant.
  **PiP** (05/12, demande de Damien) : un seul mode, ancré DANS la fenêtre de l'app — ni bouton d'ancrage ni
  superposition `layer-shell` ; la carte se pose où on la lâche, garde son écart au bord le plus proche quand la fenêtre
  change (`tentacle_pip_docked_place`, règles pures `pip/docked_place.rs`) et ne déborde jamais (`docked::fit`).
  **X11** (06/12) : la vidéo y est PEINTE par GPUI — mpv rend par son API de rendu OpenGL dans une texture RGBA8 (jamais
  RGB8 : noire sous Mesa) d'un contexte EGL sans fenêtre, sinon par son rendu logiciel (jamais d'OpenGL logiciel),
  `video/surface/linux_render.rs` ; SDR ; le PiP y est une carte dans la page (`pip/inpage.rs`). Mesuré : une image 1080p
  coûte 0,5 ms en OpenGL contre 14,6 ms en logiciel, une 4K HDR ramenée en SDR 4,4 ms. Le code X11 de mpv est GPL :
  `-Dx11` reste coupé (`deps.sh`). L'interface sous X11 et le paquet sont éprouvés par `apps/desktop/bench/x11/` (Xwayland
  d'un KWin virtuel, Xvfb : openbox, xfwm4, sans gestionnaire, 96/144/192 dpi) et `apps/desktop/packaging/linux/distro-matrix.sh`
  (conteneurs neufs, X11 et Wayland, AppImage et `.deb` : vert sur Ubuntu 22.04/24.04/25.10, Debian 12/13, Fedora 43/44,
  Arch, Tumbleweed) ; plancher glibc 2.35 depuis que la chaîne se construit dans Ubuntu 22.04 (06/12 : meson par pip,
  GCC 12, mpv sans sortie PipeWire — le son par PulseAudio), en dessous `AppRun` s'arrête en le disant. Sous X11 avec le
  Vulkan LOGICIEL d'un vieux Mesa (lavapipe 22-23 : Ubuntu 22.04, Debian 12), la fenêtre de GPUI reste noire — paquet
  d'avant compris ; `vkcube` s'y dessine : à voir sur une vraie carte. Linux est livré au store depuis la 1.50.0
  (`apps/desktop/packaging/linux/READY`, posé le 07/12).
- **Windows** : construit et empaqueté dans la vague 4D (machine virtuelle), jamais lancé sur une vraie machine
  (`apps/desktop/packaging/A-TESTER-WINDOWS.md`).
- **Mac Intel** : la tranche x86_64 de l'app universelle n'a jamais tourné sur un vrai Mac Intel
  (`apps/desktop/packaging/macos/A-TESTER-MAC-INTEL.md`).
- **`desktop.yml`** n'a jamais tourné : validé hors ligne seulement. Le premier passage se fait au cran `build`.
- **La parité TypeScript du moteur** (`core/tools/check.sh` : `packages/core`, types générés) reste au clone jusqu'à la vague 4.5.
