/**
 * Sonde du banc « Regarder ensemble » (`apps/server-e2e/wt-bench`), en DÉVELOPPEMENT seulement : le banc lit l'app par Hermes
 * et mesure l'écart entre les membres sur l'heure du Mac. `raw` est la dernière position dite par le lecteur, avec son heure.
 * Dans une app livrée, rien n'est posé (`__DEV__` faux).
 */
export interface BenchProbe {
  sample(): { pos: number | null; raw: { pos: number | null; atMs: number }; paused: boolean; rate: number; ready: boolean; route: string };
  action(kind: "play" | "pause" | "seekBy", value?: number | null): void;
}

type ProbeHost = typeof globalThis & { __wtBench?: BenchProbe };

/** Pose la sonde ; rend de quoi la retirer (lecteur démonté). */
export function installBenchProbe(probe: BenchProbe): () => void {
  if (!__DEV__) return () => undefined;
  const host = globalThis as ProbeHost;
  host.__wtBench = probe;
  return () => {
    if (host.__wtBench === probe) delete host.__wtBench;
  };
}
