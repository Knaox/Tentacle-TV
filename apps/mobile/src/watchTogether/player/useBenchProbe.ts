import { useEffect } from "react";
import type { PlayerSession } from "@/player/session/playerSession";
import { installBenchProbe } from "./benchProbe";

/** Développement : le banc à deux appareils lit la position et joue les gestes d'ici. Rien dans une app livrée. */
export function useBenchProbe(itemId: string, session: PlayerSession): void {
  useEffect(() => installBenchProbe({
    sample: () => {
      const { paused, ready, rate } = session.read();
      const sample = ready ? session.clock.sample() : null;
      const pos = sample?.seconds ?? null;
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
