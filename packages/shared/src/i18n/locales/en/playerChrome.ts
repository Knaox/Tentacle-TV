/**
 * The rest of the `player` namespace — the Nov. 2026 player chrome (web and desktop). Merged
 * into `player.ts`: no earlier key is renamed, these are ADDED.
 */
export default {
  // "Keep for the whole series" (Nov. 2026 redesign): the tracks menu line says in plain words
  // what is kept — audio, subtitles and their mode.
  keepForSeries: {
    title: "Keep for the whole series",
    aria: "Keep audio and subtitles for the whole series",
    line: "{{audio}}, {{subtitles}} — on every episode of {{series}}, online and offline.",
    thisSeries: "this series",
    fallback: "The audio and subtitles chosen here, on every episode, online and offline.",
    audio: "{{language}} audio",
    audioDefault: "Default audio",
    subtitlesOff: "subtitles off",
    subtitlesAlways: "{{language}} subtitles",
    subtitlesForced: "{{language}} subtitles, forced only",
    subtitlesSigns: "{{language}} subtitles, signs and songs only",
    subtitlesOn: "subtitles on",
  },
  // The player chrome (Nov. 2026 redesign).
  chrome: {
    tracksTitle: "Audio, subtitles and quality",
    // The "Mue" player: the line under an episode's title, and a chapter nobody named (next to the
    // time, and in the bar's preview).
    episodeLine: "Season {{season}}, episode {{episode}}",
    chapter: "Chapter {{number}}",
    // The episode shelf: what is left of a started episode.
    episodes: {
      left_one: "{{count}} min left",
      left_other: "{{count}} min left",
    },
    // The tracks and quality menu: what you pick, and what it changes, in plain words.
    choices: {
      off: "None",
      nowConverted: "Your server is converting the picture",
      nowConvertedDetail: "It is lighter than the original file.",
      original: "Original",
      originalDetail: "The file as is, the best picture",
      lighter: "Lighter",
      lighterDetail: "Converted by your server, for a slow connection. Starting takes a little longer.",
      auto: "Picked for you",
      perHour: "{{size}} GB per hour",
      perHourSmall: "{{size}} MB per hour",
      // A title kept on the device: nothing to choose, and we say so.
      kept: "Kept on this device",
      keptDetail: "You are watching the file kept here, without going through your server: its quality does not change.",
      keptLight: "Lighter",
      keptLightDetail: "The lighter version you chose to keep",
      quality1080pHigh: "Very sharp",
      quality1080p: "Sharp",
      quality720p: "Sharp on a small screen",
      quality540p: "Slightly blurry",
      quality360p: "Blurry, but plays anywhere",
    },
    // Waiting for playback: what is going on, in plain words (after three seconds).
    wait: {
      asking: "Your server is looking for the film",
      preparingFilm: "Your server is preparing the film",
      preparingEpisode: "Your server is preparing the episode",
      preparingNext: "Your server is preparing what comes next",
      opening: "The connection to your server is slow",
      loading: "The picture is on its way",
      next: "The rest is on its way",
      trailer: "The trailer is on its way",
    },
  },
} as const;
