# Les mises à jour du bureau Rust (session `maj`, 14/11/2026)

Le bureau Rust lit un flux SIGNÉ, à part. L'ancien bureau Electron, lui, lit toujours
`updates/store-versions.json` (non signé, sans niveau) : on n'y touche pas, rien n'y devient
obligatoire. Sans flux ni clé publique COMPILÉS, le moteur de mise à jour est éteint : aucun
accès réseau.

## Ce que voit l'utilisateur

| Niveau (mot du manifeste) | Ce que fait l'app | Ce qu'il voit |
|---|---|---|
| **Normale** (`minor`) | télécharge, vérifie, prépare en fond ; se pose à la fermeture | un avis discret, **une fois par version**, jamais pendant une lecture : « Mettre à jour » ou « Plus tard » |
| **Importante** (`major`, ou une normale qui traverse une importante jamais reçue : `majorSince`) | idem | un avis qui **insiste** : « Plus tard » le remet à 24 h, rien ne le fait taire |
| **Obligatoire** (`critical`, ou version courante sous le plancher `minVersion`) | idem, tout de suite | un **écran plein**, sans échappatoire (pointeur et clavier retenus, lecture mise en pause), la raison écrite dans le manifeste, « Mettre à jour » |
| Réglage « Ne plus m'informer des mises à jour » (cet appareil) | — | tait les **normales** seulement ; elles se posent quand même à la fermeture, et restent trouvables : À propos › « Rechercher une mise à jour » |
| La nouvelle version ne démarre pas | retour à l'ancienne copie | « Mise à jour annulée », plus jamais reproposée |

**Jamais de blocage** : sans réseau ; sur un flux illisible, mal signé ou rejoué ; sans archive
pour cet appareil ; pour une version revenue en arrière ; après un téléchargement qui échoue
(avis sans blocage jusqu'à ce qu'elle soit prête) ; tant que la boutique ne SERT pas une version
qui lève le blocage. Le verdict « obligatoire » ne se retient pas d'un lancement à l'autre : il
renaît du flux relu en ligne.

**Une lecture retient les avis** : le lecteur vidéo, et une écoute d'Octave, chacun par son signal
(`SetPlaying { on, music }`) ; sous l'écran plein, la lecture est mise en pause.

**« Mettre à jour » redémarre vraiment** : l'app pose la copie préparée, se relance avec ses
options et revient sur l'écran où l'on était (`--resume-route` ; jamais une lecture).

## Qui fait quoi

| Où | Quoi |
|---|---|
| `core/crates/tentacle-core/src/app_update/` | LA règle, pure (`rule.rs`) ; la lecture du manifeste (`manifest.rs`) ; ce que l'appareil retient (`memory.rs`, clés `tentacle_app_update`, `tentacle_app_update_quiet`) ; l'état d'un lancement, la vue, les gestes. Essais par cas, par la porte, et balayage de propriétés (`tests/`) |
| `apps/desktop/crates/tentacle-updater/` | le SYSTÈME, sans interface ni moteur : enveloppe ed25519, préparation, contrôles, échange atomique, période d'essai, assistant `tentacle-update`, binaire de relecture `tentacle-update-verify` |
| `ui/crates/tentacle-desktop/src/update/` | le PILOTE : flux compilé et réseau, canal de l'installation, pose et relance, banc par fichiers |
| `ui/crates/tentacle-screens-ensemble/src/app_update/` | les écrans : avis, écran plein, `/about` — avis et écran plein dans la PEAU de la surcouche de l'app CEF (`skin.rs` : encres opaques, les mêmes en thème clair et sombre) |
| `.github/scripts/lib/desktop-feed*.mjs` | la décision de ce que la CI publie (voir `CI-PROPOSITION.md`) |

Trois constantes d'une ligne, à trancher par Damien (`app_update/rule.rs`) :
`NORMAL_INFORMS_BY_DEFAULT` (une normale informe ; `false` : silencieuse comme sous CEF),
`QUIET_NORMAL_INSTALLS_ON_QUIT` (réglage allumé, la normale se pose quand même à la fermeture),
`MANDATORY_BLOCKS_WITHOUT_SELF_REPLACE` (paquet ou dossier protégé : l'obligatoire bloque et dit comment).

## Le flux

Un fichier JSON en https, une enveloppe : `{ "format": 1, "keyId": "…", "manifest": "<texte JSON>",
"signature": "<base64>" }` — signature ed25519 sur les octets du champ `manifest`. Le manifeste :

```json
{ "version": "1.51.0", "channel": "stable", "severity": "minor|major|critical",
  "minVersion": "1.50.0", "majorSince": "1.50.2", "issuedAt": 1793800000,
  "notes": { "fr": "…", "en": "…" }, "reason": { "fr": "…", "en": "…" },
  "notesUrl": "https://…", "downloadUrl": "https://…",
  "assets": { "macos-arm64": { "url": "https://…", "sha256": "…", "size": 1 } },
  "stores": { "mac-app-store": { "version": "1.51.0", "url": "https://apps.apple.com/…" } } }
```

Clés d'archive : `macos-arm64`, `macos-x86_64`, `linux-x86_64-appimage`, `linux-arm64-appimage`,
`linux-x86_64-deb|rpm|pacman`, `windows-x86_64-zip`, `windows-arm64-zip`. Boutiques :
`mac-app-store`, `microsoft-store` — leur entrée n'entre au flux qu'une fois la version servie.

**Compatibilité, figée à la première livraison** : un champ inconnu est ignoré ; un niveau
inconnu ou absent se lit NORMAL. Refusés (rien ne change, rien ne bloque) : enveloppe ou
manifeste mal formés, signature fausse, clé inconnue, version ou plancher illisibles,
`majorSince` après la version, archive ou boutique mal formées ; manifeste plus ancien
(`issuedAt`) que le dernier accepté ; autre canal ; URL d'archive non https (http seulement vers
la boucle locale, face à un flux lui-même local).

À la compilation : `TENTACLE_UPDATE_FEED` (https), `TENTACLE_UPDATE_PUBLIC_KEYS=id:base64[,…]`
(rotation), `TENTACLE_UPDATE_CHANNEL` (défaut `stable`), `TENTACLE_UPDATE_MANAGED_BY`
(`mac-app-store`, `microsoft-store`, `deb`, `rpm`, `pacman` ; absent : l'app se remplace).
La clé de TEST (`TENTACLE_UPDATE_TEST_PUBKEY`) n'est acceptée que face à un flux en boucle
locale, et un flux local n'accepte qu'elle.

## Les canaux

| Canal | Le bouton | Une obligatoire bloque |
|---|---|---|
| hors boutique (paquet `.app` signé, AppImage, dossier par utilisateur de Windows) | télécharge, vérifie, remplace, relance | dès qu'elle peut s'installer |
| boutique (Mac App Store, Microsoft Store) | ouvre la fiche, et le dit | seulement si la boutique SERT une version qui lève le blocage |
| gestionnaire de paquets (deb, rpm, pacman) | dit comment, ouvre la page de téléchargement | si le paquet existe au flux |
| impossible ici (dossier protégé, image disque, app « transloquée ») | dit comment, ouvre la page de téléchargement | si l'archive existe au flux |

## Sur l'appareil

`<données>/update/` : `probation.json` (période d'essai), `helper.log`, la copie de l'assistant,
l'archive en cours. La nouvelle copie se prépare À CÔTÉ de l'app (`.Tentacle.app.update/`, même
volume) ; l'ancienne attend en `.Tentacle.app.previous` le temps de l'essai.

1. Téléchargement (taille SIGNÉE : un hôte qui en envoie plus est coupé), SHA-256.
2. Préparation : extraction, puis contrôles — macOS : même identifiant, version attendue, macOS
   minimum, architecture de la MACHINE (un paquet Intel traduit par Rosetta prend `macos-arm64`
   et redevient natif), signature valide et même équipe ; Linux : empreinte signée ; Windows :
   l'exécutable et l'assistant signés (Authenticode) par le même éditeur que l'app en cours.
3. L'assistant (`tentacle-update`, copié hors de ce qu'il remplace, sa propre session) attend la
   fin de l'app, RECONTRÔLE la copie, échange (atomique : `renamex_np`, `renameat2` ; sinon deux
   `rename` avec remise en place), note la période d'essai, relance.
4. La nouvelle version se déclare en bonne santé 10 s après son ouverture : l'ancienne copie est
   effacée. Morte avant (code non nul) : l'assistant remet l'ancienne et la relance. Après une
   pose à la fermeture, l'app compte ses lancements ratés (3 → retour arrière).

## Prouvé, non éprouvé

Voir le rapport de la session (`NOTES/maj/rapport.md`) : le tableau OS × canal.

## Commandes

```bash
core/tools/heavy.sh cargo test -p tentacle-core app_update::    # la règle, la porte, le balayage
core/tools/heavy.sh cargo test -p tentacle-updater               # enveloppe, échange, assistant
node --test .github/scripts/test/desktop-feed.test.mjs           # la décision de la CI
node ui/crates/tentacle-desktop/packaging/update-bench/bench.mjs prepare      # macOS : paquets de banc
node ui/crates/tentacle-desktop/packaging/update-bench/bench.mjs run          # macOS : les parcours réels
node ui/crates/tentacle-desktop/packaging/update-bench/bench.mjs look --out <dossier jetable>   # les écrans face à la référence CEF
node ui/crates/tentacle-desktop/packaging/update-bench/bench.mjs gestures     # clic réel, clavier de l'écran plein, lecteur
ui/crates/tentacle-desktop/packaging/update-bench/linux/run.sh                # Linux : l'assistant en conteneur
```
