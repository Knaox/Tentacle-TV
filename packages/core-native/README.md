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

`nativeCoreDoor(services)` rend la porte typée de `@tentacle-tv/core`, ou `null` si le binaire ne porte pas
le moteur. L'app mobile la remet à `api-client` dans `apps/mobile/src/core/coreBoot.ts`.

`readPixels(image)` rend les pixels réduits d'une image d'`expo-image`, pour que le moteur en tire ses couleurs
(`appearance.learn` ; exemple dans `src/pixels.ts`).

Dans l'app mobile, le moteur démarre **sans session** : il ne lit aucune clé et n'envoie aucune requête tant que
personne n'appelle `startCoreSession()` (`api-client`). Le stockage de l'app lui est prêté en lecture seule
(`apps/mobile/src/core/coreStorage.ts`) : brancher un domaine, c'est y ouvrir ses clés. Un service de stockage rendu en
natif doit tenir la même règle.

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

## Les demandes du moteur à la plateforme

Le moteur demande à l'app ce qu'il ne sait pas faire (`host/request`, délai de dix secondes). Une seule
partie répond à chacune, et c'est `TentacleHost` (Swift, Kotlin) qui le décide ; aucune écoute ne les voit.

| Demande | Qui répond |
|---|---|
| Coffre (`vault*`), tri de texte (`collate`) | le natif |
| Identité (`deviceInfo`) | le natif, d'après ce que l'app a donné |
| Stockage (`storage*`, les clés `tentacle_*`) | le JavaScript (`packages/core/src/hostServices.ts`), relayé par `TentacleHost`. JavaScript absent : refus immédiat |

⚠️ Ces messages portent des jetons : ils ne se journalisent jamais.

`TentacleCoreBridge` (Objective-C et Kotlin) n'est que la liaison C et JNI : on ne l'appelle pas d'ailleurs.
Son nom Kotlin est cherché par la bibliothèque (`core/crates/tentacle-core-native/src/android.rs`).

## Où vit la base du moteur

`tentacle-core/core.db`, sous « Application Support » (iOS), `filesDir` (Android), « Caches » (tvOS, qui n'a
pas de stockage durable).

## Le coffre et la sauvegarde d'Android

`TentacleVault` range ses valeurs chiffrées dans les préférences `tentacle_core_vault`. La clé vit dans le Keystore et ne
voyage pas : l'app qui embarque ce module DOIT écarter ce fichier de la sauvegarde du système (voir
`apps/mobile/android/app/src/main/res/xml/offline_*_rules.xml`), sinon un téléphone restauré y lirait de l'illisible.
Sur iOS, les éléments du trousseau sont `…ThisDeviceOnly` : rien à faire. Le trousseau survit en revanche à la
désinstallation, et la purge d'une installation neuve (`apps/mobile/src/storage/freshInstall.ts`) ne connaît pas encore
ce coffre ; rien n'y est rangé tant que le mobile n'a pas de connexion directe.

## Le vérificateur de certificats d'Android

`org.rustls:rustls-platform-verifier` n'est publié que dans une archive Maven du dépôt GitHub de rustls. L'app
déclare cette archive épinglée à un commit et bornée au groupe `org.rustls` (`allprojects` de son
`build.gradle` racine) ; `android/build.gradle`, ici, contrôle le SHA-256 du fichier et sa version contre
`Cargo.lock`. Monter de version, c'est changer les trois ensemble.

## Et la TV ?

`apps/tv` n'utilise pas Expo : pour prendre ce module, elle devra embarquer `expo-modules-core` (ou n'appeler
que `TentacleCore`, qui n'en dépend pas, par un module à elle).
