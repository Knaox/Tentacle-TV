# Les mises à jour du bureau (bureau GPUI ; sessions `maj` du 14/11 et du 03/12/2026)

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
| « Mettre à jour », copie déjà prête | la pose est immédiate (moins d'une seconde) | l'avis MONTRE d'abord l'installation, 1,2 s : l'anneau dans le bouton (« Mise à jour en cours… »), « Installation de Tentacle X… L'application redémarre dans un instant. » — sans cela l'app redémarrait sans un mot |
| Premier lancement du paquet posé | — | « Mise à jour installée — Vous utilisez maintenant Tentacle 1.50.0 (build N). », dix secondes, avec sa croix ; jamais par-dessus une lecture |
| « À propos » | — | « Version 1.50.0 (build N) » dès que le paquet porte un build ; section « Mises à jour » : l'état (à jour, disponible, hors ligne…), « Rechercher une mise à jour », l'anneau pendant la recherche et l'avancement pendant le téléchargement |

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
| `apps/desktop/crates/tentacle-gpui-shell/src/update/` | le PILOTE : flux compilé et réseau, canal de l'installation, numéro de build compilé, pose et relance, banc par fichiers |
| `apps/desktop/crates/tentacle-gpui-shell/src/update_ui/` | les écrans : avis, écran plein — dans la PEAU de la surcouche de l'app CEF (`skin.rs` : encres opaques, les mêmes en thème clair et sombre) ; l'installation montrée au clic (`mod.rs`, `APPLY_SHOWN`) et « Mise à jour installée » (`installed.rs`) ; « À propos » : `tentacle-gpui-accounts` `help/about_updates.rs` |
| `apps/desktop/crates/tentacle-gpui-shell/src/update/fresh.rs` | ce lancement suit-il une mise à jour ? La période d'essai que l'assistant vient d'ouvrir (app qui se remplace), ou le dernier paquet retenu sur l'appareil (`tentacle_app_last_run` : boutique, gestionnaire de paquets) — les trois systèmes ; un binaire de développement ne retient ni n'annonce rien |
| `.github/scripts/lib/desktop-feed*.mjs` | la décision de ce que la CI publie ; `desktop-feed-dev.mjs` : le cran dev (voir `CI-PROPOSITION.md`) |
| `apps/desktop/packaging/update-bench/` | le banc de bout en bout sous Linux (deux paquets, flux local, six parcours) |

Trois constantes d'une ligne, à trancher par Damien (`app_update/rule.rs`) :
`NORMAL_INFORMS_BY_DEFAULT` (une normale informe ; `false` : silencieuse comme sous CEF),
`QUIET_NORMAL_INSTALLS_ON_QUIT` (réglage allumé, la normale se pose quand même à la fermeture),
`MANDATORY_BLOCKS_WITHOUT_SELF_REPLACE` (paquet ou dossier protégé : l'obligatoire bloque et dit comment).

## Le flux

Un fichier JSON en https, une enveloppe : `{ "format": 1, "keyId": "…", "manifest": "<texte JSON>",
"signature": "<base64>" }` — signature ed25519 sur les octets du champ `manifest`. Le manifeste :

```json
{ "version": "1.51.0", "build": 1538123, "channel": "stable", "severity": "minor|major|critical",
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
(`mac-app-store`, `microsoft-store`, `deb`, `rpm`, `pacman` ; absent ou vide : l'app se remplace —
sous Linux, l'EXÉCUTION prime, voir « Linux : un binaire, quatre formats »),
`TENTACLE_PACKAGE_BUILD` (le numéro de build, le même que le CFBundleVersion de macOS).
La clé de TEST (`TENTACLE_UPDATE_TEST_PUBKEY`) n'est acceptée que face à un flux en boucle
locale, et un flux local n'accepte qu'elle.

## Le canal de développement (`dev`) : le build compte

Un paquet de développement ne change PAS de version : seul son numéro de build monte (minutes
depuis le 2024-01-01, posé par la CI). Sur le canal `dev` SEULEMENT (`TENTACLE_UPDATE_CHANNEL=dev`),
la règle lit le champ `build` du manifeste et le build compilé dans l'app :

- même version, build SUPÉRIEUR → une mise à jour **normale** — **obligatoire** seulement sous le
  PLANCHER DES BUILDS signé (`minBuild`, ci-dessous) ; `severity` et `minVersion` ne parlent que d'une version ;
- même version, build égal, inférieur ou absent → rien ; une version plus récente → la règle de toujours ;
- la sortie se NOMME « 1.50.0+1538123 » partout où l'appareil la retient (avis déjà vu, sortie
  revenue en arrière, copie préparée, `probation.json`) : un build qui n'a pas démarré n'est plus
  proposé, le suivant l'est. L'avis montre ce nom (« À propos » garde la version seule).

Sur `stable` et `beta`, le build n'est jamais lu, et une sortie garde son nom d'avant (« 1.51.0 »).
Une boutique a ses propres builds : celui de l'ARCHIVE n'y compte jamais — seulement celui que son entrée
du flux dit servir (TestFlight, ci-dessous). Le flux `dev` se relit toutes les 30 min (6 h ailleurs :
`release::check_every_secs`).

**macOS, builds TestFlight (04/12, K-13)** : le paquet du cran `dev` est compilé AVEC le flux `dev`
(`MANAGED_BY=mac-app-store`) ; la CI y écrit `stores.testflight { version, build }` une fois le build
traité ET distribué. L'app tranche à l'EXÉCUTION par son reçu (`Contents/_MASReceipt/receipt`, attribut 0,
`tentacle-updater::receipt` ; règle : `tentacle-core` `app_update/store_origin.rs`) :

| Reçu | Installation | Ce qu'elle lit, ce qu'elle montre |
|---|---|---|
| « ProductionSandbox » (TestFlight), ou aucun (paquet posé à la main) | build de TEST | le build que TestFlight sert ; avis « Nouveau build de test : Tentacle X (build N) », « Ouvrir TestFlight » (`itms-beta://beta.itunes.apple.com/v1/app/6760205634`) et « Installer la version App Store » (la fiche) |
| « Production », ou illisible | App Store | la liste publique des boutiques, JAMAIS le flux `dev` ni un mot de TestFlight — même pour un binaire de dev repris par `promote` |

L'app ne s'installe jamais elle-même sous macOS. Hors du canal `dev`, rien ne change.
Ce que l'app porte se lit par `tentacle-gpui --build-info` (`"build"`, `"updateChannel"`), recopié
dans `build-info.json` de chaque paquet.

**Relancer un run du cran `dev` (« Re-run failed jobs », 11/12)** : un système qui a échoué (macOS
annulé faute de runner, le 10/12, build 1547837) laisse le flux publié par l'autre seul. La relance
du MÊME build complète le flux en service : même version, même niveau, chaque archive reprise à
l'identique (adresse, empreinte, taille), et quelque chose en plus — l'entrée `stores.testflight`,
ou l'archive d'une autre cible (`completionProblems`, `lib/desktop-feed-dev.mjs`). Refusés : un
build plus petit, une relance qui n'ajoute rien, un même build qui retire ou change une archive
déjà publiée. « Re-run failed jobs » garde le build de `prepare` et reprend l'AppImage de
l'artefact du run ; « Re-run all jobs » repart de `prepare` : un nouveau build, tout se reconstruit.

**Build OBLIGATOIRE (L-15, vague 4L)** : `desktop.yml` cran `dev`, case `mandatory`. Le flux signe
alors `minBuild` = ce build — à la racine pour l'archive de Linux, dans `stores.testflight` pour macOS,
SEULEMENT pour ce que le run livre —, `severity: critical` et une raison fixe (FR/EN,
`DEV_MANDATORY_REASON`). Un appareil dont le build est en dessous (connu, > 0) voit l'écran plein :
Linux prépare et installe, TestFlight montre « Ouvrir TestFlight » ; l'App Store n'en sait rien. Les
livraisons normales suivantes REPORTENT les planchers (jamais baissés) : un appareil qui a manqué le
build obligatoire reste bloqué jusqu'à le dépasser. La relecture du run attend `block`, plus `propose`.
Hors du cran `dev`, la case est refusée (aucun flux signé n'y est publié). ⚠️ Une app d'AVANT L-15
(build ≤ 1538301) ignore `minBuild` : elle n'y lit qu'une normale (Linux la pose quand même à la fermeture).

**OBLIGATOIRE au cran store (Windows le 06/12, axe `win-maj` ; Mac et Linux le 25/12)** : la case `mandatory` y vaut
pour chaque système livré. Une boutique (Microsoft Store, Mac App Store) n'a pas de flux signé : son installation lit
la liste publique `updates/store-versions.json`, bloc `microsoftStore` ou `macAppStore`
(au lancement, puis toutes les 6 h, et par « Rechercher une mise à jour »). Dès la soumission acceptée, les
jobs `windows-floor` et `mac-floor` y posent `minVersion` = cette version (repris de `main`, jamais baissé —
`lib/store-floor.mjs`). Linux : le flux signé `stable.json` porte le même plancher (`release-feed`,
`desktop-feed-release.mjs decide --mandatory`), avec sa raison (`RELEASE_MANDATORY_REASON`), dès sa publication.
L'app ne bloque qu'une fois le Store SERVANT cette version (le veilleur `store-watch.yml` change
`version` à la mise en ligne) : écran plein, lecture, PiP et séance fermés (`update_ui/settle.rs`, les
portes des trois systèmes), « Ouvrir la boutique » ouvre la fiche — l'app ne s'installe pas
elle-même. Les livraisons normales suivantes gardent le plancher. Refusée aux crans build et test. Un plancher
de boutique posé par erreur se retire à la main dans `updates/store-versions.json` sur `main` ; celui de Linux est
SIGNÉ, il demande une livraison. ⚠️ Electron (≤ 1.49)
ignore tout « obligatoire » : il ne montre que son avis.

Le flux `dev` vit dans une Release ROULANTE du dépôt, `desktop-dev` (pré-version, jamais « latest ») :
`https://github.com/Knaox/Tentacle-TV/releases/download/desktop-dev/dev.json`, à côté des AppImage
des trois derniers builds. Publié par le cran `dev` de `desktop.yml` (`CI-PROPOSITION.md`, § 7).

## Linux : un binaire, quatre formats ; les flux `beta` et `stable` (07/12)

Le paquet Linux ne compile plus son canal géré. L'app le lit À L'EXÉCUTION
(`tentacle-gpui-shell/src/update/channel.rs` › `linux_managed`, règle pure) :

| Ce que voit l'app | Canal | Clé d'archive |
|---|---|---|
| `$APPIMAGE` posé | elle se remplace (même compilée `deb`, comme les paquets d'avant le 07/12) | `linux-x86_64-appimage` |
| sinon `<exécutable>/../share/tentacle/managed-by` = `deb`, `rpm` ou `pacman` (`/opt/tentacle-tv/usr/share/tentacle/managed-by`, posé par chaque paquet) | gestionnaire de paquets : l'écran dit comment | `linux-x86_64-<format>` |
| sinon | la valeur compilée (`TENTACLE_UPDATE_MANAGED_BY`) ; vide : ce que l'installation permet | idem |

Un fichier illisible ou un mot inconnu ne compte pas. macOS et Windows gardent la valeur compilée.

**Les flux.** `desktop.yml` compile Linux sur `beta` au cran test et sur `stable` au cran store,
adresse `<TENTACLE_UPDATE_FEED_BASE>/<canal>.json` (`update-defaults.env`), et publie
`updates/desktop/<canal>.json` sur `main` EN DERNIER (job `release-feed`) : chaque format de la
Release (AppImage, deb, rpm, pacman), niveau normal, plancher reporté, relu par
`tentacle-update-verify`, archives retéléchargées. Au cran store, Linux se RECONSTRUIT (jamais repris
du cran test : son binaire lit `beta`), et `beta.json` suit la stable avec les mêmes archives, sauf si
la bêta est déjà en avance (28/12). Une installation bêta retient son canal : elle y reste sous le
paquet de la stable. Détail : `CI-PROPOSITION.md`, § 8.

## La clé (gestes de Damien)

La clé du flux dev, en service, signe aussi `beta` et `stable` (07/12). Sans clé, le moteur est
ÉTEINT dans tout paquet, et les crans dev, test et store refusent Linux avant le moindre build.

1. **Générer** la paire, sur ta machine, hors du dépôt (la privée ne se copie nulle part ailleurs) :

```bash
openssl genpkey -algorithm ed25519 -out ~/tentacle-update-2026.pem
```

2. **La moitié publique**, telle que l'app la compile (32 octets en base64) :

```bash
openssl pkey -in ~/tentacle-update-2026.pem -pubout -outform DER | tail -c 32 | base64
```

3. **Le secret** du dépôt (la clé privée, PEM PKCS#8) :

```bash
gh secret set TENTACLE_UPDATE_SIGNING_KEY --repo Knaox/Tentacle-TV < ~/tentacle-update-2026.pem
```

4. **La variable** du dépôt (publique : `identifiant:base64`, plusieurs séparées par une virgule) :

```bash
gh variable set TENTACLE_UPDATE_PUBLIC_KEYS --repo Knaox/Tentacle-TV --body "tentacle-2026:<base64 de l'étape 2>"
```

5. **Garder** `~/tentacle-update-2026.pem` hors ligne (gestionnaire de mots de passe, clé USB) : une clé
   perdue sans relève = plus aucune mise à jour pour les apps déjà installées.

L'identifiant de la clé qui signe se DÉDUIT du secret (celle des clés publiques dont il est la moitié
privée) : pas de variable de plus. Le pré-vol refuse un secret qui ne correspond à aucune clé publique.

**Rotation** (clé compromise, ou relève) : générer la nouvelle paire ; AJOUTER sa moitié publique à
la variable (`tentacle-2026:…,tentacle-2027:…`) ; livrer une version — les apps qui la reçoivent
connaissent alors les deux clés ; seulement ensuite, remplacer le secret par la nouvelle clé privée.
Retirer l'ancienne de la variable quand plus aucune app en service ne dépend d'elle. Sur le canal
dev, après un changement de secret, le flux en service (signé par l'ancienne clé) ne s'ouvre plus
que si l'ancienne clé publique est encore dans la variable — sinon retirer l'asset `dev.json` de la
Release `desktop-dev` à la main.

Conseil de la première session : compiler DEUX clés dès la première livraison stable (une en
service, une de secours gardée hors ligne). Pour le canal dev seul, une clé suffit pour commencer.

## Les canaux

| Canal | Le bouton | Une obligatoire bloque |
|---|---|---|
| hors boutique (paquet `.app` signé, AppImage, dossier par utilisateur de Windows) | télécharge, vérifie, remplace, relance | dès qu'elle peut s'installer |
| boutique (Mac App Store, Microsoft Store) | ouvre la fiche, et le dit | seulement si la boutique SERT une version qui lève le blocage |
| gestionnaire de paquets (deb, rpm, pacman ; sous Linux, lu à l'exécution : fichier `managed-by`) | dit comment, ouvre la page de téléchargement | si le paquet existe au flux |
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

Linux (AppImage, canal `dev`) : les six parcours du banc local (`update-bench/linux.sh`), journaux à
l'appui dans le rapport de la session du 03/12. Flux `beta` / `stable` (07/12) : décision, signature,
relecture et comparaison des archives éprouvées hors ligne seulement
(`test/desktop-feed-release.test.mjs`) ; le job `release-feed` n'a jamais tourné. macOS, Windows,
paquets signés, vraie CI : voir `A-TESTER-MISE-A-JOUR.md`.

## Commandes

```bash
core/tools/heavy.sh cargo test -p tentacle-core app_update::    # la règle, la porte, les deux balayages
core/tools/heavy.sh cargo test -p tentacle-updater               # enveloppe, échange, assistant
node --test .github/scripts/test/desktop-feed.test.mjs .github/scripts/test/desktop-feed-dev.test.mjs .github/scripts/test/desktop-feed-testflight.test.mjs .github/scripts/test/desktop-feed-dev-mandatory.test.mjs .github/scripts/test/desktop-feed-dev-rerun.test.mjs .github/scripts/test/desktop-feed-release.test.mjs   # la décision de la CI
TENTACLE_TEST_RECEIPT=<reçu> TENTACLE_TEST_RECEIPT_SAYS=ProductionSandbox core/tools/heavy.sh cargo test -p tentacle-updater receipt::   # un VRAI reçu, en lecture
CARGO_TARGET_DIR=<le tien> bash apps/desktop/packaging/update-bench/linux.sh all   # Linux : de A à Z, en local
```
