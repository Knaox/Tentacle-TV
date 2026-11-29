// Lot « lecteur » (propriétaire : `lecteur`) — l'habillage du lecteur : commandes à l'encre, panneaux, passages.
// ⚠️ Échap QUITTE la lecture et « Plein écran » prendrait l'écran : aucun état ne s'en sert (`rest: false`).
const zone = "lecteur";
const owner = "lecteur";
const show = { move: [700, 420], wait: 500 };
const pause = { key: " ", wait: 500 };
// Sous verre, un panneau n'a pas `role=dialog` : « Fermer » se cherche parmi tous les boutons.
const close = [{ click: { css: "button", label: "Fermer" }, wait: 400 }];
const hoverState = (name, label, title) => ({ name, title, steps: [show, { hover: { label }, wait: 1100 }] });
const shortcuts = ["Espace : lecture / pause", "← / → : reculer / avancer", "↑ / ↓ : volume", "M : couper le son", "F : plein écran",
  "Échap : quitter la lecture (ou fermer un panneau)", "voir `global/RACCOURCIS.md` pour la liste lue dans le code"];

const common = [
  { name: "lecture-commandes", title: "En lecture, commandes visibles", steps: [pause, show], after: [pause] },
  { name: "commandes-masquees", title: "En lecture, commandes masquées (pointeur immobile 4,5 s)", steps: [pause, { out: true, wait: 4500 }], after: [show, pause, show] },
  { name: "panneau-parametres", title: "Panneau « Audio, sous-titres et qualité »", steps: [show, { click: { label: "Paramètres" }, wait: 800 }], after: close },
  { name: "panneau-parametres-survol", title: "Panneau des pistes, une ligne survolée", steps: [show, { click: { label: "Paramètres" }, wait: 700 }, { hover: { css: "[role=menuitemradio]", index: 1 }, wait: 600 }], after: close },
  { name: "menu-vitesse", title: "Menu « Vitesse de lecture »", steps: [show, { click: { label: "Vitesse de lecture" }, wait: 800 }], after: [...close, show] },
  { name: "volume", title: "Survol du son : le curseur du volume à gauche du bouton", steps: [show, { hover: { css: "button[aria-label$=' le son']" }, wait: 1100 }] },
  { name: "barre-survol", title: "Survol de la barre de progression (bulle de l'heure / vignette)", steps: [show, { hover: ".pl-seek, .lgp-scrub__zone", dx: 180, wait: 1100 }] },
  { name: "temoin-lecture", title: "Le témoin « lecture » au centre (Espace depuis la pause), à plusieurs instants", steps: [show, pause], frames: [60, 180, 400, 800] },
  { name: "temoin-pause", title: "Le témoin « pause » au centre (Espace depuis la lecture), à plusieurs instants", steps: [show, pause], frames: [60, 180, 400, 800] },
  hoverState("survol-retour", "Retour", "Survol de « Retour »"),
  hoverState("survol-reculer", "Reculer de 10 s", "Survol de « Reculer de 10 s »"),
  { name: "survol-lecture", title: "Survol de lecture / pause", steps: [show, { hover: "button[aria-label='Lecture'], button[aria-label='Pause']", wait: 1100 }] },
  hoverState("survol-avancer", "Avancer de 30 s", "Survol de « Avancer de 30 s »"),
  hoverState("survol-vitesse", "Vitesse de lecture", "Survol de « Vitesse de lecture »"),
  hoverState("survol-parametres", "Paramètres", "Survol de « Paramètres »"),
  hoverState("survol-incrustation", "Lecture en incrustation", "Survol de « Lecture en incrustation »"),
  hoverState("survol-plein-ecran", "Plein écran", "Survol de « Plein écran » (jamais cliqué)"),
  { name: "temoin-saut", title: "La pilule de saut (← : −10 s), à plusieurs instants", steps: [show, { key: "ArrowLeft", wait: 100 }], frames: [60, 180, 400, 800] },
];

export const lecteur = [
  { id: "film", zone, owner, title: "Lecteur — un film (Metropolis), en pause, commandes visibles", path: (i) => (i.film ? `/watch/${i.film}` : null), reset: ["film"], wait: 4500, tiles: false, rest: false,
    notes: "La vidéo est la couche mpv SOUS la page (mire du banc) ; l'image de base est prise en PAUSE, commandes visibles.",
    shortcuts, pre: [show, pause, show], states: common, post: [{ eval: "history.back(), true", wait: 800 }] },
  { id: "episode", zone, owner, title: "Lecteur — un épisode (Breaking Bad) : « Épisode suivant », « Épisodes »", path: (i) => (i.episode ? `/watch/${i.episode}` : null), reset: ["episode"], wait: 4500, tiles: false, rest: false,
    shortcuts, pre: [show, pause, show],
    states: [
      { name: "panneau-episodes", title: "Panneau « Épisodes »", steps: [show, { click: { label: "Épisodes" }, wait: 900 }], after: close },
      { name: "panneau-episodes-saison", title: "Panneau « Épisodes », une autre saison choisie", steps: [show, { click: { label: "Épisodes" }, wait: 800 }, { click: { css: "[role=tab]", text: "Season 1" }, wait: 1000 }], after: close },
      hoverState("survol-episode-suivant", "Épisode suivant", "Survol de « Épisode suivant »"),
      { name: "panneau-parametres", title: "Panneau « Audio, sous-titres et qualité » (audio, mémoire de la série, qualité)", steps: [show, { click: { label: "Paramètres" }, wait: 800 }], after: close },
    ], post: [{ eval: "history.back(), true", wait: 800 }] },
  { id: "passages", zone, owner, title: "Lecteur — un épisode à passages : « Passer l'intro », puis le générique et l'épisode suivant", path: (i) => (i.passageEpisode ? `/watch/${i.passageEpisode}` : null), reset: ["passageEpisode"], wait: 6500, tiles: false, rest: false,
    notes: "Épisode de 90 s : intro 5-20 s, générique 75-90 s. L'image de base est prise EN LECTURE, pendant l'intro : la pilule « Passer l'intro dans N s » (saut automatique allumé, son décompte).",
    shortcuts, pre: [show],
    states: [
      { name: "generique", title: "Dans le générique (clic à ~88 % de la barre) : « Épisode suivant » et son décompte", steps: [show, { click: ".pl-seek, .lgp-scrub__zone", dx: 520, wait: 2500 }, show] },
      { name: "generique-2s", title: "Deux secondes plus tard (le décompte avance)", steps: [{ move: [640, 380], wait: 2000 }] },
    ], post: [{ eval: "history.back(), true", wait: 800 }] },
];
