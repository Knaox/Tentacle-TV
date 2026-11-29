// Passe d'ARPENTAGE (interne à la recette) : chaque route nue, pour lire ses contrôles avant d'écrire ses états.
const r = (id, path, extra = {}) => ({ id, zone: "arpentage", owner: "recette", title: id, path, ...extra });
export const survey = [
  r("accueil", "/"), r("bib-films", (i) => `/library/${i.libFilms}`), r("bib-series", (i) => `/library/${i.libSeries}`),
  r("bib-mixte", (i) => `/library/${i.libMixte}`), r("bib-collections", (i) => `/library/${i.libCollections}`),
  r("bib-musique", (i) => `/library/${i.libMusique}`), r("ma-liste", "/watchlist"), r("favoris", "/favorites"),
  r("recherche", "/search"), r("recherche-q", "/search?q=metro"), r("pour-vous", "/recommendations"), r("affiner", "/recommendations/refine"),
  r("fiche-film", (i) => `/media/${i.film}`), r("fiche-serie", (i) => `/media/${i.serie}`), r("fiche-saison", (i) => `/media/${i.season}`),
  r("fiche-episode", (i) => `/media/${i.episode}`), r("fiche-collection", (i) => `/media/${i.boxset}`), r("personne", (i) => `/person/${i.person}`),
  r("telechargements", "/downloads"), r("sur-cet-appareil", "/on-device"), r("lecteur", (i) => `/watch/${i.film}`, { wait: 4000 }),
];
export const surveyOut = [r("connexion", "/login", { account: "aucun" }), r("inscription", "/register", { account: "aucun" })];

const paths = (list, extra = {}) => list.map((path) => r(path.replace(/[^a-z0-9]+/gi, "-").replace(/^-|-$/g, "") || "racine", path, extra));
export const survey2 = paths(["/settings", "/settings/playback", "/settings/languages", "/settings/downloads", "/settings/appearance", "/settings/personalization",
  "/settings/family", "/settings/security", "/settings/data", "/settings/password", "/settings/devices", "/settings/media-languages", "/settings/invites",
  "/about", "/credits", "/support", "/help/trailers", "/pair-device", "/profile", "/profile/playback", "/stats", "/family", "/libraries", "/swipe", "/preferences", "/setup",
  "/share/jeton-invente", "/watch-together", "/notifications", "/tickets", "/octave", "/octave/search", "/octave/library", "/octave/liked", "/octave/playlists", "/octave/import",
  "/octave/device", "/octave/settings", "/octave/profiles", "/octave/playlist/inconnue", "/octave/mix/inconnu", "/octave/mood/inconnu", "/octave/home-mix/inconnu"]);
survey2.push(r("octave-album", (i) => `/octave/album/${i.album}`), r("octave-artist", (i) => `/octave/artist/${i.artist}`));
const stay = (s) => JSON.stringify({ server: "http://127.0.0.1:13001", accountId: s.user.Id, profileId: s.user.Id, hasPin: true });
export const surveyAdmin = paths(["/admin", "/admin/sessions", "/admin/users", "/admin/family", "/admin/downloads", "/admin/invites", "/admin/tickets", "/admin/services",
  "/admin/remote-access", "/admin/system", "/admin/metadata", "/admin/plugins", "/admin/plugins?tab=sources", "/settings/family", "/settings/security", "/stats", "/support"], { account: "Knaoxadmin" });
surveyAdmin[0].keys = { tentacle_profile_launch_stay: stay };
surveyAdmin[0].reload = "/";
surveyAdmin[0].dismissAll = true;
