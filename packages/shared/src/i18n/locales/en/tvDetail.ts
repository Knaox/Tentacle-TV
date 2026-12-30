/**
 * Les fiches et la page d'une personne sur les téléviseurs, aux mots de l'artefact « Mue TV ». Le reste se partage avec le
 * bureau (`mueDetail`) et la fiche d'avant (`media`).
 */
export default {
  play: "Play",
  resumeAt: "Resume at {{time}}",
  resumeEpisode: "Resume episode {{episode}}",
  playEpisode: "Play episode {{episode}}",
  // « Caminandes, saison 1, épisode 3 » : la pastille d'un épisode, qui mène à sa série.
  episodeOf: "{{series}}, season {{season}}, episode {{episode}}",
  specialOf: "{{series}}, special {{episode}}",
  years: "{{from}} to {{to}}",
  timeLeft: "{{time}} left",
  watched: "Watched",
  billBy: "produced by",
  extras: "Trailers and extras",
  extra: "Extra",
  // « Collection de 8 films, 2 vus ».
  collectionOf: "Collection of {{films}}",
  sameWaters: "In the same waters",
  // « Films ouverts Blender · 8 films, 2 vus · Trier Année ».
  sort: "Sort",
  sortYear: "Year",
  sortRating: "Top rated",
  sortTitle: "Title",
  // La page d'une personne.
  personTitles_one: "{{role}}, {{count}} title in the library.",
  personTitles_other: "{{role}}, {{count}} titles in the library.",
  oldestFirst: "Oldest to newest",
  inTheRole: "As {{role}}",
} as const;
