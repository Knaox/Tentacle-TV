import type { ImageSource } from "expo-image";

import { SAMPLE_FACES } from "./sampleFaces";
import type { SkinFace } from "../theme";

/**
 * Le contenu d'essai de la galerie : des films libres de la Fondation Blender (CC BY), ceux de la maquette. Rien de tout
 * ceci n'entre dans une app livrée (`galleryFlag.ts`).
 */
export interface DemoFilm {
  id: string;
  title: string;
  year: string;
  length: string;
  genres: string;
  rating: string;
  poster: ImageSource | number;
  backdrop?: ImageSource | number;
  focus?: { x: number; y: number };
  progress?: number;
  left?: string;
  seen?: boolean;
  story: string;
}

const image = (source: number) => source as unknown as ImageSource;

export const FILMS: DemoFilm[] = [
  { id: "spring", title: "Spring", year: "2019", length: "8 min", genres: "Animation, Fantastique", rating: "7,6", progress: 0.41, left: "Reste 5 min", poster: image(require("./img/p-spring.webp")), backdrop: image(require("./img/b-spring.webp")), focus: { x: 0.36, y: 0.4 }, story: "Une jeune bergère et son chien affrontent des esprits anciens pour que l’hiver cède enfin sa place." },
  { id: "tos", title: "Tears of Steel", year: "2012", length: "12 min", genres: "Science-fiction, Action", rating: "6,1", progress: 0.27, left: "Reste 9 min", poster: image(require("./img/p-tos.webp")), backdrop: image(require("./img/b-tos.webp")), focus: { x: 0.55, y: 0.3 }, story: "À Amsterdam, une poignée de combattants et de savants rejoue une rupture vieille de quarante ans pour sauver le monde des machines." },
  { id: "cosmos", title: "Cosmos Laundromat", year: "2015", length: "12 min", genres: "Animation, Science-fiction", rating: "7,2", progress: 0.64, left: "Reste 4 min", poster: image(require("./img/p-cosmos.webp")), backdrop: image(require("./img/b-cosmos.webp")), focus: { x: 0.5, y: 0.4 }, story: "Sur une île perdue, un mouton désabusé rencontre un vendeur étrange qui lui offre mille autres vies." },
  { id: "charge", title: "Charge", year: "2022", length: "4 min", genres: "Animation, Action", rating: "7,0", progress: 0.5, left: "Reste 2 min", poster: image(require("./img/p-charge.webp")), backdrop: image(require("./img/b-charge.webp")), focus: { x: 0.35, y: 0.3 }, story: "Dans un monde à court d’énergie, un vieil homme s’introduit dans une usine de batteries gardée par un tueur mécanique." },
  { id: "sprite", title: "Sprite Fright", year: "2021", length: "10 min", genres: "Animation, Horreur", rating: "7,4", progress: 0.38, left: "Reste 6 min", poster: image(require("./img/p-sprite.webp")), backdrop: image(require("./img/b-sprite.webp")), focus: { x: 0.6, y: 0.4 }, story: "Des ados bruyants campent dans une forêt idyllique. Mauvaise idée : ses petits habitants n’aiment pas les fauteurs de troubles." },
  { id: "sintel", title: "Sintel", year: "2010", length: "15 min", genres: "Animation, Fantastique", rating: "7,5", seen: true, poster: image(require("./img/p-sintel.webp")), story: "Une jeune femme traverse déserts et montagnes à la recherche du dragon qu’elle avait recueilli." },
  { id: "bbb", title: "Big Buck Bunny", year: "2008", length: "10 min", genres: "Animation, Comédie", rating: "6,9", seen: true, poster: image(require("./img/p-bbb.webp")), story: "Un lapin géant au grand cœur perd patience et prépare sa revanche contre trois rongeurs." },
  { id: "coffee", title: "Coffee Run", year: "2020", length: "3 min", genres: "Animation, Romance", rating: "6,8", poster: image(require("./img/p-coffee.webp")), story: "Portée par la caféine, une jeune femme court à travers les souvenirs doux-amers d’une histoire passée." },
  { id: "elephants", title: "Elephants Dream", year: "2006", length: "11 min", genres: "Animation, Science-fiction", rating: "6,7", poster: image(require("./img/p-elephants.webp")), story: "Deux hommes explorent une machine infinie. L’un la connaît par cœur, l’autre n’y voit que du vide." },
];

export const RESUMABLE = FILMS.filter((film) => film.backdrop);
export const FACE = image(require("./img/face.webp"));
export const faceOf = (id: string): SkinFace => SAMPLE_FACES.find((face) => face.id === id) ?? SAMPLE_FACES[0];
export const RESUME_FACES = RESUMABLE.map((film) => faceOf(film.id));

/** L'arc-en-ciel des teintes, à clarté égale : la piste d'un curseur de couleur. Le moteur la rendra. */
export const HUES = ["#fa7ba7", "#ff7f6d", "#f28f29", "#d0a500", "#9eb92e", "#51c672", "#00c6ae", "#00c0d7", "#39b5ff", "#8aa6ff", "#bb91ff", "#e282da", "#fa7ba7"] as const;
