// Octave : la musique de la bibliothèque Jellyfin (capacité `music.library`) —
// recherche, albums, artistes, accueil, cœur, playlists, sources, direct.
export { musicApi, type MusicAlbumSort } from "../music/musicApi";
export { giveMusicRowsToEngine, musicRowsPort, type MusicRowsPort } from "../music/rowsPort";
export { MUSIC_KEY, musicKeys } from "../music/musicQueryKeys";
export { withFavorites, likedAfter, insertedEntries, movedEntries, removedEntry } from "../music/musicCachePatch";
export {
  useMusicCapability, useMusicStatus, useMusicAvailable, useMusicAlbums, useMusicAlbum, useMusicArtists,
  useMusicArtist, useMusicHome, useMusicByMbid, useMusicSource, fetchMusicSource,
} from "../music/useMusicLibrary";
export {
  useMusicLibraryMatch, libraryMatchRequest, trackMatchQuery, albumMatchQuery, type LibraryMatches, type LibraryAlbumMatch,
} from "../music/useMusicLibraryMatch";
export { useAlbumNotes } from "../music/useAlbumNotes";
export { useMusicSearch, useDebouncedText, musicSearchText, type MusicSearchOptions } from "../music/useMusicSearch";
export { useMusicLiked, useToggleMusicFavorite, patchFavorites, MUSIC_LIKED_PAGE } from "../music/useMusicFavorite";
export {
  useMusicPlaylists, useMusicPlaylist, useMusicPlaylistReader, useAddToMusicPlaylist, useMoveMusicPlaylistEntry, useRemoveMusicPlaylistEntry,
  useRenameMusicPlaylist, useCreateMusicPlaylist, useDeleteMusicPlaylist, useUpdateMusicPlaylistDetails, useDuplicateMusicPlaylist, duplicateInBatches,
} from "../music/useMusicPlaylists";
export { useMusicLive, applyMusicEvent, type UseMusicLiveOptions } from "../music/useMusicLive";
export { reportMusicPlayback, isListenCompleted, MUSIC_COMPLETED_RATIO } from "../music/musicPlaybackReport";
// Octave — l'import d'une playlist d'un autre service (capacité `music.playlistImport`).
export { useMusicImport, importPortFor, extensionImportSources, type MusicImportHandle } from "../music/import/useMusicImport";
export { runImport, IMPORT_IDLE, type ImportFlowState, type ImportFlowFailure, type ImportPhase, type ImportSummary, type ImportUserInput, type ImportPort } from "../music/import/importFlow";
// Octave — l'ordre des listes : tri, ordre personnalisé (capacité `music.listOrder`).
export {
  musicListApi, useMusicListOrderCapability, useMusicListPrefs, useSaveMusicListPrefs, useReorderMusicPlaylist, latestWinsQueue,
} from "../music/useMusicListOrder";
export {
  ORDER_OUTBOX_KEY, configureOrderOutbox, orderOutboxQueue, subscribeOrderOutbox, sendOrderWrite, flushOrderOutbox, isTransportFailure, giveOrderOutboxToEngine, type OrderOutboxEngine, type OrderOutboxPort, type OrderOutboxApi,
} from "../music/orderOutbox/orderOutbox";
export { orderOutboxApi, readListPrefs, readShelves, refetchOrderPage, refetchAfterOrderWrite, refreshIdleOrderPage, refreshKeptOrderPages, type OrderPage } from "../music/orderOutbox/orderOutboxApi";
export { useOrderOutboxReplay } from "../music/orderOutbox/useOrderOutboxReplay";
// Octave — une liste affichée (playlist, « Titres likés ») : tri du compte, recherche, filtre, glisser.
export { useListOrder, type ListOrderOptions, type ReorderBlock } from "../music/lists/useListOrder";
export { useWholeLiked } from "../music/lists/useWholeLiked";
// Octave — partager une playlist par un lien (capacité `music.playlistShare`, droit « Partage public »).
export { useMusicPlaylistShare, useMusicPlaylistShareAvailable, useMusicShareLinkImport, playlistShareShown, musicShareApi, musicShareKey } from "../music/useMusicPlaylistShare";
// Octave — l'import de sorties hors catalogue (point `releases` du contrat music : lien Bandcamp, fichiers).
export { useReleaseImport, useImportedReleases, releaseSourcesOf, releasePortFor, importedReleasesKey, releaseImportState, subscribeReleaseImport, type ReleaseImportHandle } from "../music/releases/useReleaseImport";
export { runReleaseFiles, runReleaseLink, RELEASE_RETRY_DELAYS_MS, type ReleaseFlowState, type ReleaseLocalFile, type ReleasePhase, type ReleasePort } from "../music/releases/releaseFlow";
export { ReleaseRequestError, toReleaseError, deleteImportedRelease } from "../music/releases/releaseRequests";
export { useImportedLibraryAlbum } from "../music/releases/useImportedLibraryAlbum";
export { RELEASE_ACCEPT, RELEASE_COVER_MAX_BYTES, RELEASE_DEFAULT_CHUNK_BYTES, isImportableAudio, isReleaseCover, isReleaseArchive, isReleaseLotFile, RELEASE_ARCHIVE_MIME_TYPES, pickReleaseLot, remainingChunks, releaseFraction, readReleaseRefusal, albumHintOf, releaseArrival, releaseArtForPixels, releaseFileCounts, importedLibraryState, RELEASE_LIBRARY_POLL_MS } from "../music/releases/releaseModel";
export { useMusicPlaylistMembers, useMusicPlaylistMembersAvailable, useMusicShareCandidates, usePlaylistSharingRules, playlistSharingRules, musicMembersApi, musicMembersKey, type MembersBusy } from "../music/useMusicPlaylistMembers";
export { classifyPasted, importFraction, arrivingShareLink, type PastedImport } from "../music/import/importEntry";
// Octave — importer un ALBUM ou des FICHIERS de l'appareil dans une playlist (neuve ou existante), dans l'ordre.
export { useImportInto, type ImportIntoHandle, type ImportIntoState, type ImportIntoTarget, type ImportIntoFailure } from "../music/import/useImportInto";
export { fillPlaylist, albumFillItems, type FillItem, type FillPort, type FillResult, type FillTarget } from "../music/import/playlistFill";
export { releasePlaylistOrder, releaseTrackIds } from "../music/import/releaseOrder";
export { useSharedTrackSearch, sharedTrackSearchState, sharedTrackApi, sharedTrackKey, type SharedTrackSearch } from "../music/sharedLinks/useSharedTrackSearch";
export { useSharedLinkSearch, sharedLinkSearchSteps } from "../music/sharedLinks/useSharedLinkSearch";
// Octave — les pages gardées sur l'appareil, communes au web et au mobile (le stockage est un port).
export * from "../music/octaveCache";
export { useOctaveAvailability, octaveAvailabilityOf, type OctaveAvailability, type OctaveAvailabilityInput } from "../music/useOctaveAvailability";
export { useLibraryFirstRows } from "../music/lists/useLibraryFirstRows";
// Octave — gérer une playlist et en retirer des titres, avec l'interface de l'application (web, mobile).
export { usePlaylistRemoval, type PlaylistRemovalEngine, type PlaylistTarget } from "../music/octave/playlists/usePlaylistRemoval";
export { usePlaylistManageGestures, type PlaylistManageHooks } from "../music/octave/playlists/usePlaylistManageGestures";
// Octave — la file d'une session musique sur un moteur, la même pour le web, le bureau et le mobile.
export { buildOctavePlayer, isFromMusicProvider, type OctaveKeptPort, type OctaveReportPacing } from "../music/player/buildOctavePlayer";
export { socketReportPacing, type SocketReportPacing } from "../music/player/socketReportPacing";
export { followSearchWithRadio, RADIO_REFILL_AT, RADIO_MISSES_MAX } from "../music/player/searchRadio";
export { createContinuousGate, followQueueWithSuggestions, type ContinuousGate, type ContinuousPlayDeps, type SuggestionFetch } from "../music/player/continuousPlay";
export { fetchMusicSuggestions, musicSuggestionsApi } from "../music/suggestions/musicSuggestionsApi";
export { useMusicEnrich, enrichPollInterval, ENRICH_PREPARING_POLL_MS, type MusicEnrich } from "../music/suggestions/useMusicEnrich";
export { attachPlayerResume, readSavedPlayback, OCTAVE_PLAYER_KEY, type PlayerResumeDeps } from "../music/player/playerResume";
export { applyOctaveEvent } from "../music/octave/events/octaveEventEffects";
// Octave — les favoris de la bibliothèque (albums, artistes, playlists) et l'ordre de ses rubriques (`music.libraryFavorites`).
export {
  musicShelfApi, useMusicShelvesCapability, useMusicShelves, useToggleShelfFavorite, useSaveShelfOrder, shelfSubjectKey, shelfSubjectFavoritable, shelfFavoriteOf, shelvesAfter,
  type MusicShelfSubject,
} from "../music/useMusicShelves";
export { useAlbumShelf, useArtistShelf, usePlaylistShelf, usePlaylistChooserSections, useLibraryPlaylistOrder, type LibraryShelf } from "../music/useLibraryShelf";
export { useCollectionMenu, type CollectionMenu } from "../music/useCollectionMenu";
