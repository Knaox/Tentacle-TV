/**
 * Octave mobile — ce qui se joint à l'adresse d'une pochette du serveur de la SESSION, dit par le moteur (`octave.artworkAccess`) :
 * sa racine, et la signature du compte. Relu quand la séance change. Une image d'un autre hôte ne la reçoit jamais.
 */
import { useSyncExternalStore } from "react";
import { askCore, onCoreDoorReady } from "@tentacle-tv/api-client";
import type { CoreDoor } from "@tentacle-tv/core";
import type { OctaveArtworkAccess } from "@tentacle-tv/core/generated/octave/OctaveArtworkAccess";

let access: OctaveArtworkAccess | null = null;
let asked = 0;
const listeners = new Set<() => void>();

function set(next: OctaveArtworkAccess | null): void {
  if (next?.base === access?.base && next?.signature === access?.signature) return;
  access = next;
  for (const listener of [...listeners]) listener();
}

async function read(door: CoreDoor): Promise<void> {
  const mine = ++asked;
  const answer = await askCore(door, { domain: "octave", type: "artworkAccess" });
  // Une séance plus récente a déjà redemandé.
  if (mine === asked) set(answer.ok ? answer.data : null);
}

onCoreDoorReady((door) => {
  door.subscribe((event) => {
    if (event.domain === "session" && event.type === "changed") void read(door);
  });
  void read(door);
});

export const artworkAccess = (): OctaveArtworkAccess | null => access;

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => listeners.delete(listener);
};

export function useArtworkAccess(): OctaveArtworkAccess | null {
  return useSyncExternalStore(subscribe, artworkAccess, artworkAccess);
}
