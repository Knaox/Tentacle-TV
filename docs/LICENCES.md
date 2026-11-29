# Licences — Tentacle TV et ce qu'il embarque

> Inventaire du 2026-10-07 (audit `licences/agpl-audit`). Pas un avis juridique :
> les points marqués **⚖️ juriste** demandent une relecture par un professionnel.
> Source unique de ce que montrent les applications : `packages/shared/src/licenses/`
> (catalogue par plateforme + textes complets). Détail par application :
> `apps/*/THIRD-PARTY-LICENSES.md`.

## 1. La licence de Tentacle TV

- **AGPL-3.0-or-later** depuis le 2026-10-07 (`LICENSE`, texte officiel de la FSF).
  Toute copie modifiée — distribuée OU offerte comme service en ligne (§13) — doit
  publier son code source complet sous la même licence.
- **Permissions et termes additionnels** (AGPL §7, `LICENSE-EXCEPTIONS`, en anglais) :
  1. distribution par les **boutiques d'applications** (App Store, Mac App Store,
     Google Play, Microsoft Store, LG Content Store) malgré leurs conditions, à
     condition que la source soit publique, gratuite, et désignée dans l'app ou sa fiche ;
  2. liaison avec les **bibliothèques de plateforme non libres** (Firebase / Play
     services, frameworks d'Apple, bibliothèques de webOS) — pour le seul code de Tentacle ;
  3. **terme de marque** (§7 e) : le nom et le logo ne sont pas concédés → `TRADEMARK.md`.
- **« -or-later »** plutôt que « -only » : Damien est seul titulaire (voir §6), il garde
  la main sur les versions futures de toute façon ; « or later » est la recommandation de
  la FSF, la forme de Mastodon et de Nextcloud, et laisse combiner du code tiers
  « GPL-3.0-or-later » ou une future AGPL sans relicencier. Les composants MPL-2.0
  (Streamyfin) le permettent (MPL §3.3, « Secondary License »).
- **Les versions publiées avant le 2026-10-07 restent MIT, pour toujours** (desktop
  ≤ 1.26.0, mobile ≤ 1.10.2, tv ≤ 1.10.0, server ≤ 1.23.0, webos 1.0.0, et tout commit
  antérieur). Une licence accordée ne se reprend pas ; le changement vaut pour la suite.
- **Mention dans chaque app** (AGPL §5 et « Appropriate Legal Notices ») : écran
  « Licences » — copyright, absence de garantie, licence, lien vers la source AU TAG de
  la version (`<plateforme>-vX.Y.Z`), et les textes complets hors ligne.

## 2. Inventaire par plateforme

Légende : ✅ conforme · 🛠 corrigé sur cette branche · ⚠️ non conforme, reste à faire.

### iPhone (App Store) — `apps/mobile`

| Composant | Licence | État |
|---|---|---|
| MPVKit (lecteur avancé) — **livré en 1.10.x : binaires GPL du fork Streamyfin** (mpv `-Dgpl=true`, libsmbclient GPL-3, FFmpeg `--enable-nonfree` « nonfree and unredistributable », archive statique) | GPL-3 + nonfree | 🛠 variante LGPL construite par `mpvkit.yml` (Release `mpvkit-lgpl-0.41.0-av5`, run 37645796496 : mpv `-Dgpl=false`, FFmpeg « LGPL version 3 or later », sans Samba ni LuaJIT, sans `--enable-nonfree`), reportée dans le podspec ; garde `mobile.yml` qui refuse un podspec GPL dès le cran test (TestFlight = App Store) ; lecture vérifiée au simulateur (7 codecs) |
| Dépendances de MPVKit (libplacebo, GnuTLS, Nettle, GMP, FriBidi, libbluray, uchardet, libass, FreeType, HarfBuzz, lcms2, dav1d, uavs3d, libdovi, MoltenVK, shaderc, OpenSSL…) | LGPL / permissives | 🛠 listées avec mentions (crédit FreeType) dans l'écran Licences |
| Module `mpv-player` (dérivé de Streamyfin) | MPL-2.0 | ✅ en-têtes ; ⚠️ 5 fichiers propres sans en-tête, podspec `MpvPlayer` en « MPL-2.0 » seul |
| React Native, Expo, Hermes, folly, boost, glog, SDWebImage, libwebp, libavif… | MIT / Apache / BSL / BSD | 🛠 listés |
| Inter, Noto Sans | OFL-1.1 | 🛠 texte OFL dans l'app |
| Feather, Lucide | MIT / ISC | 🛠 listés |

Liaison statique LGPL : tenue par la publication du code de l'application à chaque tag
livré (« Corresponding Application Code », LGPL-3 §4 d 0) — on peut relier un MPVKit
modifié. **⚖️ juriste** : la lecture « App Store + LGPL en statique + source publique »
est celle de VLC, de Streamyfin et d'Infuse ; elle n'a pas été tranchée par un tribunal.

### Android (Google Play) — `apps/mobile`

| Composant | Licence | État |
|---|---|---|
| libmpv-android 1.0.0 — livré en 1.10.x : mpv GPL-2+, FFmpeg `--enable-gpl --enable-version3` (le POM dit « MIT » : licence des scripts) | GPL-3.0-or-later | 🛠 reconstruit en LGPL (mpv `-Dgpl=false`, FFmpeg sans `--enable-gpl`) : `android/maven-local`, `app.tentacletv:libmpv-lgpl` |
| Décodeur FFmpeg de Jellyfin pour Media3 1.9.0+1 | GPL-3.0 | 🛠 remplacé par `decoder_ffmpeg` d'androidx/media 1.9.0 construit avec un FFmpeg LGPL (mêmes classes, points d'entrée JNI et décodeurs) |
| **Firebase Messaging + Play services** (propriétaires) | propriétaire | ✅ ne côtoie plus aucun GPL ; le code de Tentacle s'y lie par `LICENSE-EXCEPTIONS` §2 ; garde `check-android-player-license.mjs` dans `mobile.yml` |
| **SDK Google Cast** (`play-services-cast-framework`, Play services, propriétaire) — diffusion vers une TV, `modules/tentacle-cast` (20/10) | propriétaire | ✅ même régime que Firebase : bibliothèque de plateforme utilisée seulement pour accéder à un service de la plateforme (`LICENSE-EXCEPTIONS` §2) ; aucun GPL dans l'APK, garde verte. MediaRouter : Apache-2.0. Alternative libre écartée (DLNA/UPnP : pas de transcodage piloté, pas de notification système, récepteurs inégaux) |
| Media3 / ExoPlayer, Fresco, React Native, Expo | Apache / MIT | 🛠 listés |

### Apple TV (App Store) — `apps/tv`

| Composant | Licence | État |
|---|---|---|
| PrismCore 3.2.2 modifié (`apps/tv/ios/Vendor/PrismCore`) | LGPL-2.1+ avec exception App Store | **⚠️ → 🛠** l'exception exige « une copie de cette Licence » dans l'app : elle manquait (simple renvoi). L'onglet Licences l'embarque désormais en entier |
| MPVKit 1.0.0 amont (produit `MPVKit`, non GPL) : FFmpeg n8.1.2 **LGPL v3+**, GnuTLS, GMP, Nettle, libplacebo, FriBidi, dav1d, uavs3d, libass, FreeType, HarfBuzz, lcms2, shaderc, MoltenVK, OpenSSL, libdovi | LGPL / permissives | ✅ aucun GPL dans le binaire (vérifié sur le build Release du 03/10) ; 🛠 l'app disait « LGPL v2.1+ liées dynamiquement » : c'est LGPL v3+, **liées statiquement** (les `Frameworks/*.framework` sont des bouchons vides) |
| react-native-tvos, Hermes, Inter, Lucide (tracés recopiés dans `iconPaths.ts`) | MIT / OFL / ISC | 🛠 listés |

### Android TV (Google Play) — `apps/tv`

libmpv-android 1.0.0 et le décodeur de Jellyfin 1.8.0+1 (GPL-3), Media3 1.8.0, sans
aucun composant propriétaire (pas de Firebase) : combinaison licite. 🛠 textes et
source dans l'onglet Licences. `DvCompatRenderer.kt` cite « JellyDV / VoidTV »
(VoidTV : GPL-3.0) : aucun fichier équivalent dans VoidTV, technique et non copie ;
de toute façon compatible AGPL.

### Bureau — `apps/desktop/` (depuis la 1.50.0 : l'app GPUI, en Rust)

Le bureau quitte Electron à la 1.50.0 pour l'app **GPUI** de `apps/desktop/` (Rust ; GPUI, Apache-2.0, et les crates de
Zed qu'il tire) sur le moteur Rust `core/` (AGPL). La coquille CEF prévue pour la 1.50.0 n'a jamais été livrée
(archivée le 29/11/2026). Les crates Rust LIÉES sont listées dans chaque paquet (`RUST-CRATES.txt`, tiré du verrou par
`cargo tree` : `apps/desktop/packaging/macos/licenses.sh`, `apps/desktop/packaging/cross/licenses.sh`), avec `LICENSE` et
`LICENSE-EXCEPTIONS`. Le rendu Metal de GPUI retouché pour le verre (`apps/desktop/vendor/gpui-pre-apple`) garde sa licence
Apache-2.0 (`apps/desktop/vendor/README.md`).

Images EMBARQUÉES dans l'exécutable (hors crates, donc absentes de `RUST-CRATES.txt`) : les icônes **Phosphor** du kit
(MIT, `apps/desktop/crates/tentacle-gpui-kit/assets/icons/`, notice `LICENSE-phosphor.txt`) et les drapeaux de
**country-flag-icons** (MIT, 3:2, 265 SVG, `apps/desktop/crates/tentacle-gpui-admin/assets/flags/`, notice `LICENSE.txt` —
les mêmes que le web, paquet npm `country-flag-icons`). Les recettes de paquet (`macos/licenses.sh`,
`cross/licenses.sh`) copient ces deux notices dans `licenses/` (`Phosphor.txt`, `country-flag-icons.txt`) : la MIT
demande la notice avec chaque copie.

| Système | libmpv livrée | Licence effective | État |
|---|---|---|---|
| macOS (Apple Silicon, Intel) | fork `andrewrabert/mpv@ab0467ff24` + correctifs du dépôt, `-Dgpl=false` ; FFmpeg n9.0.2 `--disable-gpl --disable-nonfree` ; dylibs dans `Contents/Frameworks` (`apps/desktop/packaging/deps/paquet-deps.sh`, Intel : `macos/deps/mac-x86_64.sh`) | LGPL-2.1+ | ✅ licences de la chaîne dans `Contents/Resources/licenses` |
| Windows | **la même DLL tierce** `libmpv-2.dll` (zhongfly/mpv-winbuild, variante LGPL, FFmpeg 8 `--enable-version3` + OpenSSL, statique), rangée dans `apps/desktop/packaging/windows/mpv/` | LGPL-3.0+ | ⚠️ révisions des bibliothèques liées dans la DLL introuvables ; aucune licence copiée par la recette Windows |
| Linux | notre libmpv (même fork, correctifs Linux en plus), `-Dgpl=false` (`apps/desktop/packaging/linux/deps.sh`), sinon celle du système | LGPL-2.1+ | ⚠️ pas encore de vidéo sous Linux : la chaîne n'est pas encore jointe aux paquets |

Liaison dynamique partout (libmpv chargée à l'exécution) : la libmpv du paquet se remplace par une version modifiée
(« relier » de la LGPL).

> Jusqu'à la 1.4x, le bureau était Electron 43 (MIT, `LICENSES.chromium.html`) avec
> koffi (MIT), mpv 0.40.0 LGPL sur macOS et mpv 0.41.0 **GPL** sous Linux (sortie X11) :
> ces paquets-là gardent leurs licences et leur offre de sources `sources-desktop-v*`.

### Serveur — image Docker `ghcr.io/knaox/tentacle-tv`

| Composant | Licence | État |
|---|---|---|
| Dépendances npm de production (137 paquets dans l'image) | MIT, ISC, BlueOak, BSD-3, Apache-2.0 | ✅ aucune GPL/LGPL/AGPL/inconnue ; 🛠 l'élagage effaçait les `LICENSE.md` de 13 paquets |
| `ffmpeg` 8.1.2 (programme) — **retiré le 2026-10-15** avec l'analyse audio | LGPL-2.1+ | ✅ ; les images d'avant gardent leur archive `sources-server-v…` |
| `fpcalc` (Chromaprint 1.6.0) lié **statiquement à FFTW3** — **retiré le 2026-10-15** avec l'analyse audio | **GPL-2.0+** (et non LGPL comme le disait le Dockerfile) | ✅ programme séparé, aucun lien avec Tentacle ; offre de sources des images d'avant déjà publiée |
| yt-dlp 2026.08.19 (zipapp, pas PyInstaller), Python 3.14 | Unlicense / PSF-2.0 | ✅ |
| Alpine (busybox, apk-tools… **GPL-2.0-only**), Node.js | GPL / MIT | ✅ programmes séparés ; ⚠️ LICENSE de Node absent, offre de sources |
| **Image v1.23.0 déjà publiée** : ffmpeg d'Alpine `--enable-gpl --enable-version3` + x264/x265 | GPL-3.0+ | ⚠️ offre de sources à couvrir pour les images déjà distribuées |
| Client web servi (React, hls.js Apache-2.0, framer-motion, lucide, Heroicons, Inter…) | MIT / Apache / ISC / OFL | 🛠 écran Licences ; ⚠️ pas de fichier de notices généré au build |

Ce qui tourne en programme séparé (`execFile`) n'est pas une œuvre dérivée du serveur
(agrégat, AGPL §5) : aucune contamination, mais l'obligation de fournir les sources des
binaires GPL distribués DANS l'image demeure.

### Client LG (webOS)

L'IPK ne contient que la coquille, notre code et nos images : ✅. Le client est servi
par le serveur sous `/tv` (licences : celles du client web). `webOSTV.js` (SDK LG) n'est
pas versionné ; s'il entrait dans l'IPK, vérifier sa licence. 🛠 la page Crédits du
client LG porte l'écran Licences ; ⚠️ rien n'y mène encore depuis « À propos » sur la TV.

### Polices et icônes

Inter (OFL-1.1, web/bureau/LG par `@fontsource-variable/inter`, mobile v3.019, TV v4.001),
Noto Sans (OFL-1.1, repli libass iOS), Feather (MIT, mobile), Lucide (ISC + Feather MIT,
partout), Heroicons (MIT, tracés recopiés dans 13 fichiers web), country-flag-icons (MIT).
🛠 tous dans le catalogue, texte OFL embarqué. « DM Sans » n'est que nommée, jamais
chargée. ⚠️ Les iframes d'extensions chargent Inter depuis fonts.gstatic.com (fuite d'IP
vers Google, RGPD) — servir les woff2 locaux.

## 3. Compatibilité avec l'AGPL-3.0 — les composants à risque

| Risque | Composants | Verdict |
|---|---|---|
| GPL-2.0-**only** lié au code de Tentacle | **aucun** trouvé | — |
| GPL-2.0-only dans l'image, non lié | busybox, apk-tools, alpine-baselayout, scanelf | ✅ programmes séparés |
| GPL-2.0-or-later / GPL-3.0 liés | mpv (Android TV ; Linux jusqu'au bureau 1.4x), FFmpeg Android, décodeur Jellyfin (FFTW de fpcalc : images d'avant le 2026-10-15) | ✅ AGPL-3 §13 / GPL-3 §13 permettent la combinaison |
| Multi-licences dont une GPL-2.0 | mbedTLS (Apache-2.0 OR GPL-2.0+), FreeType (FTL OR GPL-2.0+), GMP/Nettle (LGPL-3 OR GPL-2+), uchardet, graphite2, node-forge | ✅ on choisit l'option permissive / LGPL |
| LGPL-2.1 / LGPL-3 | FFmpeg, mpv (LGPL), libplacebo, GnuTLS, PrismCore… | ✅ compatibles |
| Apache-2.0 | Media3, MoltenVK, OpenSSL 3, Prisma, hls.js, folly | ✅ compatible GPL-3/AGPL-3 (pas GPL-2 : sans objet ici) |
| MPL-2.0 | Streamyfin (module mpv-player), cacert.pem | ✅ fichiers restés MPL, sans clause « Incompatible With Secondary Licenses » |
| **Propriétaire** | Firebase / Play services (mobile Android) | ✅ plus aucun GPL dans le même APK (lecteurs du mobile reconstruits en LGPL) |

## 4. Les extensions (plugins) et Vigie

Les extensions serveur sont importées DANS le processus du serveur
(`pluginBackendLoader.ts`) avec l'API `packages/plugins-api` : selon la lecture de la
FSF, extension + serveur forment une œuvre combinée. **Décision : pas d'exception
« extensions »** — c'est le but même du passage à l'AGPL (pas de clone fermé). Une
extension tierce doit donc être sous une licence COMPATIBLE avec l'AGPL : MIT, Apache-2.0,
BSD, GPL-3, AGPL-3… — seules les extensions propriétaires sont exclues.

**Vigie** (dépôt Tentacle-Plugin-Seer) n'avait **aucun fichier de licence** (GitHub n'en
détecte pas) ; seul son README disait « MIT ». Damien en étant l'auteur, rien n'était
enfreint ; pour la cohérence et pour que des tiers puissent le redistribuer avec le
serveur, **décision : le passer en AGPL-3.0-or-later** (même `LICENSE-EXCEPTIONS` si une partie tourne dans les
apps des boutiques). **Fait** dans son dépôt, commit LOCAL `da038ab` sur la branche
`licence/agpl` (worktree `.claude/worktrees/vigie-licence`), non poussé : `LICENSE`,
`LICENSE-EXCEPTIONS` adapté (le terme de marque couvre aussi « Vigie »), `package.json`,
README. Les versions jusqu'à la v1.24.0 restent MIT (le README les déclarait MIT).

## 5. Jellyfin

Revérifié : aucun code, logo, asset ni couleur de Jellyfin embarqué ; « Jellyfin »
n'apparaît dans aucun nom d'app, d'image ou de paquet. Les mentions sont nominatives
(compatibilité, page Crédits, avis de non-affiliation du README et de `TRADEMARK.md`).
33 commentaires « jellyfin-web pattern » décrivent des comportements réécrits ; jellyfin-web
est GPL-2.0-or-later, donc compatible AGPL même en cas d'emprunt réel. Le décodeur FFmpeg
« Jellyfin Media3 » (GPL-3) est une bibliothèque tierce citée sous son nom.

## 6. Auteurs

`git log --all` : Knaox (deux adresses), Knaox_, Damien ROUGE, tentacle-bot (la CI) —
tous Damien. Aucune autre PR fusionnée (2 PR, toutes deux de Knaox). Les traits
« Co-Authored-By: Claude » désignent un outil, pas un titulaire de droits. **Damien est
seul titulaire** : il pouvait relicencier. Les contributions futures sont reçues sous les
mêmes termes (README › Contributing) — **⚖️ juriste** : un CLA ou un DCO explicite
protégerait mieux la faculté d'accorder les permissions de `LICENSE-EXCEPTIONS`.

## 7. Restes

1. **iOS** : fait (Release `mpvkit-lgpl-0.41.0-av5`, podspec, lecture au simulateur). Le
   plantage AV1 (préexistant) venait d'un DOUBLON de dav1d — le pod d'expo-image (1.2.0)
   l'emportait en partie sur celui de MPVKit (1.5.2) — et il est corrigé :
   `apps/mobile/ios/MPVKit-isolate.sh`, joué par CocoaPods, ne laisse sortir de MPVKit que
   l'API `mpv_*`. Reste : un essai sur un vrai iPhone avant le cran store.
2. **Android** : fait — libmpv-android et le décodeur Media3 en LGPL dans
   `apps/mobile/android/maven-local` (construits sur un Mac, recette dans son README).
   Reste : un essai de lecture sur un vrai appareil Android avant le cran store
   (l'émulateur du banc était hors service).
3. **Windows** : source de `libmpv-2.dll` documentée et miroitée (mpv `f28cea85c`, FFmpeg
   `aa483bc42`, recettes `198a40e` / `965bf378`, offre `sources-desktop-*`) ; restent les
   révisions des autres bibliothèques LGPL liées dans la DLL, introuvables : reconstruire
   la DLL à révisions épinglées avant la prochaine livraison Windows (le bureau attend).
4. **Sources** : fait — `sources.yml`, appelé par mobile, tv, desktop et server aux crans
   test et store, publie la pré-version `sources-<tag>` (code de Tentacle au commit livré +
   archives amont des composants (L)GPL, liste dans `.github/scripts/lib/source-offer.mjs`).
   Reste : le relancer à la main pour les livraisons DÉJÀ publiées (server-v1.23.0 et son
   ffmpeg GPL d'Alpine, desktop-v1.26.0, mobile-v1.10.x, tv-v1.10.x) ; manifeste des
   versions Homebrew / apt réellement embarquées par le bureau.
5. **Bureau CEF (1.50.0)** : paquet macOS complet (`cmake/MacBundle.cmake`,
   `paquet-deps.sh`) et `source-offer.mjs` (`desktop`) à la chaîne du fork — fait ; reste
   la même copie des licences dans les recettes Windows et Linux, à écrire.
6. **Boutiques** : CLUF personnalisé (App Store Connect, Partner Center) qui réserve les
   droits des composants LGPL/GPL (modification, rétro-ingénierie pour le débogage) ;
   fiches : « AGPL-3.0 » + URL de la source.
7. **Notices générées** : `rollup-plugin-license` (web, LG), acknowledgements CocoaPods /
   SwiftPM, rapport Gradle — pour les centaines de paquets MIT/BSD dont l'écran ne liste
   que les principaux.
8. **Dépôt** : `apps/desktop-electron` a quitté le dépôt avec la 1.50.0 — avec lui la mpv
   Homebrew GPL commitée `lib/mpv/libmpv.dylib` et les `libmpv-wrapper.*` ; `libmpv-2.dll`
   (Windows) est gardée dans `apps/desktop/packaging/windows/mpv/` (la coquille CEF, qui l'avait,
   est archivée).
9. **Image** : retirer npm / corepack / yarn de l'étape finale ; figer `fftw-static` et
   l'URL de `tailwind.js` ; servir Inter en local aux iframes.
