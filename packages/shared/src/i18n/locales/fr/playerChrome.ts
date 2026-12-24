/**
 * La suite de l'espace `player` — l'habillage du lecteur de la refonte de nov. 2026 (web et
 * bureau). Fusionnée dans `player.ts` : aucune clé d'avant n'y est renommée, celles-ci s'AJOUTENT.
 */
export default {
  // « Garder pour toute la série » (refonte de nov. 2026) : la ligne du menu des pistes dit EN
  // TOUTES LETTRES ce qui est gardé — l'audio, les sous-titres et leur mode.
  keepForSeries: {
    title: "Garder pour toute la série",
    aria: "Garder l'audio et les sous-titres pour toute la série",
    line: "{{audio}}, {{subtitles}} — à chaque épisode de {{series}}, en ligne comme hors ligne.",
    thisSeries: "cette série",
    fallback: "L'audio et les sous-titres choisis ici, à chaque épisode, en ligne comme hors ligne.",
    audio: "Audio {{language}}",
    audioDefault: "Audio par défaut",
    subtitlesOff: "sous-titres désactivés",
    subtitlesAlways: "sous-titres {{language}}",
    subtitlesForced: "sous-titres {{language}}, forcés seulement",
    subtitlesSigns: "sous-titres {{language}}, panneaux et chansons seulement",
    subtitlesOn: "sous-titres activés",
  },
  // L'habillage du lecteur (refonte de nov. 2026).
  chrome: {
    tracksTitle: "Audio, sous-titres et qualité",
    // Le lecteur de la « Mue » : la ligne sous le titre d'un épisode, et un chapitre que personne
    // n'a nommé (à côté du temps, et dans l'aperçu de la barre).
    episodeLine: "Saison {{season}}, épisode {{episode}}",
    chapter: "Chapitre {{number}}",
    // Le rayon des épisodes : ce qu'il reste d'un épisode commencé.
    episodes: {
      left_one: "Reste {{count}} min",
      left_other: "Reste {{count}} min",
    },
    // Le menu des pistes et de la qualité : ce qu'on choisit, et ce que ça change, sans jargon.
    choices: {
      off: "Aucun",
      nowConverted: "Votre serveur convertit l'image",
      nowConvertedDetail: "Elle est plus légère que le fichier d'origine.",
      original: "D'origine",
      originalDetail: "Le fichier tel quel, la meilleure image",
      lighter: "Plus légères",
      lighterDetail: "Converties par votre serveur, pour une connexion lente. Le départ prend un peu plus de temps.",
      auto: "Choisie pour vous",
      perHour: "{{size}} Go par heure",
      perHourSmall: "{{size}} Mo par heure",
      // Un titre gardé sur l'appareil : rien n'y est à choisir, et on le dit.
      kept: "Gardé sur cet appareil",
      keptDetail: "Vous regardez le fichier gardé ici, sans passer par votre serveur : sa qualité ne change pas.",
      keptLight: "Allégée",
      keptLightDetail: "La version plus légère que vous avez choisi de garder",
      quality1080pHigh: "Très nette",
      quality1080p: "Nette",
      quality720p: "Nette sur un petit écran",
      quality540p: "Un peu floue",
      quality360p: "Floue, mais elle passe partout",
    },
    // L'attente d'une lecture : ce qui se passe, dit simplement (après trois secondes).
    wait: {
      asking: "Votre serveur cherche le film",
      preparingFilm: "Votre serveur prépare le film",
      preparingEpisode: "Votre serveur prépare l'épisode",
      preparingNext: "Votre serveur prépare la suite",
      opening: "La connexion au serveur est lente",
      loading: "L'image arrive",
      next: "La suite arrive",
      trailer: "La bande-annonce arrive",
    },
  },
} as const;
