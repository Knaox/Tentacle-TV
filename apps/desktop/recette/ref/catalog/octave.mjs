// Lot « octave » (propriétaire : `octave`) — le mode musique ENTIER. On y entre par son adresse (la bascule de la
// barre fait la même chose) ; on en sort en fin de lot par « / » (le mode Tentacle).
const zone = "octave";
const owner = "octave";
const r = (id, path, title, extra = {}) => ({ id, zone, owner, title, path, wait: 1200, ...extra });
export const octave = [
  r("octave-accueil", "/octave", "Octave — accueil", {
    states: [{ name: "survol-album", title: "Un album survolé", steps: [{ hover: { css: "a[href*='/octave/album/']", index: 0 }, wait: 900 }] }] }),
  r("octave-recherche", "/octave/search", "Octave — recherche", {
    states: [{ name: "saisie-a", title: "Recherche « a »", steps: [{ click: "input" }, { type: "a", wait: 1800 }], reload: true }] }),
  r("octave-bibliotheque", "/octave/library", "Octave — bibliothèque", {
    states: ["Albums", "Artistes", "Titres"].map((t) => ({ name: `onglet-${t.toLowerCase()}`, title: `Onglet « ${t} »`, steps: [{ click: { css: "button, a, [role=tab]", text: t }, wait: 1000 }] })) }),
  r("octave-likes", "/octave/liked", "Octave — titres likés"),
  r("octave-playlists", "/octave/playlists", "Octave — playlists"),
  r("octave-appareil", "/octave/device", "Octave — sur cet appareil"),
  r("octave-reglages", "/octave/settings", "Octave — réglages"),
  r("octave-album", (i) => (i.album ? `/octave/album/${i.album}` : null), "Octave — un album", {
    notes: "Écoute MUETTE (`--mute` : mpv `mute=yes`). Les états « ecoute » et « file » laissent la lecture en cours pour la suite du lot.",
    states: [{ name: "survol-piste", title: "Une piste survolée", steps: [{ hover: { css: "[role=row], li", index: 1 }, wait: 800 }] },
      { name: "ecoute", title: "« Lecture » : une écoute EN COURS (barre du bas remplie)", steps: [{ click: { css: "button", text: "Lecture" }, wait: 3000 }], keep: true },
      { name: "file", title: "La file d'attente ouverte (bouton de la barre)", steps: [{ click: { label: "File d'attente" }, wait: 1200 }] }] }),
  r("octave-album-sans-image", (i) => (i.albumBare ? `/octave/album/${i.albumBare}` : null), "Octave — un album sans pochette"),
  r("octave-artiste", (i) => (i.artist ? `/octave/artist/${i.artist}` : null), "Octave — un artiste"),
  r("octave-playlist", (i) => (i.playlist ? `/octave/playlist/${i.playlist}` : null), "Octave — une playlist"),
  r("octave-playlist-inconnue", "/octave/playlist/inconnue", "Octave — playlist introuvable"),
  r("octave-sortie", "/", "Retour au mode Tentacle (accueil, rien de musical)", { notes: "D-15 : aucune bibliothèque de musique ni playlist dans Tentacle." }),
];
