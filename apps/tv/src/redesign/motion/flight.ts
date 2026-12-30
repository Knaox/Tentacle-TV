import type { View } from "react-native";
import { flightHome, type FlightBox } from "@tentacle-tv/tv-core";
import type { ArtworkPalette } from "../color/artworkPalette";
import { RENDER } from "../render/renderProfile";
import { MOTION_ENABLED } from "./motion";

/**
 * L'ENVOL : l'affiche d'une carte devient l'image de la page qu'elle ouvre, et y
 * retourne (`js/mouvement.js`, `Mv.from`). Ce module ne tient que le DÉPART : OK
 * s'enfonce sur une carte (`FocusTarget`, prop `flight`), on note où est son
 * image et laquelle ; la page qui s'ouvre aussitôt après le prend (`ArrivalPage`).
 */

export interface Flight extends FlightBox {
  /** L'image qui part : celle de la carte, déjà là. */
  uri: string;
  /** Ses couleurs : la page qui s'ouvre les porte sans attendre ses données. */
  palette?: ArtworkPalette;
}

/** Ce qu'une carte donne à sa cible pour pouvoir s'envoler. */
export interface FlightSource {
  uri?: string;
  /** La hauteur de l'image, si la cible couvre aussi une légende. */
  height?: number;
  /** Sa largeur, si elle dépasse la cible à droite : une carte ouverte. */
  width?: number;
  palette?: ArtworkPalette;
  /** L'agrandissement de l'image sous le focus : c'est de cette place, plus grande que celle de la cible, qu'elle part — et là qu'elle rentre. */
  scale?: number;
  /** La largeur de ce qui grandit d'un bloc avec elle (une carte ouverte) ; sans : la sienne. */
  span?: number;
}

/** Au-delà, la page qui s'ouvre ne vient plus de cette carte. */
const FRESH_MS = 1500;

let ready: (Flight & { at: number }) | null = null;

/** OK s'enfonce : l'image et sa place à l'écran. */
export function noteTakeoff(view: View | null, source: FlightSource | undefined): void {
  ready = null;
  if (!RENDER.travel || !MOTION_ENABLED || !view || !source?.uri) return;
  const { uri, height: own, width: wide, palette, scale = 1, span } = source;
  view.measureInWindow((x, y, target, full) => {
    const width = wide ?? target;
    const height = own ?? full;
    if (width <= 0 || height <= 0) return;
    const grown = (size: number) => (size * (scale - 1)) / 2;
    ready = { uri, x: x - grown(span ?? width), y: y - grown(height), width: width * scale, height: height * scale, palette, at: Date.now() };
  });
}

const fresh = () => (ready && Date.now() - ready.at <= FRESH_MS ? ready : null);

/** Les couleurs du départ noté, sans le prendre : `takeOff` vient après, dans la même page. */
export function openingPalette(): ArtworkPalette | null {
  return fresh()?.palette ?? null;
}

/** Les pages ouvertes, dans l'ordre : la carte où l'image de chacune rentrera. */
const homes: Array<{ home: FlightBox | null }> = [];
let replacing = false;

/** La page qui s'ouvre aussitôt après prendra la PLACE de celle du dessus (la suite de fiches) : elle rentrera où celle-ci rentrait. */
export function replaceTopPage(): void {
  replacing = true;
}

/** Une page est montée ; à son départ, rendre ce que la fonction rend. */
export function holdHome(home: FlightBox | null): () => void {
  const entry = { home };
  homes.push(entry);
  return () => {
    homes.splice(homes.indexOf(entry), 1);
  };
}

/** La page qui s'ouvre prend le départ noté — une seule fois, et seulement s'il vient d'avoir lieu — et sait où elle rentrera. */
export function takeOff(): { flight: Flight | null; home: FlightBox | null } {
  const found = fresh();
  const replaced = replacing ? homes[homes.length - 1]?.home ?? null : undefined;
  ready = null;
  replacing = false;
  const flight = found ? { uri: found.uri, x: found.x, y: found.y, width: found.width, height: found.height } : null;
  return { flight, home: flightHome(flight, replaced) };
}
