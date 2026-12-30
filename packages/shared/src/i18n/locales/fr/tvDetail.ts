/**
 * Les fiches et la page d'une personne sur les téléviseurs, aux mots de l'artefact « Mue TV ». Le reste se partage avec le
 * bureau (`mueDetail`) et la fiche d'avant (`media`).
 */
export default {
  play: "Lecture",
  resumeAt: "Reprendre à {{time}}",
  resumeEpisode: "Reprendre l’épisode {{episode}}",
  playEpisode: "Lire l’épisode {{episode}}",
  // « Caminandes, saison 1, épisode 3 » : la pastille d'un épisode, qui mène à sa série.
  episodeOf: "{{series}}, saison {{season}}, épisode {{episode}}",
  specialOf: "{{series}}, hors-série {{episode}}",
  years: "{{from}} à {{to}}",
  timeLeft: "Encore {{time}}",
  watched: "Vu",
  billBy: "produite par",
  extras: "Bandes-annonces et extras",
  extra: "Extra",
  // « Collection de 8 films, 2 vus ».
  collectionOf: "Collection de {{films}}",
  sameWaters: "Dans les mêmes eaux",
  // « Films ouverts Blender · 8 films, 2 vus · Trier Année ».
  sort: "Trier",
  sortYear: "Année",
  sortRating: "Meilleures notes",
  sortTitle: "Titre",
  // La page d'une personne.
  personTitles_one: "{{role}}, {{count}} titre dans la bibliothèque.",
  personTitles_other: "{{role}}, {{count}} titres dans la bibliothèque.",
  oldestFirst: "Du plus ancien au plus récent",
  inTheRole: "Dans le rôle de {{role}}",
} as const;
