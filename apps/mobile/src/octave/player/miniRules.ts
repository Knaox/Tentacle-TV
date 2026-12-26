/** Les gestes du mini-lecteur, d'après la maquette (`js/phone.js`) : de côté, un autre titre ; vers le bas, la musique s'arrête ;
 *  vers le haut, « À l'écoute ». L'élan compte, et une course courte et vive vaut une longue. */

/** L'élan compte pour ce temps de course de plus (secondes). */
const REACH = 0.15;
const TURN_AT = 90;
const STOP_AT = 54;
const OPEN_AT = 24;

export type MiniOutcome = "next" | "previous" | "stay";

export function turnOutcome(x: number, velocity: number, hasNext: boolean): MiniOutcome {
  "worklet";
  const landing = x + velocity * REACH;
  if (landing <= -TURN_AT) return hasNext ? "next" : "stay";
  return landing >= TURN_AT ? "previous" : "stay";
}

/** Le contenu suit le doigt ; vers un titre qui n'existe pas, il résiste. */
export function turnOffset(dx: number, hasNext: boolean): number {
  "worklet";
  return dx > 0 || hasNext ? dx : dx * 0.18;
}

export function liftOutcome(y: number, velocity: number): "stop" | "open" | "stay" {
  "worklet";
  const landing = y + velocity * REACH;
  if (landing > STOP_AT) return "stop";
  return landing < -OPEN_AT ? "open" : "stay";
}
