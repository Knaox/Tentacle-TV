/**
 * Ce qui joue sur l'appareil, dit au sondeur du moteur : chaque sonde réveille le modem, et deux lectures en dispensent
 * (une vidéo gardée ; Octave en ligne). La règle est au moteur, ici on ne fait que réunir les deux signaux.
 */
import { tellPlaying } from "./connectivityStore";

let playing = { keptVideo: false, music: false };

function say(next: Partial<typeof playing>): void {
  const after = { ...playing, ...next };
  if (after.keptVideo === playing.keptVideo && after.music === playing.music) return;
  playing = after;
  tellPlaying(playing);
}

/** Posé par le lecteur d'Octave (`followListeningForProbe`). */
export const setMusicPlaying = (on: boolean): void => say({ music: on });

/** Posé par la lecture d'un titre gardé (`nowPlaying.ts`). */
export const setKeptVideoPlaying = (on: boolean): void => say({ keptVideo: on });
