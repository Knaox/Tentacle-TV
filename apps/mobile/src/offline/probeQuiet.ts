/**
 * Une vidéo GARDÉE joue sur l'appareil : dit au sondeur du moteur, qui se tait alors (chaque sonde réveille le modem). La
 * musique ne se dit pas ici : le moteur la joue lui-même (`core/…/octave/listening`).
 */
import { tellPlaying } from "./connectivityStore";

let playing = false;

/** Posé par la lecture d'un titre gardé (`nowPlaying.ts`). */
export function setKeptVideoPlaying(on: boolean): void {
  if (on === playing) return;
  playing = on;
  tellPlaying({ keptVideo: on });
}
