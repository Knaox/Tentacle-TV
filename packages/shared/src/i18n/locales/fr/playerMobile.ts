/**
 * Le lecteur du téléphone et de la tablette (« Mue mobile ») : ce que seul lui dit. Fusionné dans `player.ts` sous `mobile`.
 */
export default {
  close: "Quitter le lecteur",
  nextIn: "À suivre dans {{seconds}} s",
  justWatched: "Vous venez de voir",
  rate: "Votre note",
  rated: "{{score}} étoiles sur 5",
  watchAgain: "Revoir",
  done: "Terminé",
  // Les outils sous la barre : un mot, il tient sous son icône.
  rotate: "Tourner",
  languages: "Langues",
  group: "Groupe",
  auto: "Automatique",
  autoNote: "S'adapte à la connexion",
  season: "Saison {{number}}",
  special: "Épisodes spéciaux",
  specialEpisode: "Épisode spécial {{episode}}",
  // Sous la question « Vous regardez encore ? ».
  stillWatching_one: "Sans réponse, la lecture se met en pause dans {{count}} s.",
  stillWatching_other: "Sans réponse, la lecture se met en pause dans {{count}} s.",
  episodesFailed: "Les épisodes n'ont pas pu se charger.",
} as const;
