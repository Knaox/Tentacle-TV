/**
 * Le lecteur de l'app Apple TV et Android TV (« Mue TV ») : ce que seul lui dit. Fusionné dans `player.ts` sous `tv`.
 */
export default {
  /** La barre, pour un lecteur d'écran. */
  bar: "Position de lecture",
  /** Au-dessus du titre de la série. */
  episodeLine: "Saison {{season}}, épisode {{episode}}",
  episodeCode: "S{{season}} · É{{episode}}",
  upNext: "À suivre",
  /** La fin d'un épisode : ce qui vient. */
  upNextLong: "À suivre, saison {{season}}, épisode {{episode}}",
  leaveEnd: "Retour à la fiche",
  rateEpisode: "Notez l’épisode que vous venez de voir",
  rateFilm: "Notez le film que vous venez de voir",
  rate: "Noter",
  /** Le volet des épisodes : où l'on en est, et la durée. */
  episodeTitle: "{{number}}. {{title}}",
  episodeSeen: "Vu · {{time}}",
  episodeLeft: "Encore {{count}} min · {{time}}",
  qualityNote: "« Original » lit le fichier tel quel : la meilleure image, si le réseau suit.",
  mbps: "{{value}} Mb/s",
  /** Les pistes, telles qu'on les choisit : la langue, sa version, ce qu'on entend. */
  english: "Anglais",
  trackVersion: "{{language}} {{version}}",
  trackForced: "{{language}}, forcés",
  trackHearing: "{{language}}, malentendants",
  trackDescribed: "{{language}}, audiodescription",
  trackCommentary: "{{language}}, commentaire",
  stereo: "Stéréo",
  mono: "Mono",
  /** La bande-annonce : la ligne au-dessus du titre, et la sortie. */
  trailerVersion: "Bande-annonce, {{version}}",
  openPage: "Voir la fiche",
} as const;
