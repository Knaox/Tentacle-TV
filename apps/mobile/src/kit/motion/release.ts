/**
 * La vitesse du doigt quand il lâche. Android annonce ZÉRO dès que plus de 40 ms séparent les deux derniers points : un
 * téléphone qui saccade rendait un lancer immobile, et l'écran revenait au lieu de partir. Si le doigt bougeait encore
 * juste avant de lâcher, on prend la vitesse moyenne de son trajet. Un doigt posé un instant, lui, s'est bien arrêté.
 */
const STILL_AFTER_MS = 60;
/** Tout le geste lu d'un coup après une saccade : la moyenne n'a plus de sens, on s'en tient à un lancer franc. */
const FASTEST = 2400;

export interface Travel {
  /** Quand le doigt s'est posé, et son dernier mouvement (millisecondes). */
  downAt: number;
  movedAt: number;
}

export function releaseVelocity(told: number, travelled: number, { downAt, movedAt }: Travel, now: number): number {
  "worklet";
  if (told !== 0 || now - movedAt > STILL_AFTER_MS || now <= downAt) return told;
  const mean = (travelled / (now - downAt)) * 1000;
  return Math.max(-FASTEST, Math.min(FASTEST, mean));
}
