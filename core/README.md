# Le cœur de Tentacle TV

Le moteur de comportement de Tentacle TV, en Rust : **un seul endroit décide**, les clients
affichent. Le même cœur tourne dans le mobile et la TV (bibliothèque native derrière React
Native), dans le web (WebAssembly, dans un Worker), et pourra être chargé par le serveur
(WebAssembly dans Node).

## Ce qu'il y a ici

```
core/crates/tentacle-core/         règles, état, accès aux données — ne sait RIEN de son hôte
  src/door/                        la porte : démarrer, intention → réponse, évènements
  src/context.rs                   ce que les domaines partagent — une poignée (`CoreContext`)
  src/host/                        ce que l'hôte prête (des traits) : réseau, sockets, horloge, minuterie,
                                   tâches de fond, hasard, services de la plateforme ; `testing` : les doublures
  src/net/                         au-dessus du transport : politique réseau, échelle de reprises, adresses
  src/jellyfin/                    le client Jellyfin authentifié, l'identité présentée, ses erreurs
  src/session/                     la session en cours, ses deux modes (direct, serveur), le client du serveur
  src/capabilities/                ce que le serveur déclare ; qui rend chaque fonction du cœur
  src/storage.rs, src/storage/     la base locale et ses migrations par domaine
  src/<domaine>/                   un dossier par domaine : library, playback, offline, accounts, family,
                                   discovery, watch_together, extensions, octave, appearance (la peau, ses couleurs)
  src/freshness/                   combien de temps une réponse vaut, ce qui la périme, ce qui se garde pour l'ouverture
core/crates/tentacle-core-native/  l'habit natif : fil du cœur, HTTP, sockets, la porte en C et en JNI (désabonnement et
                                   service de la plateforme compris : `include/tentacle_core.h`)
core/crates/tentacle-core-wasm/    l'habit web : fetch, WebSocket, SQLite en wasm, OPFS
core/parity/                       les cas communs : la preuve de parité avec le TypeScript
core/contract/                     les réponses de référence de Jellyfin et du serveur, rejouées hors ligne
core/tools/                        construire, contrôler, sonder
packages/core/                     la face JavaScript : porte typée, types GÉNÉRÉS, services de la plateforme, habit web
packages/core-native/              le module React Native (Objective-C, Kotlin) et son habit
```

## La porte

Trois fonctions, des messages JSON, rien d'autre ne traverse :

```
intention  { "domain": "library", "type": "home", … }
réponse    { "status": "ok", "domain": "library", "type": "home", "data": … }
           { "status": "refused", "code": "…" }            ← jamais une erreur levée
évènement  { "domain": "session", "type": "serverIdentified", … }
```

Côté client : `ask(door, intent)` (`@tentacle-tv/core`) rend la réponse typée d'après
l'intention. Les types TypeScript sont générés par `cargo test` (ts-rs) dans
`packages/core/src/generated/` et se commitent avec le Rust qui les change.

### Ajouter une fonction à un domaine

1. Dans `src/<domaine>/` : une variante de `<Domaine>Intent`, la variante de MÊME `type` dans
   `<Domaine>Answer`, son traitement dans `handle`. Rien à toucher dans `door/`.
2. La règle est PURE (ni horloge du système, ni réseau direct) : elle reçoit `&CoreContext`.
3. Ses tests : unitaires, plus la parité si elle remplace une règle TypeScript (ci-dessous).
4. `core/tools/check.sh` ; commiter le Rust ET les types générés.

⚠️ La réponse porte EXACTEMENT le `type` de son intention, et ce qu'elle dit est sous `data`
(`#[serde(tag = "type", content = "data")]`) : c'est ce qui type `ask` côté client. Deux gestes qui
rendent la même vue ont donc chacun leur variante. Contrôlé par `core/tools/door-names.mjs`
(`generated-check.mjs`, `check.sh`, CI) et par `TestHost::ask`.

### La fraîcheur : combien de temps une réponse vaut, ce qui la périme

`src/freshness/` le décide une fois pour tous les clients ; un écran n'écrit ni durée, ni liste de réponses à
relire. Une lecture nouvelle : une ligne dans `reads.rs` (sa durée, de quoi elle parle). Un geste nouveau : une
ligne dans `writes.rs` (ce qu'il change, ou la lecture que sa réponse remplace). Une demande composée par le
bureau (`QueryKey`) : une ligne dans `views.rs` (contrôlé par `tentacle-client/tests/freshness_views.rs`).

- `freshness/table` : le tableau, lu une fois ; `freshness/launch` : ce qui s'est gardé pour l'ouverture ;
- évènement `freshness/stale` : ce qui vient de se périmer ; `freshness/everything` : tout (un autre compte).
- la musique du serveur (`music:*` du canal des comptes) passe par `freshness/music.rs` : rafales réunies, tout relu une fois
  après une coupure. Une annonce qui NOMME sa playlist ou sa liste (`names`) ne périme que les lectures qui la nomment
  (`.named("id")` dans `reads.rs`), et celles qui parlent de toutes.

Le mobile l'applique à React Query (`packages/api-client/src/core/data/`), le bureau à son cache
(`tentacle-gpui-kit/src/engine/policy.rs`).

Un refus est un code d'une liste fermée (`Refusal("…")`), jamais un message brut : un message
de la pile réseau ou de SQLite peut porter une adresse, un chemin ou un jeton.

### Ce qu'un domaine a sous la main

Tout vient du contexte (`&CoreContext`, une poignée : `context.clone()` pour une tâche de fond) :

| Besoin | Par |
|---|---|
| Parler à Jellyfin, dans les deux modes | `context.jellyfin()?` → `get`, `post`, `execute`, `send`, `url` — avec un serveur, Jellyfin EN DIRECT dès qu'il est joignable d'ici, le relais sinon (`session/route` : rien à faire dans un domaine) |
| Parler au serveur Tentacle | `context.tentacle()?` (refus `no_server` en direct) |
| Qui est connecté, par quel fournisseur | `context.session.current()`, `.user_id()`, `.mode()`, `.has(Provider::…)` |
| Ce que le serveur déclare | `context.capabilities.server_has("clé")`, `.settled()` |
| Attendre, borner, répéter, annuler | `context.timers.wait / timeout / after / every` |
| Une tâche de fond | `context.tasks.spawn(async move { … })` → `cancel()` |
| L'heure, le hasard | `context.now_ms()`, `context.random.uuid_v4() / unit() / below(n)` |
| Les clés `tentacle_*` de l'app, le coffre | `context.services.store.get / set / get_json…`, `context.services.vault` |
| Qui est l'appareil | `context.services.device().await?` |
| Trier du texte comme `localeCompare` | `context.services.sort_by_text(items, |item| clé, &TextCollation::default().base().numeric()).await?` ; plusieurs critères : `context.services.collate(clés, &…).await?` → `order.compare(a, b)` — l'hôte compare (`Intl.Collator`), pas d'ICU dans le cœur |
| Ce que le domaine garde d'une intention à la suivante | `context.with_state(|état: &mut MonÉtat| …)`, `context.read_state(…)` — une case par type, créée à la demande, rien à déclarer ; jamais d'emprunt à travers un `.await` |
| La base locale | `context.storage.run(|db| …)`, `.transaction(|db| …)` |
| Une socket | `context.host.sockets.connect(SocketRequest::new(url))` |
| Dire quelque chose aux clients | `context.events.emit(&Event::<Domaine>(…))` |
| La limite du serveur (429) | rien à faire : `net/throttle.rs` attend si c'est court, refuse `rate_limited` sinon, sans rien envoyer |
| Guetter les pannes et les refus du serveur | `context.net.on_suspect(…)`, `context.net.on_refused(…)` |

Trois déclarations par domaine, chacune dans SON dossier et rassemblée par UNE ligne du socle :

- ses **fonctions** — `pub const FEATURES: &[Feature]` (`capabilities::registry`) : pour chacune, ses
  fournisseurs dans l'ordre de préférence (`Supply::Jellyfin`, `Local`, `Tentacle`, `TentacleWith("clé")`) ;
- ses **migrations** — `pub const MIGRATIONS: DomainMigrations` (`storage::registry`) : versions de 1 en 1,
  tables préfixées du nom du domaine, dates en millisecondes UTC ;
- ses **abonnements au démarrage** — `pub fn boot(context: &CoreContext)` (`door::boot`).

### Éprouver une règle

`crate::host::testing::TestHost` : un cœur démarré sur des doublures — réseau qui rend ce qu'on lui pose,
horloge qu'on avance, sockets dont le test tient l'autre bout, stockage de l'app en mémoire, hasard connu
d'avance. Ni réseau, ni attente, ni `tokio` dans les tests du cœur.

```rust
let host = TestHost::with_direct_session();        // ou ::with_server_session(), ou ::new()
host.http.replay("jellyfin/users_me.ok.json");     // une réponse de référence (core/contract/)
let context = host.context();
let me: Value = host.block_on(context.jellyfin()?.get("/Users/Me", &[]))?;   // le temps saute tout seul
host.advance(30_000);                              // ou pas à pas
let reply = host.ask(json!({ "domain": "session", "type": "current" }));    // par la porte
```

Ce qui parle à un serveur se prouve contre des réponses de référence (`core/contract/README.md` : format,
provenance, neutralisation) — jamais contre le réseau.

## La parité avec le TypeScript

Une règle portée doit rendre EXACTEMENT ce que rendait le TypeScript. La preuve, sur pièces :

- côté TypeScript, un test `*.parity.test.ts` à côté de la règle d'origine donne des entrées au
  harnais (`parityCases`, `@tentacle-tv/core/parity`) ; il écrit
  `core/parity/<domaine>/<règle>.cases.json` (`PARITY_WRITE=1 pnpm --filter <paquet> test`),
  puis le revérifie à chaque passage ;
- côté Rust, le test de la règle relit ce fichier et compare — par les outils COMMUNS de
  `src/parity.rs`, jamais une copie par domaine :

| Outil | Ce qu'il prouve |
|---|---|
| `parity::load::<Entrée, Sortie>(fichier)` | la règle seule, typée (`assert_eq!` cas par cas) |
| `parity::assert_same_json(&rendu, &attendu, &nom)` | ce que la règle SÉRIALISE : la forme qui traversera la porte |
| `parity::assert_door_parity(domaine, type, fichier, min)` | l'intention entière, par la porte, l'entrée du cas pour champs ; `min` : le nombre de cas en dessous duquel ce n'est plus une preuve |
| `parity::assert_door_parity_on(&hôte, …)` | la même, sur un `TestHost` préparé (session ouverte, réponses posées) |
| `parity::same_json(a, b)` | l'égalité de JavaScript : `8` vaut `8.0`, une clé absente n'est PAS une clé `null` (`same_json_lenient` là où aucun client ne fait la différence — le dire dans le test) |

**Le poids des cas.** Le harnais écrit sans indentation, un cas par ligne (`caseFileText`) : un cas
ajouté ou retouché fait une ligne de diff, et les 40 000 cas du dépôt pèsent 21 Mo au lieu de 38.
Un fichier indenté (écrit par un harnais d'avant, ou reformaté à la main) est refusé — « à réécrire
sans indentation : `PARITY_WRITE=1` ». Le poids se joue ensuite dans les cas eux-mêmes : réduire
une entrée aux champs que la règle lit, pas de produit cartésien pour une règle simple.

Modèle : `packages/shared/src/serverCapabilities/serverCapabilities.parity.test.ts` et
`core/crates/tentacle-core/src/capabilities/resolve.rs`. Les primitives de JavaScript dont une
règle dépend (`trim`, `parseInt`, `encodeURIComponent`) ont leur pendant exact dans `src/text.rs`.

`core/tools/parity.sh` rejoue tous les `*.parity.test.ts` du dépôt (`check.sh` l'appelle) ;
`PARITY_WRITE=1 core/tools/parity.sh` réécrit les cas communs. Le harnais s'importe de la même
façon partout — `import { parityCases } from "@tentacle-tv/core/parity"` — dans `shared`,
`api-client`, `tv-core`, `offline-core` et `backend`, qui ont tous `@tentacle-tv/core` en
dépendance de développement. Un autre paquet qui reçoit son premier test de parité la prend à
son tour (un lien d'espace de travail : trois lignes dans `pnpm-lock.yaml`, rien d'autre ne doit
y bouger).

## Commandes

```bash
. core/tools/env.sh            # TOUJOURS d'abord : le dossier de compilation vit hors du dépôt
core/tools/check.sh            # format, clippy (natif + wasm), tests, table des capacités, parité
core/tools/check.sh --deps     # + âge des dépendances changées, avis de sécurité
core/tools/parity.sh           # la parité côté TypeScript (PARITY_WRITE=1 : réécrire les cas)
node core/tools/rust-latest.mjs  # la chaîne fixée est-elle la dernière stable ?
core/tools/build-apple.sh      # iOS, tvOS, macOS → packages/core-native/ios/TentacleCore.xcframework
core/tools/build-android.sh    # → packages/core-native/android/src/main/jniLibs/
                               #   TENTACLE_JELLYFIN_DIRECT=1 : avec la connexion directe ; TENTACLE_CORE_WITHOUT="octave offline admin" :
                               #   sans ces domaines (la porte ne connaît plus leurs questions, leur code s’en va)
node core/tools/engine-check.mjs <paquet>  # le paquet FINI (.aab, .ipa) porte-t-il le moteur, avec la connexion directe voulue ?
node core/tools/mobile-ts-rules.mjs  # ce que le mobile prend encore au TypeScript (zéro) ; tv-ts-rules.mjs : la TV, qui y descend
core/tools/build-wasm.sh       # → packages/core/dist/wasm/
core/tools/build-all.sh        # les trois
node core/tools/gen-capabilities.mjs  # capabilities/table.rs ET core/FEATURES.md (qui rend chaque fonction) ; --check
node core/tools/wasm-size.mjs  # ce qui pèse dans le module web, par crate et par domaine (après build-wasm.sh)
node core/tools/probe-node.mjs # la porte sous Node (cible « bibliothèque pour Node »)
core/tools/probe/run-apple.sh  # la porte dans un programme C : macOS, simulateurs iOS et tvOS
core/tools/probe/web/build.sh  # la porte dans une page : Worker, wasm, OPFS
```

Les produits de construction (XCFramework, `.so`, wasm) ne se commitent jamais.

## Monter la chaîne Rust, ou une dépendance

La version de Rust est FIXÉE dans `rust-toolchain.toml` — une ligne à monter, pas un gel :

1. changer `channel` ; `rustup show` installe la chaîne et ses cibles ;
2. `core/tools/build-all.sh` : toutes les cibles se construisent ;
3. `core/tools/check.sh --deps` ; rejouer les sondes.

Une dépendance : version EXACTE dans `Cargo.toml` (racine), publiée depuis plus de sept jours
(`node core/tools/crate-age.mjs --changed`), licence compatible avec l'AGPL. `cargo update`
sans cible est interdit : il remonte tout le verrou d'un coup.

La CI a deux workflows pour le cœur, écrits et jamais déclenchés tant que le chantier vit dans
son clone : `core-quality.yml` (ce que `check.sh` contrôle, plus l'âge des dépendances et
`cargo audit`) et `core-watch.yml` (chaque lundi : chaîne Rust à jour, avis de sécurité).

## Pièges déjà payés

- **Un type généré a un nom GLOBAL** (`packages/core/src/generated/<Nom>.ts`) : deux types de même
  nom dans deux domaines s'écrasent, et un type renommé laisse son ancien fichier derrière lui.
  `check.sh` refuse les deux (`core/tools/generated-check.mjs`) et tout fichier généré non suivi :
  préfixer un nom court par son domaine, `git rm` un fichier orphelin, `git add` les nouveaux.
- **Un `i64` ou un `u64` est un `number` côté client** (`TS_RS_LARGE_INT`, `.cargo/config.toml`) :
  pas d'annotation `#[ts(type = "number")]` champ par champ. Un flottant relu est exactement celui
  écrit (`float_roundtrip`).
- **gitleaks relit les cas communs et les réponses de référence** : un faux jeton à l'allure de
  vrai (suite hexadécimale, trois parties d'un JWT) arrête le commit. Écrire des valeurs
  manifestement factices (`jeton-factice-de-test`), jamais une exception.
- **`pnpm install` sans `--frozen-lockfile` réécrit des dizaines de lignes du verrou** sans
  rapport avec le lien ajouté : ajouter les trois lignes à la main, puis vérifier par
  `pnpm install --frozen-lockfile --ignore-scripts --offline`.
- **Une tâche de fond lâchée n'est pas arrêtée** : garder sa poignée et `cancel()`. Une
  répétition oubliée tient Node éveillé (la sonde ne rend plus la main).
- **`rustfmt` reformule** : après `cargo fmt`, relire le texte réel avant un remplacement.

- **wasm sur macOS** : l'outil `ar` du système n'archive que du Mach-O et rend une archive VIDE
  pour le SQLite du wasm (« undefined symbol: sqlite3_… »). `env.sh` donne `llvm-ar` (composant
  `llvm-tools`).
- **zsh ne découpe pas une variable en arguments** (`$FLAGS`, `adb $S …`) : écrire les arguments
  en clair, ou passer par `sh`.
- **Android** : le composant Kotlin du vérificateur de certificats apporte une politique réseau
  qui interdit le HTTP en clair ; le manifeste de `packages/core-native` la retire. Son dépôt
  Maven se déclare dans le `build.gradle` RACINE de l'app (`allprojects`).
- **Liaison automatique de React Native** : dans un paquet ESM, `react-native.config.cjs` — en
  `.js`, le module est ignoré sans un mot, côté Android seulement.
- **tvOS n'a aucun stockage local durable** : la base du cœur y vit dans « Caches », que le
  système peut vider. Sur l'Apple TV c'est un cache reconstructible ; ce qui doit durer passe
  par l'hôte.
- **Web** : le cœur vit dans un Worker (OPFS n'existe que là) ; une page d'une autre origine que
  Jellyfin n'obtient rien de lui sans son accord (CORS).
- **Journal JavaScript** : React Native n'écrit plus `console.log` dans Metro ; lire le journal
  de l'appareil (`log show --info`, `adb logcat -s ReactNativeJS`).
