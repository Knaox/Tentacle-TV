/**
 * Media cards: status markers and hover-revealed actions.
 *
 * Read by EVERY platform, mobile included: no word of the "download" family
 * here (Apple review rule, see `offline.ts`).
 */
export default {
  communityRating: "Community rating {{score}} out of 10",
  userRating: "Your rating {{score}} out of 10",
  status: {
    watchlist: "In my list",
    favorite: "In favorites",
    watched: "Watched",
    // « Sur cet appareil » (bureau, mobile) : le titre gardé, ou des épisodes d'une série.
    onDevice: "On this device",
    onDeviceSome: "Episodes on this device",
  },

  play: "Play",
  resume: "Resume",
  moreInfo: "More info",
  addToWatchlist: "Add to my list",
  removeFromWatchlist: "Remove from my list",
  addToFavorites: "Add to favorites",
  removeFromFavorites: "Remove from favorites",
  markWatched: "Mark as watched",
  markUnwatched: "Mark as unwatched",
  // Le « ⋯ » d'une ligne tactile : la feuille des actions de la carte.
  moreActions: "More actions",
  // La télécommande : sur une carte horizontale (où OK lit), maintenir OK
  // ouvre la feuille d'actions — l'indication du focus (Apple TV).
  holdForOptions: "Hold OK for more options",
  okOpenDetails: "OK: open details",
  okPlay: "OK: play",
  previewPause: "Play/Pause to pause",
  previewResume: "Play/Pause to resume",
  previewMute: "hold to mute",
  previewUnmute: "hold to unmute",

  rateTitle: "Rate this title",
  rateHint: "Tap a star — its left half counts as half a star.",
  ratedHint: "Tap your rating again to remove it.",
  ratingUnavailable: "This title can't be rated: it has no TMDB identifier.",
  // L'échelle horizontale de la télécommande (grand panneau de l'appui maintenu, « Noter » de la fiche).
  notRatedYet: "Not rated yet",
  removeRating: "Remove rating",

  // The "Hold OK" panel (TVs): each row's name, its detail, the state of the
  // rating, and what is said once the gesture is done.
  sheet: {
    watchlist: "My list",
    favorite: "Favorite",
    watched: "Watched",
    details: "More info",
    resumeAt: "at {{time}}",
    episode: "S{{season}} · E{{episode}}",
    series: "Series",
    ratingSaved: "Your rating, saved",
    rated: "Rated {{score}} out of 10",
    ratingRemoved: "Rating removed",
    watchlistOn: "Added to my list",
    watchlistOff: "Removed from my list",
    favoriteOn: "Added to favorites",
    favoriteOff: "Removed from favorites",
    watchedOn: "Marked as watched",
    watchedOff: "Marked as unwatched",
    dismissed: "This title won’t be suggested again",
  },

  // Unified hover (`cardOverlay.ts`): tray extras, and action sheets.
  dismiss: "Not for me",
  keepOffline: "Keep offline",

  // Out-of-library cards (`externalCardOverlay.ts`): My list on arrival, and
  // what to say when the request extension doesn't follow.
  addToWatchlistOnArrival: "Add to my list when it arrives",
  removeFromWatchlistOnArrival: "Don't add it when it arrives",
  watchlistOnArrival: "In my list once it arrives",
  addToFavoritesOnArrival: "Add to favorites when it arrives",
  removeFromFavoritesOnArrival: "Don't add it to favorites when it arrives",
  favoritesOnArrival: "In favorites once it arrives",
  requestSent: "Request sent.",
  requestFailed: "The request didn't go through.",
  watchlistAdded: "Added to my list.",
  watchlistOnArrivalAdded: "It will join my list as soon as it arrives.",
  watchlistFailed: "My list couldn't be updated.",
  favoriteAdded: "Added to favorites.",
  favoriteOnArrivalAdded: "Liked — it will join your favorites as soon as it arrives.",
  favoriteFailed: "Favorites couldn't be updated.",

  // A title MISSING from the library (TVs: a movie's saga) — its badge, and
  // what we say when it's opened.
  notInLibrary: "Not in library",
  notInLibraryNotice: "This title isn't available in your library.",

  // What a GROUPED "Recently added" card brings — the quiet line of its
  // caption (`latestAdditionsLine`). A no-break space ties the number to its
  // noun: on a narrow card the line wraps BEFORE the count, never inside it.
  newEpisodes_one: "{{count}}\u00A0new episode",
  newEpisodes_other: "{{count}}\u00A0new episodes",
  newSeasons_one: "New season",
  newSeasons_other: "{{count}}\u00A0new seasons",
  newSeries: "New series",
  // The group's episode count, always shown: "New season · 8 episodes".
  episodeCount_one: "{{count}}\u00A0episode",
  episodeCount_other: "{{count}}\u00A0episodes",

  // The Home and For You scene (Apple TV, Android TV): what OK does, written next to the key.
  sceneResume: "resume",
  sceneDetails: "see details",
  sceneRequest: "request",
  // What is left of a started title, in the scene and at the foot of a card (“2 h 07 left”).
  timeLeft: "{{time}} left",
  // An episode in the scene: “Season 1, episode 3 · Llamigos”.
  episodePlace: "Season {{season}}, episode {{episode}}",
  // “Watched” row: when a film was watched.
  seenToday: "Watched today",
  seenYesterday: "Watched yesterday",
  seenDay: "Watched on {{day}}",
  seenDate: "Watched on {{date}}",
  // A “latest additions” row when the library name is a known kind (“Latest movies”); otherwise `common:latestAdditions`.
  latestMasculine: "Latest {{name}}",
  latestFeminine: "Latest {{name}}",
} as const;
