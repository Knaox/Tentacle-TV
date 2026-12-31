// Les GESTES du banc de vitesse d'Android TV, pour la cabine :
//
//   ~/.cache/tentacle-test/tv-vagues/android.sh "<worktree>" v-accueil v-rangee … --gestes=apps/tv/harness/android-burst/gestes.mjs [--fois=3] [--tag=avant]
//
// Au format de `harness/android-perf/lib/scenarios.mjs` : `setup` se joue sans
// mesure, `gesture` est mesuré. Chaque geste tient la flèche, ou presse vite —
// ce qu'on fait vraiment avec une télécommande.
const KEY = { up: 19, down: 20, left: 21, right: 22, ok: 23, back: 4 };
const tap = (key, times, every) => (times ? `tap:${KEY[key]}x${times}@${every}` : `tap:${KEY[key]}`);
const hold = (key, ms) => `hold:${KEY[key]}:${ms}`;
const wait = (ms) => `wait:${ms}`;

const LARGE = ["base/vigie-off", "vitesse/grande-bibliotheque"];
/** Depuis l'accueil : la barre s'ouvre sur « Accueil », « Films » est cinq entrées plus bas. */
const toFilms = [tap("left"), wait(900), tap("down", 5, 350), wait(900), tap("ok"), wait(6000)];
const toForYou = [tap("left"), wait(900), tap("down"), wait(900), tap("ok"), wait(5000)];
/** Des appuis pressés : sept par seconde. */
const QUICK = 140;

export const SCENARIOS = [
  { id: "v-accueil", title: "Accueil, BAS tenu 3 s puis HAUT tenu 3 s", setup: [wait(1000)], gesture: [hold("down", 3000), wait(1200), hold("up", 3000)], steps: 20 },
  { id: "v-accueil-presse", title: "Accueil, huit appuis pressés vers le bas, puis vers le haut", setup: [wait(1000)], gesture: [tap("down", 8, QUICK), wait(1500), tap("up", 8, QUICK)], steps: 16 },
  { id: "v-rangee", title: "Une rangée de la bibliothèque, DROITE tenue 5 s puis GAUCHE tenue 5 s (une cinquantaine de titres)", fixtures: LARGE, expectReady: "bibliothèque", setup: [...toFilms, tap("down"), wait(2000)], gesture: [hold("right", 5000), wait(1500), hold("left", 5000)], steps: 100 },
  { id: "v-rangee-presse", title: "Une rangée de la bibliothèque, vingt appuis pressés à droite puis à gauche", fixtures: LARGE, expectReady: "bibliothèque", setup: [...toFilms, tap("down"), wait(2000)], gesture: [tap("right", 20, QUICK), wait(1500), tap("left", 20, QUICK)], steps: 40 },
  { id: "v-bibliotheque", title: "Une bibliothèque de 1 200 films en rangées, BAS tenu 4 s puis HAUT tenu 4 s", fixtures: LARGE, expectReady: "bibliothèque", setup: [...toFilms, tap("down"), wait(2000)], gesture: [hold("down", 4000), wait(1500), hold("up", 4000)], steps: 40 },
  { id: "v-mur", title: "Le mur par couleur de 1 200 films, BAS tenu 4 s puis HAUT tenu 4 s", fixtures: LARGE, expectReady: "bibliothèque", setup: [...toFilms, tap("up"), wait(900), tap("ok"), wait(1500), tap("down"), wait(400), tap("ok"), wait(5000), tap("down"), wait(1500)], gesture: [hold("down", 4000), wait(1500), hold("up", 4000)], steps: 60 },
  { id: "v-pour-vous", title: "« Pour vous », BAS tenu 3 s puis HAUT tenu 3 s", setup: toForYou, gesture: [hold("down", 3000), wait(1500), hold("up", 3000)], steps: 20 },
  { id: "v-carte", title: "La carte qui s'ouvre : quatre pas posés dans une rangée de l'accueil", setup: [tap("down"), wait(2500)], gesture: [tap("right", 4, 1300), wait(800)], steps: 4 },
  { id: "v-bout", title: "Au bout d'une rangée d'un seul titre, quatre DROITE qui ne mènent nulle part", setup: [tap("down", 2, 900), wait(2500)], gesture: [tap("right", 4, 1300), wait(800)], steps: 4 },
  { id: "v-barre", title: "La barre : ouverte, parcourue flèche tenue, refermée", setup: [tap("down"), wait(2500)], gesture: [tap("left"), wait(900), hold("down", 1600), wait(500), hold("up", 1600), wait(500), tap("right"), wait(900)], steps: 18 },
  { id: "v-fiche", title: "Ouvrir la fiche d'une carte, puis Retour", setup: [tap("down"), wait(2500)], gesture: [tap("ok"), wait(3500), tap("back"), wait(2500)], steps: 2 },
  { id: "v-recherche", title: "La recherche : le clavier parcouru flèche tenue, puis « les » tapé", setup: [tap("left"), wait(900), tap("up"), wait(700), tap("ok"), wait(3500)], gesture: [hold("right", 1200), wait(400), hold("left", 1200), wait(600), tap("down"), wait(300), tap("right", 5, 200), wait(300), tap("ok"), wait(1500)], steps: 20 },
];
