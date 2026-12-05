/**
 * Octave — les mots des SUGGESTIONS (espace `music`, clé `suggestions`, vague 4M) : la lecture continue et
 * « Enrichir » une playlist. Communs au bureau, au web et au mobile — jamais le mot « download ».
 */
export default {
  badge: "Suggestion",
  continuous: {
    label: "Autoplay",
    hint: "When the queue ends, Octave keeps going with tracks picked for you. No effect while repeat is on.",
    heading: "Suggested next",
  },
  enrich: {
    label: "Enrich",
    hint: "Tracks picked for you slip into the playlist. They are not added to it.",
    turnOn: "Turn on Enrich",
    turnOff: "Turn off Enrich",
    refresh: "Other suggestions",
    add: "Add to playlist",
    block: "Don't suggest again",
    preparing: "Looking for suggestions…",
    empty: "No suggestions for now.",
    added: "Added to the playlist",
    blocked: "This track won't be suggested again",
    failed: "Suggestions aren't responding right now.",
    keptAfter_one: "Kept on this device after {{count}} full listen",
    keptAfter_other: "Kept on this device after {{count}} full listens",
  },
};
