/** Ce que le moteur apprend d'un titre pendant l'écoute, dit aux listes d'Octave : illisible, il se grise partout. */
import type { CoreDoor } from "@tentacle-tv/core";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { announcePlayability, announceUnavailableTrack, setKeptPlayabilityLookup } from "@tentacle-tv/shared/octave";
import { keptMusicStore } from "../offline/keptMusic";

export function followLearned(door: CoreDoor): void {
  // Un titre gardé ici se lit toujours : les listes ne le grisent jamais.
  setKeptPlayabilityLookup((key) => keptMusicStore.completeTrack(key) !== null);
  door.subscribe((event) => {
    if (event.domain !== "octave") return;
    if (event.type === "playabilityLearned") announcePlayability(new Map(event.keys.map((key) => [key, { playable: "no" as const }])));
    // Un geste a visé un titre indisponible : l'avis d'Octave le dit.
    if (event.type === "trackUnavailable") announceUnavailableTrack(event.track as unknown as MusicTrack | null);
  });
}
