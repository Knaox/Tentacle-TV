/**
 * Octave mobile — le CŒUR montré, avant la réponse du serveur : un titre, un album, un artiste, une playlist, par sa clé
 * (`jf:…`, `ext:…`). Le doigt le pose ici dans l'image ; le moteur le redit à tout le monde (`octave.heartChanged`), et dans
 * l'autre sens si le serveur refuse. Quand le serveur l'annonce lui-même, la donnée suffit : il s'efface.
 */
import { useCallback, useSyncExternalStore } from "react";
import { onCoreDoorReady } from "@tentacle-tv/api-client";

const hearts = new Map<string, boolean>();
const listeners = new Map<string, Set<() => void>>();

function tell(key: string): void {
  for (const listener of [...(listeners.get(key) ?? [])]) listener();
}

export function setHeart(key: string, on: boolean): void {
  if (hearts.get(key) === on) return;
  hearts.set(key, on);
  tell(key);
}

export function clearHeart(key: string): void {
  if (hearts.delete(key)) tell(key);
}

/** Le cœur posé d'ici ; `undefined` : la donnée fait foi. */
export const heartOf = (key: string): boolean | undefined => hearts.get(key);

/** Le cœur d'une rangée : elle seule se redessine. */
export function useHeart(key: string, fromData: boolean): boolean {
  const subscribe = useCallback((listener: () => void) => {
    const mine = listeners.get(key) ?? new Set();
    listeners.set(key, mine.add(listener));
    return () => {
      mine.delete(listener);
      if (mine.size === 0) listeners.delete(key);
    };
  }, [key]);
  const read = () => hearts.get(key);
  return useSyncExternalStore(subscribe, read, read) ?? fromData;
}

onCoreDoorReady((door) => {
  door.subscribe((event) => {
    if (event.domain === "octave" && event.type === "heartChanged") setHeart(event.key, event.on);
  });
});
