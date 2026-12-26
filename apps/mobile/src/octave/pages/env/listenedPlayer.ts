/**
 * La musique vue par l'historique de recherche partagé (`recordSearchListensTo`, `useSearchPickRecorder`, api-client), qui lit
 * encore la forme de l'ancien lecteur : le titre en cours et son contexte, rien d'autre. Part avec les pages refaites.
 */
import type { MusicTrack } from "@tentacle-tv/shared/music";
import type { OctavePlayer } from "@tentacle-tv/shared/octave";
import { musicView } from "../../player";

/** Une liste neuve par LANCEMENT : c'est à elle que l'historique reconnaît un titre choisi d'un titre enchaîné. */
let items: { uid: string; track: MusicTrack }[] = [];
let launch = -1;

const snapshot = () => {
  const { snapshot: now, contextId, shuffle, repeat, launch: current } = musicView.get();
  if (current !== launch) {
    launch = current;
    items = [];
  }
  if (now.current) items[0] = { uid: `${current}|${now.current.key}`, track: now.current };
  return { ...now, queue: { items, original: [], cursor: now.current ? 0 : -1, shuffle, repeat, contextId } };
};

export const listenedPlayer = { snapshot: { get: snapshot, subscribe: musicView.subscribe } } as unknown as OctavePlayer;
