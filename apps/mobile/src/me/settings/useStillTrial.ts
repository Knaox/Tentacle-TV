/** « Essayer » de « Vous regardez encore ? » : l'essai que le MOTEUR tient, celui que le lecteur joue. Il s'éteint seul, ou en servant. */
import { useCallback } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { coreKey, useCoreEvent, useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";

const TRIAL = { domain: "playback", type: "stillWatchingTrial" } as const;

export function useStillTrial(): { armed: boolean; turn: () => void } {
  const client = useQueryClient();
  const armed = useCoreQuery(TRIAL).data?.armed ?? false;
  useCoreEvent("playback", "stillWatchingTrial", (event) => client.setQueryData(coreKey(TRIAL), { armed: event.armed }));
  const { run } = useCoreGesture({
    ask: (on: boolean) => (on ? { domain: "playback", type: "armStillWatchingTrial" } : { domain: "playback", type: "cancelStillWatchingTrial" }),
    show: (on, cache) => cache.patch(TRIAL, () => ({ armed: on })),
  });
  return { armed, turn: useCallback(() => void run(!armed), [run, armed]) };
}
