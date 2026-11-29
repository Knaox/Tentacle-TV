// Les lots de `gestes.mjs` : un état de la référence (`ref` = `<zone>/<route>`, `state` = `etat-<state>.png`), l'adresse
// où le jouer (`go`, éventuellement fonction des identifiants du banc) et ses étapes (repères du canal de banc : `find`
// clique, `hover` survole ; `x`/`y` en points de la FENÊTRE — la page de CEF commence 38 pt plus bas, sous la bande
// de titre). `modes` : restreint à `serveur` ou `direct`.
const lib = (ids) => `/library/${ids.libFilms}`;
const film = (ids) => `/media/${ids.film}`;
const serie = (ids) => `/media/${ids.serie}`;

export const GESTURES = {
  barre: [
    { ref: "coquille/barre-du-haut", state: "menu-compte", go: "/", steps: [{ find: "nav-avatar" }] },
    { ref: "coquille/barre-du-haut", state: "menu-plus", go: "/", steps: [{ find: "nav-more" }] },
    { ref: "coquille/barre-du-haut", state: "notifications", go: "/", steps: [{ find: "nav-bell" }] },
    { ref: "coquille/barre-du-haut", state: "watch-together", go: "/", steps: [{ find: "nav-wt" }] },
    { ref: "coquille/barre-du-haut", state: "palette", go: "/", steps: [{ key: "cmd-k" }] },
    { ref: "coquille/barre-du-haut", state: "palette-saisie", go: "/", steps: [{ key: "cmd-k" }, { wait: 300 }, { type: "metro" }], settle: 1500 },
    { ref: "coquille/barre-du-haut", state: "survol-onglet", go: "/", steps: [{ hover: "nav-tab-recommendations" }] },
    { ref: "coquille/barre-du-haut", state: "survol-avatar", go: "/", steps: [{ hover: "nav-avatar" }] },
    { ref: "coquille/barre-du-haut", state: "survol-mode-musique", go: "/", steps: [{ hover: "nav-octave" }], settle: 1400 },
    { ref: "coquille/barre-du-haut", state: "defilee-900", go: "/", steps: [{ wheel: -900 }], settle: 1200 },
  ],
  bibliotheque: [
    { ref: "parcourir/bibliotheque-films", state: "survol-affiche", go: lib, steps: [{ hover: null, x: 120, y: 668 }, { hover: null, x: 121, y: 670 }], settle: 1300 },
    { ref: "parcourir/bibliotheque-films", state: "menu-tri", go: lib, steps: [{ find: "library.sort" }] },
    { ref: "parcourir/bibliotheque-films", state: "filtre-genres", go: lib, steps: [{ find: "library.genres" }] },
    { ref: "parcourir/bibliotheque-films", state: "filtre-annee", go: lib, steps: [{ find: "library.year" }] },
    { ref: "parcourir/bibliotheque-films", state: "filtre-note", go: lib, steps: [{ find: "library.rating" }] },
    { ref: "parcourir/bibliotheque-films", state: "filtre-plateformes", go: lib, steps: [{ find: "library.platforms" }] },
    { ref: "parcourir/bibliotheque-films", state: "filtre-non-vus", go: lib, steps: [{ find: "library.status.IsUnplayed" }], settle: 1200 },
    { ref: "parcourir/bibliotheque-films", state: "recherche-saisie", go: lib, steps: [{ x: 289, y: 488 }, { type: "char" }], settle: 1400 },
  ],
  fiche: [
    { ref: "fiche/film", state: "survol-lecture", go: film, steps: [{ hover: "detail.play" }] },
    { ref: "fiche/film", state: "regarder-ensemble", go: film, steps: [{ find: "detail.together" }], settle: 1200 },
    { ref: "fiche/film", state: "garder-hors-ligne", go: film, steps: [{ find: "detail.offline" }], settle: 1200 },
    { ref: "fiche/film", state: "infos-techniques", go: film, steps: [{ find: "detail.tech" }], settle: 1200 },
    { ref: "fiche/film", state: "voir-plus", go: film, steps: [{ find: "detail.overview-toggle" }], settle: 1000 },
    { ref: "fiche/film", state: "affiche-agrandie", go: film, steps: [{ find: "detail.images" }], settle: 1200 },
    { ref: "fiche/film", state: "survol-note", go: film, steps: [{ hover: "detail.rate.4" }] },
    { ref: "fiche/film", state: "defilee-400", go: film, steps: [{ wheel: -400 }], settle: 1200 },
    { ref: "fiche/serie", state: "garder-serie", go: serie, steps: [{ find: "detail.offline" }], settle: 1200 },
    { ref: "fiche/serie", state: "selection", go: serie, steps: [{ wheel: -700 }], settle: 1200 },
  ],
  lecteur: [
    { ref: "lecteur/film", state: "lecture-commandes", go: (ids) => `/watch/${ids.film}`, steps: [{ wait: 4000 }, { hover: null, x: 700, y: 500 }, { hover: null, x: 720, y: 520 }], settle: 600 },
    { ref: "lecteur/film", state: "panneau-parametres", go: (ids) => `/watch/${ids.film}`, steps: [{ wait: 4000 }, { hover: null, x: 700, y: 500 }, { find: "player.settings" }], settle: 900 },
    { ref: "lecteur/film", state: "menu-vitesse", go: (ids) => `/watch/${ids.film}`, steps: [{ wait: 4000 }, { hover: null, x: 700, y: 500 }, { find: "player.speed" }], settle: 900 },
    { ref: "lecteur/film", state: "barre-survol", go: (ids) => `/watch/${ids.film}`, steps: [{ wait: 4000 }, { hover: null, x: 700, y: 500 }, { hover: "player.timeline" }], settle: 1500 },
    { ref: "lecteur/film", state: "volume", go: (ids) => `/watch/${ids.film}`, steps: [{ wait: 4000 }, { hover: null, x: 700, y: 500 }, { hover: "player.mute" }], settle: 900 },
  ],
  octave: [
    { ref: "octave/octave-album", state: "survol-piste", go: (ids) => `/octave/album/${ids.album}`, steps: [{ hover: null, x: 400, y: 420 }, { hover: null, x: 402, y: 421 }], settle: 700 },
    { ref: "octave/octave-album", state: "ecoute", go: (ids) => `/octave/album/${ids.album}`, steps: [{ find: "octave-play-all" }, { wait: 2500 }], settle: 600 },
    { ref: "octave/octave-album", state: "file", go: (ids) => `/octave/album/${ids.album}`, steps: [{ find: "octave-play-all" }, { wait: 2000 }, { x: 1275, y: 846 }], settle: 900 },
  ],
  recherche: [
    { ref: "parcourir/recherche-resultats", state: "onglet-films", go: "/search?q=metro", steps: [{ x: 142, y: 217 }], settle: 900 },
    { ref: "parcourir/recherche-resultats", state: "onglet-personnes", go: "/search?q=metro", steps: [{ x: 382, y: 217 }], settle: 900 },
    { ref: "parcourir/pour-vous", state: "survol-onglet", go: "/recommendations", steps: [{ hover: null, x: 223, y: 147 }], settle: 700 },
    { ref: "parcourir/recherche", state: "survol-genre", go: "/search", steps: [{ hover: null, x: 120, y: 300 }], settle: 700 },
  ],
};
