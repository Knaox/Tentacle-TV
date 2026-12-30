import type { View } from "react-native";
import type { FlightBox } from "@tentacle-tv/tv-core";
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
}

/** Ce qu'une carte donne à sa cible pour pouvoir s'envoler. */
export interface FlightSource {
  uri?: string;
  /** La hauteur de l'image, si la cible couvre aussi une légende. */
  height?: number;
}

/** Au-delà, la page qui s'ouvre ne vient plus de cette carte. */
const FRESH_MS = 1500;

let ready: (Flight & { at: number }) | null = null;

/** OK s'enfonce : l'image et sa place à l'écran. */
export function noteTakeoff(view: View | null, source: FlightSource | undefined): void {
  ready = null;
  if (!RENDER.travel || !MOTION_ENABLED || !view || !source?.uri) return;
  const { uri, height: own } = source;
  view.measureInWindow((x, y, width, height) => {
    if (width > 0 && height > 0) ready = { uri, x, y, width, height: own ?? height, at: Date.now() };
  });
}

/** La page qui s'ouvre prend le départ noté ; une seule fois, et seulement s'il vient d'avoir lieu. */
export function takeOff(): Flight | null {
  const found = ready;
  ready = null;
  if (!found || Date.now() - found.at > FRESH_MS) return null;
  return { uri: found.uri, x: found.x, y: found.y, width: found.width, height: found.height };
}
