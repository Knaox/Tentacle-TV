/**
 * Les clés des FONCTIONS du moteur (`domaine.fonction`), telles que son registre les déclare : la liste de
 * `core/FEATURES.md`, tenue à jour par l'essai d'à côté. Elles ne se renomment pas : un serveur, un client les lisent.
 */
export const CORE_FEATURE_KEYS = [
  "account.preferences", "account.pairTv", "account.administration",
  "community.notifications", "community.pushSync", "community.deferredAdditions", "community.tickets", "community.share", "community.stats",
  "discovery.forYou", "discovery.libraryAdditions", "discovery.refine", "discovery.trailerCatalog", "discovery.trailerRelay",
  "discovery.trailerPreview", "discovery.trailerPreviewWarm", "discovery.titleMatches", "discovery.trendingNow",
  "discovery.outsideLibrary", "discovery.dismiss", "discovery.localTrailers", "discovery.trailerHint",
  "extensions.titles", "extensions.search", "extensions.navigation", "extensions.views",
  "library.personalRating", "library.search", "library.remoteTitles", "library.home", "library.catalog", "library.detail",
  "library.userData", "library.delete", "library.heroRecoKinds", "library.rescan",
  "octave.queue", "octave.resume", "octave.mode", "octave.deviceSearchHistory", "octave.library", "octave.playlists",
  "octave.favorites", "octave.search", "octave.home", "octave.listOrder", "octave.libraryFavorites", "octave.offline",
  "octave.searchHistory", "octave.continuous", "octave.enrich", "octave.addOnTop", "octave.newTracksPlace",
  "octave.playlistManage", "octave.playlistShare", "octave.playlistMembers", "octave.sessions", "octave.rights",
  "octave.playlistImport",
  "offline.keep", "offline.serverPrepare", "offline.verdicts",
  "playback.segments", "playback.overlay",
  "account.quickConnect",
  "account.quickConnectInvite",
  "watchTogether.session", "watchTogether.syncplay", "watchTogether.invitations", "watchTogether.chat", "watchTogether.reactions",
  "watchTogether.typing", "watchTogether.joinHere", "watchTogether.affinity", "watchTogether.kick",
  "family.profiles", "family.guests",
] as const;

export type CoreFeatureKey = (typeof CORE_FEATURE_KEYS)[number];
