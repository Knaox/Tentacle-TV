// Lot « parcourir » (propriétaire : `parcourir`) — accueil, cartes et leur survol, bibliothèques, Ma liste,
// favoris, recherche, « Pour vous », Affiner.
const zone = "parcourir";
const owner = "parcourir";
const tile = (index = 1) => ({ css: ".media-tile", index });
const frames = [120, 300, 600];
const lib = (key) => (i) => (i[key] ? `/library/${i[key]}` : null);
const text = (t, css = "button") => ({ css, text: t });

const libraryStates = [
  { name: "survol-affiche", title: "Survol d'une affiche : le plateau d'actions", steps: [{ hover: tile(1), wait: 1100 }], frames },
  { name: "survol-plateau-bouton", title: "Survol d'un bouton du plateau", steps: [{ hover: tile(1), wait: 900 }, { hover: { css: ".media-tile button", index: 1 }, wait: 700 }] },
  { name: "menu-tri", title: "Menu de tri ouvert", steps: [{ click: { css: "button[aria-haspopup]", text: "Titre" }, wait: 700 }] },
  { name: "filtre-genres", title: "Filtre « Genres » ouvert", steps: [{ click: text("Genres"), wait: 700 }] },
  { name: "filtre-annee", title: "Filtre « Année » ouvert", steps: [{ click: text("Année"), wait: 700 }] },
  { name: "filtre-note", title: "Filtre « Note minimum » ouvert", steps: [{ click: text("Note minimum"), wait: 700 }] },
  { name: "filtre-plateformes", title: "Filtre « Plateformes » ouvert", steps: [{ click: text("Plateformes"), wait: 700 }] },
  { name: "filtre-non-vus", title: "Filtre rapide « Non vus » actif", steps: [{ click: text("Non vus"), wait: 1200 }], after: [{ click: text("Tous"), wait: 700 }] },
  { name: "recherche-saisie", title: "Recherche dans la bibliothèque (« ch »)", steps: [{ click: "main input, input[placeholder^=Rechercher]" }, { type: "ch", wait: 1500 }], reload: true },
  { name: "ordre-inverse-survol", title: "Survol de « Inverser l'ordre »", steps: [{ hover: { label: "Ordre croissant — inverser" }, wait: 900 }] },
];

export const accueil = [
  { id: "accueil", zone, owner, title: "Accueil — bannière, « Là où vous en étiez », rangées", path: "/",
    shortcuts: ["⌘K ou « / » : recherche", "← / → sur la bannière au focus : titre précédent / suivant"],
    states: [
      { name: "survol-vignette", title: "Survol d'une vignette 16:9 (« Là où vous en étiez ») : plateau", steps: [{ hover: { css: "section[aria-label^='Là où'] .media-tile, section[aria-label^='Là où'] [role=img]", index: 0 }, wait: 1100 }], frames },
      { name: "survol-affiche", title: "Survol d'une affiche de rangée : plateau, flèches de la rangée", steps: [{ hover: { css: "section[aria-label^='Derniers ajouts'] .media-tile", index: 1 }, wait: 1100 }], frames },
      { name: "rangee-fleche", title: "Rangée avancée par sa flèche", steps: [{ hover: { css: "section[aria-label^='Derniers ajouts'] .media-tile", index: 1 }, wait: 700 }, { click: { css: "section[aria-label^='Derniers ajouts'] button[aria-label*=uivant], section[aria-label^='Derniers ajouts'] button[aria-label*=droite]", index: 0 }, wait: 900 }] },
      { name: "banniere-suivante", title: "Bannière : titre suivant (le fondu)", steps: [{ click: { css: "[aria-label='À la une'] button", label: "Suivant" }, wait: 1500 }], frames: [100, 400, 800, 1300] },
      { name: "banniere-survol-lecture", title: "Bannière : « Lecture » survolé", steps: [{ hover: { css: "[aria-label='À la une'] button", text: "Lecture" }, wait: 700 }] },
      { name: "banniere-survol-infos", title: "Bannière : « Plus d'infos » survolé", steps: [{ hover: { css: "[aria-label='À la une'] button", text: "Plus d'infos" }, wait: 700 }] },
      { name: "banniere-survol-rond", title: "Bannière : un rond d'action survolé", steps: [{ hover: { css: "[aria-label='À la une'] button", label: "Ajouter à ma liste" }, wait: 1000 }] },
      { name: "banniere-survol-fleche", title: "Bannière : la flèche « Suivant » survolée", steps: [{ hover: { css: "[aria-label='À la une'] button", label: "Suivant" }, wait: 700 }] },
      { name: "tout-voir-survol", title: "« Tout voir » survolé", steps: [{ hover: { css: "a", text: "Tout voir" }, wait: 700 }] },
    ] },
  { id: "accueil-apercu", zone, owner, title: "Accueil — aperçu de la bande-annonce au survol (mini-carte)", path: "/", keys: { tentacle_trailer_previews: "1" }, reload: "/", tiles: false,
    notes: "Aperçus allumés (défaut de la référence). La mini-carte paraît après le délai réglé (800 ms) ; la vidéo se joue DANS son cadre (`data-video-hole`).",
    states: [
      { name: "apercu-vignette", title: "Survol tenu de « Metropolis » (16:9) : la mini-carte d'aperçu", steps: [{ hover: { css: "section[aria-label^='Là où'] [role=img][aria-label='Metropolis'], [role=img][aria-label='Metropolis']", index: 0 }, wait: 4500 }], frames: [300, 900, 1500, 2500, 4000] },
      { name: "apercu-affiche", title: "Survol tenu d'une affiche de rangée : la mini-carte d'aperçu", steps: [{ hover: { css: "section[aria-label^='Derniers ajouts'] .media-tile", index: 1 }, wait: 4500 }], frames: [300, 900, 1500, 2500, 4000] },
      { name: "apercu-carte-suivante", title: "D'une carte à la suivante (l'aperçu suit)", steps: [{ hover: { css: "section[aria-label^='Derniers ajouts'] .media-tile", index: 1 }, wait: 2500 }, { hover: { css: "section[aria-label^='Derniers ajouts'] .media-tile", index: 2 }, wait: 3500 }], frames: [300, 900, 1800, 3000] },
    ], post: [{ eval: "localStorage.setItem('tentacle_trailer_previews', '0'), true" }] },
];

export const bibliotheque = [
  { id: "bibliotheque-films", zone, owner, title: "Bibliothèque — Films (22 titres, bannière de la bibliothèque)", path: lib("libFilms"), states: libraryStates },
  { id: "bibliotheque-films-banc", zone, owner, title: "Bibliothèque — Films banc (100 titres : grille longue, chargement à l'approche)", path: lib("libFilmsBanc"),
    states: [{ name: "survol-affiche", title: "Survol d'une affiche", steps: [{ hover: tile(8), wait: 1100 }] }] },
  { id: "bibliotheque-series", zone, owner, title: "Bibliothèque — Séries", path: lib("libSeries"),
    states: [{ name: "survol-affiche", title: "Survol d'une série : plateau", steps: [{ hover: tile(0), wait: 1100 }] }, { name: "filtre-genres", title: "Filtre « Genres » ouvert", steps: [{ click: text("Genres"), wait: 700 }] }] },
  { id: "bibliotheque-mixte", zone, owner, title: "Bibliothèque — Mixte (films et séries)", path: lib("libMixte") },
  { id: "bibliotheque-passages", zone, owner, title: "Bibliothèque — Passages (une série)", path: lib("libPassages") },
  { id: "bibliotheque-vide", zone, owner, title: "Bibliothèque — aucun résultat (recherche sans réponse)", path: lib("libFilms"), tiles: false,
    pre: [{ click: "main input, input[placeholder^=Rechercher]" }, { type: "zzzqqq", wait: 1800 }] },
  { id: "bibliotheque-collections", zone, owner, title: "Bibliothèque « Collections » par son adresse : page introuvable", path: lib("libCollections"),
    notes: "La référence n'a pas d'onglet pour une bibliothèque de collections : son adresse rend « Page introuvable »." },
  { id: "bibliotheque-musique", zone, owner, title: "Bibliothèque « Musique » par son adresse : page introuvable (la musique est dans Octave)", path: lib("libMusique") },
];

export const listes = [
  { id: "ma-liste", zone, owner, title: "Ma liste", path: "/watchlist",
    states: [
      { name: "survol-affiche", title: "Survol d'une affiche", steps: [{ hover: tile(0), wait: 1100 }] },
      { name: "termines", title: "Onglet « Terminés »", steps: [{ click: text("Terminés"), wait: 900 }], after: [{ click: text("Tout"), wait: 600 }] },
      { name: "selection", title: "Mode « Sélectionner »", steps: [{ click: text("Sélectionner"), wait: 800 }], reload: true },
      { name: "partager", title: "« Partager ma liste »", steps: [{ click: text("Partager ma liste"), wait: 1200 }], reload: true },
      { name: "vue-liste", title: "Vue en liste", steps: [{ click: { css: "button[aria-label=Liste], button[title=Liste]", index: 0 }, wait: 900 }], after: [{ click: { css: "button[aria-label=Grille], button[title=Grille]", index: 0 }, wait: 600 }] },
      { name: "menu-tri", title: "Menu de tri", steps: [{ click: { css: "button[aria-haspopup]", text: "Titre" }, wait: 700 }] },
    ] },
  { id: "favoris", zone, owner, title: "Mes favoris", path: "/favorites",
    states: [
      { name: "regrouper-type", title: "Regroupés par type", steps: [{ click: text("Type"), wait: 1000 }], after: [{ click: text("Aucun"), wait: 600 }] },
      { name: "regrouper-genre", title: "Regroupés par genre", steps: [{ click: text("Genre"), wait: 1000 }], after: [{ click: text("Aucun"), wait: 600 }] },
      { name: "regrouper-decennie", title: "Regroupés par décennie", steps: [{ click: text("Décennie"), wait: 1000 }], after: [{ click: text("Aucun"), wait: 600 }] },
      { name: "selection", title: "Mode « Sélectionner »", steps: [{ click: text("Sélectionner"), wait: 800 }], reload: true },
      { name: "partager", title: "« Partager mes titres likés »", steps: [{ click: text("Partager mes titres"), wait: 1200 }], reload: true },
      { name: "survol-affiche", title: "Survol d'une affiche", steps: [{ hover: tile(3), wait: 1100 }] },
    ] },
];

export const recherche = [
  { id: "recherche", zone, owner, title: "Recherche — vide (genres à parcourir)", path: "/search", shortcuts: ["⌘K ou « / » : la palette ; Entrée dans la palette : tous les résultats"],
    states: [
      { name: "focus", title: "Champ au focus", steps: [{ click: "input[type=search], input:not([type=hidden])" }] },
      { name: "survol-genre", title: "Un genre survolé", steps: [{ hover: { css: "a, button", text: "Comédie" }, wait: 700 }] },
    ] },
  { id: "recherche-resultats", zone, owner, title: "Recherche — « metro » (meilleur résultat, onglets)", path: "/search?q=metro",
    states: [
      { name: "onglet-films", title: "Onglet « Films »", steps: [{ click: { css: "button, [role=tab], [role=radio]", text: "Films" }, wait: 900 }], reload: true },
      { name: "onglet-personnes", title: "Onglet « Personnes »", steps: [{ click: { css: "button, [role=tab], [role=radio]", text: "Personnes" }, wait: 900 }], reload: true },
      { name: "survol-resultat", title: "Meilleur résultat survolé", steps: [{ hover: { css: "button", text: "Détails" }, wait: 700 }] },
    ] },
  { id: "recherche-large", zone, owner, title: "Recherche — « a » (beaucoup de résultats, toutes les sections)", path: "/search?q=a" },
  { id: "recherche-genre", zone, owner, title: "Recherche — un genre choisi", path: "/search", pre: [{ click: { css: "a, button", text: "Comédie" }, wait: 1500 }] },
  { id: "recherche-vide", zone, owner, title: "Recherche — aucun résultat", path: "/search?q=zzzqqqxx" },
];

export const pourVous = [
  { id: "pour-vous", zone, owner, title: "« Pour vous » (sans clé TMDB au banc : état « pas encore activées », rangées de la bibliothèque)", path: "/recommendations",
    notes: "Le banc n'a pas de clé TMDB : la référence montre l'avis « pas encore activées » et les rangées tirées de la bibliothèque. L'état ACTIVÉ (rangées TMDB, « Tendances actuelles ») manque à la référence.",
    states: [
      { name: "filtres", title: "« Filtres » ouvert", steps: [{ click: text("Filtres"), wait: 900 }] },
      { name: "survol-affiche", title: "Survol d'une affiche", steps: [{ hover: tile(1), wait: 1100 }] },
      { name: "survol-onglet", title: "Onglet « Affiner » survolé", steps: [{ hover: { css: "a, button", text: "Affiner" }, wait: 600 }] },
    ] },
  { id: "affiner", zone, owner, title: "Affiner (la pile à juger) — rien n'est jugé", path: "/recommendations/refine",
    shortcuts: ["← : pas pour moi", "→ : j'aime", "↑ : coup de cœur", "↓ : passer", "Z : annuler", "Espace : synopsis"],
    states: [
      { name: "survol-jaime", title: "« J'aime » survolé", steps: [{ hover: { css: "button[aria-label*=aime], button[title*=aime]", index: 0 }, wait: 700 }] },
      { name: "synopsis", title: "Synopsis de la carte (Espace)", steps: [{ key: " ", wait: 900 }], after: [{ key: " ", wait: 500 }] },
      { name: "survol-carte", title: "Carte survolée", steps: [{ move: [796, 730], wait: 800 }] },
    ] },
];

// D-17 — la bannière de « Pour vous » : MAQUETTE (à jouer avec `REF_RECO_SPOTLIGHT=1`, voir `host.mjs`). Le banc n'a
// pas de clé TMDB ; la page de reco du serveur est rendue enrichie (rangée `forYou`, `featured`) pour que CEF monte
// SA bannière (`RecoSpotlight`) sur des titres réels de la bibliothèque.
export const pourVousUne = [
  { id: "pour-vous-banniere", zone, owner, title: "« Pour vous » — la bannière en tête (MAQUETTE : page de reco enrichie, banc sans TMDB)", path: "/recommendations", wait: 1500,
    notes: "MAQUETTE : `REF_RECO_SPOTLIGHT=1`. Cadre, couches, animations : CEF. Contenu : la première rangée réelle reprise en `forYou`, son premier titre à la une. Chez Damien (clé TMDB), le contenu vient de TMDB.",
    states: [
      { name: "survol-alternative", title: "« Ou bien » : une alternative survolée", steps: [{ hover: { css: "button", text: "Sherlock Junior" }, wait: 800 }] },
      { name: "alternative-choisie", title: "« Ou bien » : une alternative choisie (fondu enchaîné du fond)", steps: [{ click: { css: "button", text: "Sherlock Junior" }, wait: 1500 }], reload: true },
      { name: "survol-lire", title: "« Lire » survolé", steps: [{ hover: { css: "button", text: "Lire" }, wait: 700 }] },
      { name: "survol-bande-annonce", title: "« Bande-annonce » survolé", steps: [{ hover: { css: "button", text: "Bande-annonce" }, wait: 700 }] },
    ] },
];
