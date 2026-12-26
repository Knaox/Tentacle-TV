/**
 * SUIVRE un évènement du moteur, tant que le composant est monté.
 *
 *   useCoreEvent("library", "deletionProgress", (event) => setDone(event.processed));
 *
 * Pour tenir une liste à jour, rien à suivre : `useCoreQuery` se relit de lui-même.
 */
import { useEffect, useRef } from "react";
import type { CoreEvent } from "@tentacle-tv/core";
import { onCoreDoorReady } from "../coreDoorStore";

export type CoreEventOf<D extends CoreEvent["domain"], T> = Extract<CoreEvent, { domain: D; type: T }>;

export function useCoreEvent<D extends CoreEvent["domain"], T extends Extract<CoreEvent, { domain: D }>["type"]>(
  domain: D,
  type: T,
  handle: (event: CoreEventOf<D, T>) => void,
): void {
  const latest = useRef(handle);
  latest.current = handle;
  useEffect(() => {
    let offEvents = (): void => {};
    const offDoor = onCoreDoorReady((door) => {
      offEvents();
      offEvents = door.subscribe((event) => {
        if (event.domain === domain && event.type === type) latest.current(event as CoreEventOf<D, T>);
      });
    });
    return () => {
      offDoor();
      offEvents();
    };
  }, [domain, type]);
}
