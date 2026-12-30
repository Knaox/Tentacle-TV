/**
 * The Apple TV and Android TV player (“Mue TV”): what only it says. Merged into `player.ts` under `tv`.
 */
export default {
  /** The bar, for a screen reader. */
  bar: "Playback position",
  /** Above the title of the show. */
  episodeLine: "Season {{season}}, episode {{episode}}",
  episodeCode: "S{{season}} · E{{episode}}",
  upNext: "Up next",
  /** The end of an episode: what comes. */
  upNextLong: "Up next, season {{season}}, episode {{episode}}",
  leaveEnd: "Back to details",
  rateEpisode: "Rate the episode you just watched",
  rateFilm: "Rate the movie you just watched",
  rate: "Rate",
  /** The episodes panel: where you are, and the running time. */
  episodeTitle: "{{number}}. {{title}}",
  episodeSeen: "Watched · {{time}}",
  episodeLeft: "{{count}} min left · {{time}}",
  qualityNote: "“Original” plays the file as is: the best picture, if the network keeps up.",
  mbps: "{{value}} Mb/s",
  /** The tracks, the way you choose them: the language, its version, what you hear. */
  english: "English",
  trackVersion: "{{language}} {{version}}",
  trackForced: "{{language}}, forced",
  trackHearing: "{{language}}, hard of hearing",
  trackDescribed: "{{language}}, audio description",
  trackCommentary: "{{language}}, commentary",
  stereo: "Stereo",
  mono: "Mono",
  /** The trailer: the line above the title, and the way out. */
  trailerVersion: "Trailer, {{version}}",
  openPage: "Open details",
} as const;
