// Lot « extensions » (propriétaire : `ext-plugins`, vague 4F) — les pages des extensions du serveur dans l'app
// CEF figée (leur bundle, dans son cadre), et les points d'entrée du cœur qui lisent leurs contrats. À jouer contre
// le BANC DES EXTENSIONS (`BANC_SERVER_URL=http://127.0.0.1:13021`, `vague4f/ext-plugins/BANC-EXT.md`) : le banc
// commun n'a aucune extension. Les états d'une page d'extension se posent par son ADRESSE (les liens profonds de son
// hub) : un sélecteur du catalogue ne traverse pas le cadre. Aucun identifiant d'extension n'est écrit ici : les pages
// d'ADMINISTRATION (`/admin/plugins/<identifiant>`) viennent de l'environnement — `EXT_ADMIN_REQUESTS` et
// `EXT_ADMIN_MUSIC`, les `navItems` `admin` que `/api/plugins/active` donne au banc ; absentes : la route est « manquante ».
const zone = "extensions";
const owner = "ext-plugins";
// `rest: false` : jamais d'Échap entre deux états (elle refermerait la feuille qu'une adresse a ouverte).
const page = (id, title, path, more = {}) => ({ id, zone, owner, title, path, wait: 4500, tiles: true, rest: false, ...more });
// Le cadre d'une extension défile EN LUI : la page se parcourt à la molette, un état par écran (gardés à la suite).
const down = (count) => Array.from({ length: count }, (_, i) => ({ name: `defile-${i + 1}`, title: `Défilée de ${i + 1} écran(s)`, keep: true, steps: [{ wheel: 760, wait: 1400 }] }));
const hover = (name, title, at) => ({ name, title, keep: true, steps: [{ move: at, wait: 1300 }] });
const admin = (id, title, path, more = {}) => page(id, title, path, { account: "Knaoxadmin", why: "page d'administration non donnée (EXT_ADMIN_…)", ...more });
const REQUESTS_ADMIN = process.env.EXT_ADMIN_REQUESTS ?? null;
const MUSIC_ADMIN = process.env.EXT_ADMIN_MUSIC ?? null;
const music = (query) => (MUSIC_ADMIN ? `${MUSIC_ADMIN}?${query}` : null);

/** Le hub de demandes (films et séries) : ses quatre onglets, sa recherche, ses feuilles. */
export const demandes = [
  page("demandes-decouvrir", "Hub de demandes — Découvrir (vitrine, entrées du catalogue, mes demandes, rangées, raccourcis)", "/discover",
    { states: [...down(2), hover("survol-affiche", "Survol d'une affiche d'une rangée : son plateau", [330, 520]), ...down(4).map((st, i) => ({ ...st, name: `defile-${i + 3}` }))] }),
  page("demandes-catalogue", "Hub de demandes — Catalogue (type, tri, filtres, grille)", "/discover?tab=catalog", { states: [hover("survol-affiche", "Survol d'une affiche de la grille", [330, 640]), ...down(1)] }),
  page("demandes-mes-demandes", "Hub de demandes — Mes demandes (5 demandes du compte de banc)", "/discover?tab=requests", { states: down(1) }),
  page("demandes-calendrier", "Hub de demandes — Calendrier (semaine)", "/discover?tab=calendar"),
  page("demandes-recherche", "Hub de demandes — recherche « dune » (meilleur résultat, films, séries, personnes)", "/discover?q=dune", { states: down(2) }),
  page("demandes-fiche-film", "Hub de demandes — la fiche d'un film demandé (The Matrix)", "/discover?media=movie:603", { tiles: false, states: down(2) }),
  page("demandes-fiche-serie", "Hub de demandes — la fiche d'une série en partie là (Breaking Bad : saisons, épisodes)", "/discover?media=tv:1396", { tiles: false, states: down(3) }),
  page("demandes-saisons", "Hub de demandes — « Choisir les saisons » sans ouvrir la fiche (Game of Thrones)", "/discover?request=tv:1399", { tiles: false }),
  page("demandes-personne", "Hub de demandes — la fiche d'une personne (filmographie)", "/discover?person=17419", { tiles: false, states: down(1) }),
  admin("demandes-admin", "Administration du hub de demandes — Réglages, Utilisateurs, Profils de qualité", REQUESTS_ADMIN, { states: down(1) }),
];

/** L'extension de musique : « Mes ajouts en cours » (dans Octave) et son administration en cinq onglets. */
export const musique = [
  page("musique-ajouts", "Musique — « Mes ajouts en cours » (dans la coquille d'Octave)", "/music/requests"),
  admin("musique-admin-ensemble", "Administration de la musique — Vue d'ensemble", music("tab=overview")),
  admin("musique-admin-utilisateurs", "Administration de la musique — Utilisateurs (droits)", music("tab=users")),
  admin("musique-admin-attente", "Administration de la musique — En attente", music("tab=waiting")),
  admin("musique-admin-services", "Administration de la musique — Services › Lidarr (4 étapes)", music("tab=services&part=lidarr"), { states: down(1) }),
  admin("musique-admin-youtube", "Administration de la musique — Services › YouTube", music("tab=services&part=youtube")),
  admin("musique-admin-reglages", "Administration de la musique — Réglages", music("tab=settings"), { states: down(1) }),
];

/** Les points d'entrée du CŒUR : ce que la recherche montre grâce aux contrats `search` et `titles`. */
export const coeur = [
  page("coeur-recherche-hors-bibliotheque", "Recherche du cœur — « dune » : la section hors bibliothèque et ses cartes", "/search?q=dune",
    { states: [{ name: "survol-carte", title: "Survol d'une carte hors bibliothèque : le plateau « Demander »", steps: [{ hover: { css: "section[aria-label] ul[data-preview-room] li", index: 0 }, wait: 1200 }] }] }),
  page("coeur-recherche-trous", "Recherche du cœur — « breaking » : une série de la bibliothèque à qui il manque des saisons", "/search?q=breaking",
    { states: [{ name: "survol-serie", title: "Survol de la série : « Demander » après « Lire »", steps: [{ hover: { css: ".media-tile", index: 0 }, wait: 1200 }] }] }),
  page("coeur-recherche-films", "Recherche du cœur — onglet « Films » de « matrix » : la section hors bibliothèque de ce type", "/search?q=matrix&tab=movies"),
];
