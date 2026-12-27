import { useEffect } from "react";
import type { PlayerSession } from "@/player/session/playerSession";
import { installBenchProbe } from "./benchProbe";

/** Développement : le banc à deux appareils lit la position et joue les gestes d'ici. Rien dans une app livrée. */
export function useBenchProbe(itemId: string, session: PlayerSession): void {
  useEffect(() => installBenchProbe({
    sample: () => {
      const { paused, ready, rate, load } = session.read();
      const sample = session.teller.current().sample;
      const pos = sample ? sample.positionSeconds + (load?.offsetSeconds ?? 0) : null;
      const running = session.clock.read().running;
      return {
        pos: pos !== null && sample && running ? pos + ((Date.now() - sample.atMs) / 1000) * rate : pos,
        raw: { pos, atMs: sample?.atMs ?? 0 }, paused, rate, ready, route: `/watch/${itemId}`,
      };
    },
    action: (kind, value) => {
      if (kind === "seekBy") session.seekBy(value ?? 0);
      else session.askPaused(kind === "pause");
    },
  }), [itemId, session]);
}
