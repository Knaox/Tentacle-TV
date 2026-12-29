<!-- GÉNÉRÉ par `node core/tools/gen-capabilities.mjs` — ne pas retoucher à la main. -->
# Les fonctions du cœur, et qui les rend

Lu dans les `FEATURES` des domaines inscrits au registre (`capabilities/features.rs`). Le premier fournisseur
disponible rend la fonction (`capabilities::provider_of`). « Jellyfin » avec un serveur Tentacle : **en direct**
depuis l'appareil si le serveur publie une adresse de Jellyfin joignable d'ici et que le compte n'est pas restreint au-delà
de Jellyfin, **sinon par le relais** du serveur ; le web, une TV jumelée et une session de profil passent toujours par
le relais (`session/route`). Une fonction absente n'a ni bouton, ni requête, ni erreur.

| Fonction | Fournisseurs, dans l'ordre | Sans serveur (direct) | Avec un serveur qui la déclare | Avec un serveur qui ne la déclare pas |
|---|---|---|---|---|
| `account.preferences` | serveur → Jellyfin → cœur (appareil) | Jellyfin | serveur | serveur |
| `account.pairTv` | serveur → Jellyfin en direct seulement | Jellyfin | serveur | serveur |
| `account.administration` | serveur | — (absente) | serveur | serveur |
| `community.notifications` | serveur | — (absente) | serveur | serveur |
| `community.pushSync` | serveur si `notifications.pushSync` | — (absente) | serveur | — (absente) |
| `community.deferredAdditions` | Jellyfin en direct seulement | Jellyfin | — (absente) | — (absente) |
| `community.tickets` | serveur | — (absente) | serveur | serveur |
| `community.share` | serveur | — (absente) | serveur | serveur |
| `community.stats` | serveur | — (absente) | serveur | serveur |
| `discovery.forYou` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `discovery.libraryAdditions` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `discovery.refine` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `discovery.trailerCatalog` | serveur si `trailers.catalog` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `discovery.trailerRelay` | serveur si `trailers.player` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `discovery.trailerPreview` | serveur si `trailers.preview` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `discovery.trailerPreviewWarm` | serveur si `trailers.previewWarm` | — (absente) | serveur | — (absente) |
| `discovery.titleMatches` | serveur si `reco.titles` | — (absente) | serveur | — (absente) |
| `discovery.trendingNow` | serveur si `reco.trending` | — (absente) | serveur | — (absente) |
| `discovery.outsideLibrary` | serveur | — (absente) | serveur | serveur |
| `discovery.dismiss` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `discovery.localTrailers` | Jellyfin | Jellyfin | Jellyfin (direct si joignable, sinon relais) | Jellyfin (direct si joignable, sinon relais) |
| `discovery.trailerHint` | serveur | — (absente) | serveur | serveur |
| `extensions.titles` | serveur | — (absente) | serveur | serveur |
| `extensions.search` | serveur | — (absente) | serveur | serveur |
| `extensions.navigation` | serveur si `plugins.navigation` | — (absente) | serveur | — (absente) |
| `extensions.views` | serveur si `plugins.views` | — (absente) | serveur | — (absente) |
| `library.personalRating` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `library.search` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `library.remoteTitles` | Jellyfin en direct seulement | Jellyfin | — (absente) | — (absente) |
| `library.home` | Jellyfin | Jellyfin | Jellyfin (direct si joignable, sinon relais) | Jellyfin (direct si joignable, sinon relais) |
| `library.catalog` | Jellyfin | Jellyfin | Jellyfin (direct si joignable, sinon relais) | Jellyfin (direct si joignable, sinon relais) |
| `library.detail` | Jellyfin | Jellyfin | Jellyfin (direct si joignable, sinon relais) | Jellyfin (direct si joignable, sinon relais) |
| `library.userData` | Jellyfin | Jellyfin | Jellyfin (direct si joignable, sinon relais) | Jellyfin (direct si joignable, sinon relais) |
| `library.rescan` | serveur si `admin.libraryRescan` | — (absente) | serveur | — (absente) |
| `library.delete` | serveur si `library.delete` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `library.heroRecoKinds` | serveur si `home.heroRecoKinds` | — (absente) | serveur | — (absente) |
| `octave.queue` | cœur (appareil) | cœur (appareil) | cœur (appareil) | cœur (appareil) |
| `octave.resume` | cœur (appareil) | cœur (appareil) | cœur (appareil) | cœur (appareil) |
| `octave.mode` | cœur (appareil) | cœur (appareil) | cœur (appareil) | cœur (appareil) |
| `octave.deviceSearchHistory` | cœur (appareil) | cœur (appareil) | cœur (appareil) | cœur (appareil) |
| `octave.library` | serveur si `music.library` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.playlists` | serveur si `music.library` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.favorites` | serveur si `music.library` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.search` | serveur si `music.library` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.home` | serveur si `music.library` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.listOrder` | serveur si `music.listOrder` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.libraryFavorites` | serveur si `music.libraryFavorites` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.offline` | serveur si `offline.music` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `octave.searchHistory` | serveur si `music.searchHistory` | — (absente) | serveur | — (absente) |
| `octave.continuous` | serveur si `music.suggestions` | — (absente) | serveur | — (absente) |
| `octave.enrich` | serveur si `music.enrich` | — (absente) | serveur | — (absente) |
| `octave.addOnTop` | serveur si `music.addOnTop` | — (absente) | serveur | — (absente) |
| `octave.newTracksPlace` | serveur si `music.newTracksPlace` | — (absente) | serveur | — (absente) |
| `octave.playlistManage` | serveur si `music.playlistManage` | — (absente) | serveur | — (absente) |
| `octave.playlistShare` | serveur si `music.playlistShare` | — (absente) | serveur | — (absente) |
| `octave.playlistMembers` | serveur si `music.playlistMembers` | — (absente) | serveur | — (absente) |
| `octave.sessions` | serveur si `sessions.musicControl` | — (absente) | serveur | — (absente) |
| `octave.rights` | serveur si `octave.rights` | — (absente) | serveur | — (absente) |
| `octave.playlistImport` | serveur si `music.playlistImport` | — (absente) | serveur | — (absente) |
| `offline.keep` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `offline.serverPrepare` | serveur si `offline.serverPrepare` | — (absente) | serveur | — (absente) |
| `offline.verdicts` | serveur si `offline.verdicts` | — (absente) | serveur | — (absente) |
| `playback.segments` | serveur → Jellyfin | Jellyfin | serveur | serveur |
| `playback.overlay` | cœur (appareil) | cœur (appareil) | cœur (appareil) | cœur (appareil) |
| `account.quickConnect` | serveur si `account.quickConnect` → Jellyfin en direct seulement | Jellyfin | serveur | — (absente) |
| `account.quickConnectInvite` | serveur si `account.quickConnectInvite` | — (absente) | serveur | — (absente) |
| `watchTogether.session` | serveur → Jellyfin en direct seulement | Jellyfin | serveur | serveur |
| `watchTogether.syncplay` | Jellyfin en direct seulement | Jellyfin | — (absente) | — (absente) |
| `watchTogether.invitations` | serveur → Jellyfin en direct seulement | Jellyfin | serveur | serveur |
| `watchTogether.chat` | serveur | — (absente) | serveur | serveur |
| `watchTogether.reactions` | serveur | — (absente) | serveur | serveur |
| `watchTogether.typing` | serveur si `watchTogether.typing` | — (absente) | serveur | — (absente) |
| `watchTogether.joinHere` | serveur si `watchTogether.deviceMembership` | — (absente) | serveur | — (absente) |
| `watchTogether.affinity` | serveur | — (absente) | serveur | serveur |
| `watchTogether.kick` | serveur | — (absente) | serveur | serveur |
| `family.profiles` | serveur → Jellyfin en direct seulement | Jellyfin | serveur | serveur |
| `family.guests` | serveur → Jellyfin en direct seulement | Jellyfin | serveur | serveur |
