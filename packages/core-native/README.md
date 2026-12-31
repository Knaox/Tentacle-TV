# `@tentacle-tv/core-native` — le moteur Rust dans une app React Native

Un module Expo (Swift et Kotlin) qui embarque le moteur (`core/`) et en relaie les trois fonctions :
démarrer, envoyer une intention, écouter les évènements. Il ne porte **aucune règle** et ne change pas
quand une fonction s'ajoute au moteur : des messages JSON dans les deux sens, passés tels quels.

## Construire le moteur

Jamais commité ; à refaire quand `core/` change. Depuis la racine du dépôt :

```sh
sh core/tools/build-apple.sh ios ios-sim   # ios/TentacleCore.xcframework
sh core/tools/build-android.sh             # android/src/main/jniLibs/<abi>/libtentacle_core.so
```

Sans eux, `pod install` et Gradle s'arrêtent en disant quoi lancer. Android demande une bibliothèque par
ABI de `reactNativeArchitectures` (quatre dans `apps/mobile/android/gradle.properties`) ; pour n'en
construire qu'une : `-PreactNativeArchitectures=arm64-v8a`.

## Depuis le JavaScript

`nativeCoreDoor(device)` rend la porte typée de `@tentacle-tv/core`, ou `null` si le binaire ne porte pas
le moteur ; `device` est l'identité que l'app annonce à Jellyfin. L'app mobile remet la porte à `api-client` dans
`apps/mobile/src/core/coreBoot.ts`, puis le moteur relit la session et la tient.

`nativeStore()` rend le rangement de l'app : la copie native des clés et les secrets, lus et écrits de façon synchrone
(voir plus bas).

`readPixels(image)` rend les pixels réduits d'une image d'`expo-image`, pour que le moteur en tire ses couleurs
(`appearance.learn` ; exemple dans `src/pixels.ts`).

## Depuis un autre module natif

La porte est `TentacleCore`, une par processus — la même que celle du JavaScript. Elle ne demande ni React
Native ni JavaScript.

| | Swift (`import TentacleCoreNative`) | Kotlin (`com.tentacletv.core`) |
|---|---|---|
| Lier | podspec : `s.dependency 'TentacleCoreNative'` | Gradle : `implementation project(':tentacle-tv-core-native')` |
| Démarrer | `TentacleCore.shared.start(configJson:) -> Int32` | `TentacleCore.start(context, configJson): Int` |
| Demander | `TentacleCore.shared.dispatch(_:reply:)` | `TentacleCore.dispatch(intentJson, reply)` |
| Écouter | `TentacleCore.shared.addListener(_:) -> TentacleCoreSubscription` | `TentacleCore.addListener(listener): AutoCloseable` |
| Écouter un domaine | `TentacleCore.shared.addListener(domain: "offline") { … }` | `TentacleCore.addListener("offline") { … }` |
| Se taire | `subscription.cancel()` (ou ne plus la garder) | `subscription.close()` |
| Le coffre | `TentacleVault.get/set/remove` | `TentacleVault.get/set/remove(context, …)` |

- `start` rend 0 si le moteur est démarré, **y compris s'il l'était déjà** : la configuration du premier
  démarrage reste. `"{}"` suffit, le chemin de la base est complété ici. Il bloque le temps d'ouvrir la base :
  jamais sur le fil principal. Codes : 1 configuration, 2 base, 3 fil du moteur (`tentacle_core.h`), et
  4 sur Android, bibliothèque absente du paquet.
- Réponses et évènements arrivent sur **le fil du moteur** : rendre la main vite, ne rien y attendre du moteur.
- Se taire est une **barrière** : au retour, l'écoute n'est pas en cours d'appel et ne le sera plus. Ne pas
  le faire en tenant un verrou qu'elle attend. Un rechargement du JavaScript rend son écoute et en
  reprend une : rien ne s'empile.
- L'identité n'est connue qu'une fois donnée par l'app (`setDevice`, avant `start`) : un module qui
  démarrerait le moteur sans le JavaScript n'en a pas encore.

## Un lecteur vidéo mené par le moteur

`TentaclePlayerLink(session, engine) { ordre -> … }` (Swift, Kotlin) relie un lecteur natif à SA séance de lecture, sans
JavaScript : mpv (`apps/mobile/modules/mpv-player`), une télé (`…/tentacle-cast`). L'app ouvre la séance (`openSession`, avec
`setup.native: ["mpv", "cast"]`), monte la vue et ne lui donne que le numéro. Le lecteur se présente en naissant ; le moteur
lui remet le flux en cours et ses ordres (`PlayerNativeOrder`), il redit ce que fait mpv ou la télé dans leurs mots
(`PlayerNativeNews`). `close()` quand il s'en va. L'écran, lui, suit l'évènement `playback/motion`.

⚠️ Un ordre d'ouvrir porte l'adresse du film, donc le jeton : jamais journalisé.

## Les demandes du moteur à la plateforme

Le moteur demande à l'app ce qu'il ne sait pas faire (`host/request`, délai de dix secondes). Une seule
partie répond à chacune, et c'est `TentacleHost` (Swift, Kotlin) qui le décide ; aucune écoute ne les voit.

| Demande | Qui répond |
|---|---|
| Stockage (`storage*`, les clés `tentacle_*`) | `TentacleStore`, la copie native ; un secret, `TentacleSecrets` |
| Coffre (`vault*`) | `TentacleVault` |
| Tri de texte (`collate`) | `TentacleCollation` |
| Identité (`deviceInfo`) | ce que l'app a donné avant le démarrage |

Le JavaScript n'en rend aucune : le moteur les obtient quand il dort. ⚠️ Ces messages portent des jetons : ils ne se
journalisent jamais.

## Les clés de l'app, partagées avec le moteur

| Rangement | Où | Qui l'écrit |
|---|---|---|
| **AsyncStorage**, la référence | où il est depuis toujours | le JavaScript seul |
| **La copie native** (`tentacle-store.json`) | iOS : « Application Support »/`tentacle-core` ; Android : `noBackupFilesDir`/`tentacle-core` | le JavaScript et le moteur |
| **Les secrets** : `tentacle_token`, `tentacle_account_session`, `tentacle_credentials` | là où expo-secure-store les range, au même format | le natif |

- **AsyncStorage reste la référence** : une version antérieure de l'app (retour de TestFlight à l'App Store) ne lit que lui. Au
  lancement, il l'emporte sur la copie, sauf pour les clés du **carnet** — écrites en natif et pas encore recopiées. La
  règle est écrite une fois, en TypeScript : `apps/mobile/src/storage/reconcile.ts`.
- **Une clé n'a qu'un maître.** Le moteur n'écrit que les clés ouvertes par `setEngineKeys` (la liste :
  `apps/mobile/src/core/engineKeys.ts`) ; le JavaScript n'écrit plus celles-là. Brancher un domaine, c'est ouvrir ses clés
  et retirer l'écriture TypeScript dans le même commit.
- Quand le moteur écrit, le JavaScript reçoit le NOM de la clé (`onEngineWrite`) et relit la valeur.
- **Écran verrouillé** : la copie, le jeton et la réserve du compte sont lisibles après le premier déverrouillage ; le nom et le
  mot de passe, non.
- Hors de la sauvegarde d'iCloud et de Google, comme AsyncStorage.
- Une copie abîmée est tenue pour jamais remplie : elle se refait d'AsyncStorage au lancement suivant, et d'ici là le
  moteur s'entend dire « indisponible », jamais « absente ».

`TentacleCoreBridge` (Objective-C et Kotlin) n'est que la liaison C et JNI : on ne l'appelle pas d'ailleurs.
Son nom Kotlin est cherché par la bibliothèque (`core/crates/tentacle-core-native/src/android.rs`).

## Où vit la base du moteur

`tentacle-core/core.db`, sous « Application Support » (iOS), `filesDir` (Android), « Caches » (tvOS, qui n'a
pas de stockage durable). Hors de la sauvegarde d'iCloud, comme la copie des clés.

## Le coffre et la sauvegarde d'Android

`TentacleVault` range ses valeurs chiffrées dans les préférences `tentacle_core_vault`. La clé vit dans le Keystore et ne
voyage pas : l'app qui embarque ce module DOIT écarter ce fichier de la sauvegarde du système (voir
`apps/mobile/android/app/src/main/res/xml/offline_*_rules.xml`), sinon un téléphone restauré y lirait de l'illisible.
Sur iOS, les éléments du trousseau sont `…ThisDeviceOnly` : rien à faire. Le trousseau survit en revanche à la
désinstallation : `vaultClear` le vide à l'installation neuve (`apps/mobile/src/storage/freshInstall.ts`).

## Le vérificateur de certificats d'Android

`org.rustls:rustls-platform-verifier` n'est publié que dans une archive Maven du dépôt GitHub de rustls. L'app
déclare cette archive épinglée à un commit et bornée au groupe `org.rustls` (`allprojects` de son
`build.gradle` racine) ; `android/build.gradle`, ici, contrôle le SHA-256 du fichier et sa version contre
`Cargo.lock`. Monter de version, c'est changer les trois ensemble.

## Et la TV ?

`apps/tv` n'embarque pas Expo : elle a son relais à elle, et COMPILE d'ici, sans les copier, les pièces qui n'en dépendent pas.

| | Apple TV (`apps/tv/ios/TentacleTV/Engine/`) | Android TV (`apps/tv/android/engine/`) |
|---|---|---|
| Lier | le projet Xcode : `TentacleCore.xcframework` et les fichiers d'ici | module Gradle `:tentacle-engine`, `engine.gradle` d'ici appliqué |
| Commun | `TentacleCoreBridge`, `TentacleCore`, `TentacleHost`, `TentacleVault`, `TentacleCollation`, `TentacleFolder` | les mêmes en Kotlin, le manifeste, les bibliothèques |
| À elle | `TentacleEngine` (le relais au JavaScript), `TentacleKeys` (ses clés : `NSUserDefaults`) | `TentacleEngineModule`, `TentacleKeys` (la base d'AsyncStorage) |

`TentacleKeys` existe donc une fois par app, au même nom et aux deux mêmes fonctions (`read`, `write`). Un fichier d'ici ajouté
pour le mobile seul se retire de la TV dans `apps/tv/android/engine/build.gradle` (`mobileOnly`) ; un fichier commun s'ajoute au
projet Xcode. Pour un écran : `apps/tv/src/core/README.md`.
