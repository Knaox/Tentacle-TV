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
    // time, and in the ribbon's bubble).
    episodeLine: "Season {{season}}, episode {{episode}}",
    chapter: "Chapter {{number}}",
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
