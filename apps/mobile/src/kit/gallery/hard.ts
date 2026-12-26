import type { SkinFace } from "../theme";
import type { DemoFilm } from "./demo";
import { HARD_FACES } from "./hardFaces";

/**
 * DOUZE IMAGES DIFFICILES, pour juger le thème clair : presque noire, sans couleur, très vive, très claire, neige, bas
 * chargé, visage au bas de l'image, affiche sans décor… Tirées des mêmes films libres (Fondation Blender, CC BY). Une page
 * de la galerie les prend par `film=night`.
 */
type Hard = Pick<DemoFilm, "id" | "title" | "genres" | "poster" | "backdrop" | "focus">;

const LIST: Hard[] = [
  { id: "night", title: "Presque noir", genres: "Image à peine éclairée", poster: require("./img/p-elephants.webp"), backdrop: require("./img/h-night.webp"), focus: { x: 0.5, y: 0.3 } },
  { id: "grey", title: "Noir et blanc", genres: "Sans une couleur", poster: require("./img/p-tos.webp"), backdrop: require("./img/h-grey.webp"), focus: { x: 0.36, y: 0.4 } },
  { id: "vivid", title: "Très saturé", genres: "Rose et violet", poster: require("./img/p-cosmos.webp"), backdrop: require("./img/h-vivid.webp"), focus: { x: 0.5, y: 0.4 } },
  { id: "pale", title: "Très clair", genres: "Un ciel blanc", poster: require("./img/p-bbb.webp"), backdrop: require("./img/h-pale.webp"), focus: { x: 0.3, y: 0.4 } },
  { id: "brown", title: "Tout brun", genres: "Cuivre et rouille", poster: require("./img/p-elephants.webp"), backdrop: require("./img/h-brown.webp"), focus: { x: 0.5, y: 0.4 } },
  { id: "navy", title: "Bleu nuit", genres: "Éclats de cyan", poster: require("./img/p-charge.webp"), backdrop: require("./img/h-navy.webp"), focus: { x: 0.35, y: 0.3 } },
  { id: "snow", title: "La neige", genres: "Du blanc tout en bas", poster: require("./img/p-spring.webp"), backdrop: require("./img/h-snow.webp"), focus: { x: 0.36, y: 0.5 } },
  { id: "busy", title: "Bas chargé", genres: "De la ferraille partout", poster: require("./img/p-tos.webp"), backdrop: require("./img/h-busy.webp"), focus: { x: 0.42, y: 0.5 } },
  { id: "face", title: "Visage en bas", genres: "Le titre s'y pose", poster: require("./img/p-tos.webp"), backdrop: require("./img/h-face.webp"), focus: { x: 0.5, y: 1 } },
  { id: "green", title: "Herbe au soleil", genres: "Vert vif", poster: require("./img/p-bbb.webp"), backdrop: require("./img/h-green.webp"), focus: { x: 0.6, y: 0.5 } },
  { id: "lavender", title: "Lavande pâle", genres: "Une image déjà claire", poster: require("./img/p-coffee.webp"), backdrop: require("./img/h-lavender.webp"), focus: { x: 0.6, y: 0.5 } },
  { id: "bare", title: "Sans décor", genres: "Une affiche blanche, rien d'autre", poster: require("./img/p-coffee.webp") },
];

export const HARD: DemoFilm[] = LIST.map((one) => ({
  ...one, year: "2024", length: "12 min", rating: "7,6", progress: 0.41, left: "Reste 5 min",
  story: "Une image choisie pour ce qu'elle a de difficile : si le passage à la page claire tient ici, il tient partout.",
}));

export const hardFace = (id: string): SkinFace | undefined => HARD_FACES.find((face) => face.id === id);
